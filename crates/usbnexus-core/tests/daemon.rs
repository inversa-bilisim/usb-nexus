// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 USB Nexus contributors

//! Two services talking to each other, driven through the local API socket
//! exactly like the desktop app does.

#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde::de::DeserializeOwned;
use usbnexus_core::api::{
    self, AttachState, AttachmentView, LocalDeviceView, OutgoingPairState, OutgoingPairView, PairingView, PeersView,
    RemoteDeviceView, Request, StatusView,
};
use usbnexus_core::backend::demo::{DemoHost, DemoImport};
use usbnexus_core::daemon::{Daemon, DaemonOptions};
use usbnexus_core::server::PairAnswer;

struct Node {
    daemon: Daemon,
    socket: PathBuf,
    listen: String,
}

async fn node(dir: &Path, name: &str) -> Node {
    let daemon = Daemon::start(DaemonOptions {
        state_dir: dir.to_path_buf(),
        name: name.into(),
        listen: "127.0.0.1:0".into(),
        mdns: false,
        host: Arc::new(DemoHost),
        import: Arc::new(DemoImport::default()),
        events: None,
    })
    .await
    .unwrap();
    let socket = dir.join("api.sock");
    let _ = std::fs::remove_file(&socket);
    let listener = tokio::net::UnixListener::bind(&socket).unwrap();
    tokio::spawn(api::serve(listener, daemon.clone()));
    let status: StatusView = api::call(&socket, &Request::Status).await.unwrap();
    Node { daemon, socket, listen: status.listen }
}

async fn call<T: DeserializeOwned>(n: &Node, req: Request) -> T {
    api::call(&n.socket, &req).await.unwrap_or_else(|e| panic!("{req:?}: {e:#}"))
}

