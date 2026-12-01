// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 USB Nexus contributors

//! Closing and reopening the desktop app around a silent update.
//!
//! An update started from the app or the web interface runs the installer
//! silently, started by the service: as LocalSystem, in session 0. The
//! installer must replace the desktop app's executable, but Tauri's check
//! (Restart Manager) cannot close an app running in a user's session from
//! there, and a silent installation then gives up. The installer therefore
//! closes the app itself (`service close-app`), remembering the sessions it
//! ran in, and opens it there again once the new files are in place
//! (`service reopen-app`).

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{bail, Context, Result};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Environment::{CreateEnvironmentBlock, DestroyEnvironmentBlock};
use windows_sys::Win32::System::RemoteDesktop::{ProcessIdToSessionId, WTSQueryUserToken};
use windows_sys::Win32::System::Threading::{
    CreateProcessAsUserW, GetCurrentProcessId, OpenProcess, TerminateProcess, WaitForSingleObject,
    CREATE_UNICODE_ENVIRONMENT, PROCESS_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, STARTUPINFOW,
};

/// Ends every process whose executable is called `name` (e.g.
/// `usbnexus-desktop.exe`) and writes the sessions they ran in to `file`,
/// one per line (an empty file when none was running).
pub fn close(name: &str, file: &Path) -> Result<()> {
    let mut sessions = BTreeSet::new();
    for pid in processes_named(name)? {
        // SAFETY: plain Win32 calls; the handle is closed below.
        unsafe {
            let mut session = 0;
            if ProcessIdToSessionId(pid, &mut session) == 0 {
                continue; // already gone
            }
            let process = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, 0, pid);
            if process.is_null() {
                eprintln!("cannot open process {pid}: {}", std::io::Error::last_os_error());
                continue;
            }
            if TerminateProcess(process, 0) != 0 {
                // Until it has ended, its executable cannot be replaced.
                WaitForSingleObject(process, 5000);
                sessions.insert(session);
            } else {
                eprintln!("cannot end process {pid}: {}", std::io::Error::last_os_error());
            }
            CloseHandle(process);
        }
    }
    let list: String = sessions.iter().map(|s| format!("{s}\n")).collect();
    std::fs::write(file, list).with_context(|| format!("writing {}", file.display()))
}

/// Starts `app` in each session listed in `file` by [`close`]. A missing
/// file means nothing was closed.
pub fn reopen(file: &Path, app: &Path) -> Result<()> {
    let list = match std::fs::read_to_string(file) {
        Ok(list) => list,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e).with_context(|| format!("reading {}", file.display())),
    };
    let mut own = 0;
    // SAFETY: plain Win32 call writing to a local.
    unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut own) };
    for session in list.lines().filter_map(|l| l.trim().parse::<u32>().ok()) {
        let result = start_in_session(session, app).or_else(|e| {
            // Not LocalSystem (an administrator ran the installer with /S):
            // the own session still works.
            if session == own {
                std::process::Command::new(app).spawn().map(drop).context("starting the app")
            } else {
                Err(e)
            }
        });
        if let Err(e) = result {
            eprintln!("cannot reopen {} in session {session}: {e:#}", app.display());
        }
    }
    Ok(())
}

/// Ids of the running processes whose executable file is called `name`.
fn processes_named(name: &str) -> Result<Vec<u32>> {
    let mut pids = vec![];
    // SAFETY: the snapshot handle is checked and closed; `entry` is sized
    // as the API requires.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return Err(std::io::Error::last_os_error()).context("listing processes");
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snapshot, &mut entry) != 0;
        while more {
            let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
            let exe = String::from_utf16_lossy(&entry.szExeFile[..len]);
            if exe.eq_ignore_ascii_case(name) {
                pids.push(entry.th32ProcessID);
            }
            more = Process32NextW(snapshot, &mut entry) != 0;
        }
        CloseHandle(snapshot);
    }
    Ok(pids)
}

/// Starts `app` on the desktop of the user signed in to `session` (needs
/// LocalSystem, as the service and the installer it starts run).
fn start_in_session(session: u32, app: &Path) -> Result<()> {
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let mut command = wide(&format!("\"{}\"", app.display()));
    let dir = app.parent().map(|d| wide(&d.display().to_string()));
    let mut desktop = wide("winsta0\\default");
    // SAFETY: every pointer passed points to a live, NUL-terminated buffer
    // or a zeroed struct of the right size; handles are closed below.
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if WTSQueryUserToken(session, &mut token) == 0 {
            bail!("no user token: {}", std::io::Error::last_os_error());
        }
        let mut env = std::ptr::null_mut();
        let have_env = CreateEnvironmentBlock(&mut env, token, 0) != 0;
        let mut startup: STARTUPINFOW = std::mem::zeroed();
        startup.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        startup.lpDesktop = desktop.as_mut_ptr();
        let mut info: PROCESS_INFORMATION = std::mem::zeroed();
        let ok = CreateProcessAsUserW(
            token,
            std::ptr::null(),
            command.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            CREATE_UNICODE_ENVIRONMENT,
            if have_env { env } else { std::ptr::null() },
            dir.as_ref().map_or(std::ptr::null(), |d| d.as_ptr()),
            &startup,
            &mut info,
        );
        let error = GetLastError();
        if have_env {
            DestroyEnvironmentBlock(env);
        }
        CloseHandle(token);
        if ok == 0 {
            bail!("{}", std::io::Error::from_raw_os_error(error as i32));
        }
        CloseHandle(info.hProcess);
        CloseHandle(info.hThread);
    }
    Ok(())
}