async fn wait_for(n: &Node, what: impl Fn(&[AttachmentView]) -> bool) -> Vec<AttachmentView> {
    for _ in 0..100 {
        let a: Vec<AttachmentView> = call(n, Request::Attachments).await;
        if what(&a) {
            return a;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("condition not reached: {:?}", call::<Vec<AttachmentView>>(n, Request::Attachments).await);
}

fn attached(a: &[AttachmentView]) -> bool {
    a.len() == 1 && matches!(a[0].state, AttachState::Attached { .. })
}

#[tokio::test]
async fn share_pair_attach_restore_detach() {
    let (dir_a, dir_b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let a = node(dir_a.path(), "office").await;
    let b = node(dir_b.path(), "laptop").await;

    // A shares one device.
    let _: () = call(&a, Request::SetShared { device: "1-1".into(), shared: true, access: None, allowed: None }).await;
    let local: Vec<LocalDeviceView> = call(&a, Request::LocalDevices).await;
    let shared: Vec<&LocalDeviceView> = local.iter().filter(|d| d.shared).collect();
    assert_eq!(shared.len(), 1);
    assert_eq!(shared[0].busid.as_deref(), Some("1-1"));
    let id = shared[0].id.clone();
    assert_eq!(id, "0781:5567:4C530001231120115142", "shared by identity");

    // B cannot pair with a wrong PIN, then pairs with the right one.
    let pin: PairingView = call(&a, Request::OpenPairing { seconds: 60 }).await;
    let wrong = if pin.pin == "000000" { "111111" } else { "000000" };
    let e = api::call::<serde_json::Value>(&b.socket, &Request::Pair { address: a.listen.clone(), pin: wrong.into() })
        .await
        .unwrap_err();
    assert_eq!(e.downcast_ref::<api::ApiError>().unwrap().code, "pairing_failed");
    let _: serde_json::Value = call(&b, Request::Pair { address: a.listen.clone(), pin: pin.pin.clone() }).await;
    let peers: PeersView = call(&b, Request::Peers).await;
    let server_fp = peers.servers[0].fingerprint.clone();
    assert_eq!(peers.servers[0].name, "office");
    let peers_a: PeersView = call(&a, Request::Peers).await;
    assert_eq!(peers_a.clients[0].name, "laptop");

    // B lists A's shared devices and attaches one.
    let remote: Vec<RemoteDeviceView> = call(&b, Request::RemoteDevices { server: server_fp.clone() }).await;
    assert_eq!(remote.len(), 1);
    assert!(!remote[0].in_use && !remote[0].attached_here);
    let _: () = call(&b, Request::Attach { server: server_fp.clone(), device: id.clone() }).await;
    let list = wait_for(&b, attached).await;
    assert_eq!(list[0].server_name, "office");
    assert_eq!(list[0].vendor_id, Some(0x0781));

    // A sees who uses the device; B sees it as attached here.
    let local: Vec<LocalDeviceView> = call(&a, Request::LocalDevices).await;
    assert_eq!(local.iter().find(|d| d.id == id).unwrap().used_by.as_deref(), Some("laptop"));
    let remote: Vec<RemoteDeviceView> = call(&b, Request::RemoteDevices { server: server_fp.clone() }).await;
    assert!(remote[0].in_use && remote[0].attached_here);

    // Details for the dialog: who, since when, kind, handover setting.
    let dev = local.iter().find(|d| d.id == id).unwrap().clone();
    assert_eq!(dev.used_by_fingerprint.as_deref(), Some(peers_a.clients[0].fingerprint.as_str()));
    assert!(dev.used_since.is_some_and(|t| t > 0));
    assert!(dev.queue.is_empty());
    assert_eq!(dev.kind, Some(usbnexus_core::handover::DeviceKind::Storage));
    assert_eq!(dev.handover_seconds, None, "storage: no automatic handover by default");
    let _: () = call(
        &a,
        Request::SetDeviceHandover {
            device: id.clone(),
            mode: usbnexus_core::handover::HandoverMode::On,
            seconds: Some(5),
        },
    )
    .await;
    let local: Vec<LocalDeviceView> = call(&a, Request::LocalDevices).await;
    assert_eq!(local.iter().find(|d| d.id == id).unwrap().handover_seconds, Some(5));

    // "Disconnect" ends the use; the client comes back by itself.
    let since = dev.used_since.unwrap();
    tokio::time::sleep(Duration::from_millis(1100)).await;
    let r: serde_json::Value = call(&a, Request::Disconnect { device: id.clone() }).await;
    assert_eq!(r["disconnected"], 1);
    let again = loop {
        let local: Vec<LocalDeviceView> = call(&a, Request::LocalDevices).await;
        let d = local.iter().find(|d| d.id == id).unwrap().clone();
        if d.used_since.is_some_and(|t| t > since) {
            break d;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    };
    assert_eq!(again.used_by.as_deref(), Some("laptop"));

    // Restarting B restores the attachment from its saved configuration.
    b.daemon.shutdown();
    drop(b);
    let b = node(dir_b.path(), "laptop").await;
    wait_for(&b, attached).await;

    // Detaching removes it and frees the device on A.
    let _: () = call(&b, Request::Detach { server: server_fp.clone(), device: id.clone() }).await;
    wait_for(&b, |a| a.is_empty()).await;
    for _ in 0..50 {
        let local: Vec<LocalDeviceView> = call(&a, Request::LocalDevices).await;
        if local.iter().all(|d| d.used_by.is_none()) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let local: Vec<LocalDeviceView> = call(&a, Request::LocalDevices).await;
    assert!(local.iter().all(|d| d.used_by.is_none()));

    // Forgetting the server removes it from B's paired list.
    let _: () = call(&b, Request::Forget { fingerprint: server_fp }).await;
    let peers: PeersView = call(&b, Request::Peers).await;
    assert!(peers.servers.is_empty());
}

#[tokio::test]
async fn attach_requires_pairing_and_bad_requests_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let n = node(dir.path(), "solo").await;
    let e = api::call::<()>(&n.socket, &Request::Attach { server: "ab".repeat(32), device: "1-1".into() })
        .await
        .unwrap_err();
    assert_eq!(e.downcast_ref::<api::ApiError>().unwrap().code, "not_trusted");

    // A malformed line gets an "invalid" error rather than a dropped connection.
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    let mut s = tokio::net::UnixStream::connect(&n.socket).await.unwrap();
    s.write_all(b"{\"cmd\":\"nope\"}\n").await.unwrap();
    let mut line = String::new();
    BufReader::new(s).read_line(&mut line).await.unwrap();
    assert!(line.contains("\"invalid\""), "{line}");
}

#[tokio::test]
async fn roles_switch_backends() {
    use usbnexus_core::api::{ApiError, Roles};
    use usbnexus_core::backend::{DeviceHost, NoHost};

    let dir = tempfile::tempdir().unwrap();
    let n = node(dir.path(), "roles").await;
    let status: StatusView = call(&n, Request::Status).await;
    assert_eq!(status.roles, Roles { server: true, client: true });
    assert!(!status.reboot_required);
    assert!(!call::<Vec<LocalDeviceView>>(&n, Request::LocalDevices).await.is_empty());

    // What the service does on Windows: a sharing-free host for a client,
    // and (here) a restart needed after dropping the server role.
    n.daemon.set_backend_factory(Arc::new(|roles: Roles| {
        let host: Arc<dyn DeviceHost> = if roles.server { Arc::new(DemoHost) } else { Arc::new(NoHost) };
        Ok((host, Arc::new(DemoImport::default()) as _, !roles.server))
    }));
    let r: serde_json::Value = call(&n, Request::SetRoles { server: false, client: true }).await;
    assert_eq!(r["reboot_required"], true);
    assert!(
        call::<Vec<LocalDeviceView>>(&n, Request::LocalDevices).await.is_empty(),
        "no devices without the server role"
    );
    let status: StatusView = call(&n, Request::Status).await;
    assert_eq!(status.roles, Roles { server: false, client: true });
    assert!(status.reboot_required);

    let e = api::call::<serde_json::Value>(&n.socket, &Request::SetRoles { server: false, client: false })
        .await
        .unwrap_err();
    assert_eq!(e.downcast_ref::<ApiError>().map(|e| e.code.as_str()), Some("invalid"));

    call::<serde_json::Value>(&n, Request::SetRoles { server: true, client: true }).await;
    assert!(!call::<Vec<LocalDeviceView>>(&n, Request::LocalDevices).await.is_empty());
    assert_eq!(usbnexus_core::daemon::saved_roles(dir.path()), Roles { server: true, client: true });
}

#[tokio::test]
async fn pairing_by_approval_through_the_api() {
    let (dir_a, dir_b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let a = node(dir_a.path(), "office").await;
    let b = node(dir_b.path(), "laptop").await;

    // B asks; A's status lists the request with the same code.
    let asked: OutgoingPairView = call(&b, Request::RequestPairing { address: a.listen.clone() }).await;
    assert!(matches!(asked.state, OutgoingPairState::Waiting { .. }), "{asked:?}");
    assert_eq!(asked.server_name.as_deref(), Some("office"));
    let code = asked.code.clone().expect("code known at once");
    let mut status: StatusView = call(&a, Request::Status).await;
    for _ in 0..50 {
        if !status.pair_requests.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
        status = call(&a, Request::Status).await;
    }
    let request = &status.pair_requests[0];
    assert_eq!((request.name.as_str(), request.code.as_str()), ("laptop", code.as_str()));

    // A accepts: both computers know each other, both ways.
    let _: () = call(&a, Request::AnswerPairRequest { id: request.id, answer: PairAnswer::Accept }).await;
    let mut progress: OutgoingPairView = call(&b, Request::PairingProgress { id: asked.id }).await;
    for _ in 0..50 {
        if !matches!(progress.state, OutgoingPairState::Waiting { .. }) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
        progress = call(&b, Request::PairingProgress { id: asked.id }).await;
    }
    let OutgoingPairState::Accepted { peer } = progress.state else { panic!("{progress:?}") };
    assert_eq!(peer.name, "office");
    for n in [&a, &b] {
        let peers: PeersView = call(n, Request::Peers).await;
        assert_eq!((peers.servers.len(), peers.clients.len()), (1, 1));
    }
    let status: StatusView = call(&a, Request::Status).await;
    assert!(status.pair_requests.is_empty());

    // Blocking and unblocking are kept by the API.
    let _: () = call(&a, Request::Unblock { fingerprint: "nobody".into() }).await;
    let peers: PeersView = call(&a, Request::Peers).await;
    assert!(peers.blocked.is_empty());
}

#[tokio::test]
async fn other_networks_are_kept_in_canonical_form() {
    let dir = tempfile::tempdir().unwrap();
    let a = node(dir.path(), "office").await;
    let list: Vec<String> = call(
        &a,
        Request::SetNetworks { networks: vec!["192.168.12.7/24".into(), "192.168.12.0/24".into(), "10.0.0.9".into()] },
    )
    .await;
    assert_eq!(list, ["192.168.12.0/24", "10.0.0.9"]);
    let status: StatusView = call(&a, Request::Status).await;
    assert_eq!(status.networks, list);
    let e = api::call::<Vec<String>>(&a.socket, &Request::SetNetworks { networks: vec!["10.0.0.0/16".into()] })
        .await
        .unwrap_err();
    assert_eq!(e.downcast_ref::<api::ApiError>().unwrap().code, "invalid_network", "too large");
}
