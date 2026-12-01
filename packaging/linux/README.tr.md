# Linux

[English](README.md) · **Türkçe**

## Paketler

**Debian/Ubuntu: tek paket.** `USB.Nexus_*_amd64.deb` (paket adı `usb-nexus`) masaüstü
uygulamasını (`usbnexus-desktop`), `/usr/bin/usbnexus`'u, systemd hizmetini ve `usbnexus` grubunu
içerir. Debian 12 ya da Ubuntu 22.04 veya daha yenisi gerekir (glibc 2.34, WebKitGTK 4.1). Masaüstünün
yazılım yükleyicisiyle açılabilir ya da:

```sh
sudo apt install ./USB?Nexus_*_amd64.deb
```

Baştaki `./` gerekli; o olmadan `apt` adı depolarda arar. (GitHub dosyayı `USB.Nexus_…`, yerel
derleme `USB Nexus_…` diye adlandırır; `?` ikisini de tutar.) Önceki bir deneme yarım kalmış bir paket
bıraktıysa (apt "Karşılanmamış bağımlılıklar" / "Unmet dependencies" der) `-f` ekleyin:
`sudo apt install -f ./USB?Nexus_*_amd64.deb`.

0.1.1'e kadar iki paket vardı (`usbnexus` ve `usb-nexus`); tek paket ikisinin yerini alır, üstlerine
kurulduğunda ayarlar, anahtarlar ve eşleşmiş bilgisayarlar korunur. Bunları yukarıdaki gibi
`apt install` ile güncelleyin: düz `dpkg -i` reddeder ("cannot proceed with removal of usbnexus"),
`--auto-deconfigure` verilmedikçe.

Paket GTK ve WebKitGTK'yı da kurar. Yalnızca hizmeti çalıştıracak ekransız bir sunucuda ikiliyi ve
hizmeti elle kurun ([Elle kurulum](#elle-kurulum-paketsiz)).

**Fedora/RHEL/openSUSE: tek paket** (`usbnexus`); hizmet, komut satırı aracı ve masaüstü
uygulaması içindedir:

```sh
sudo dnf install ./usbnexus-*.rpm
```

1.0.0'a kadar iki RPM vardı (`usbnexus` ve `usb-nexus`); tek paket ikisinin yerini alır, ayarlar,
anahtarlar ve eşleşmiş bilgisayarlar korunur. `.deb` gibi GTK ve WebKitGTK'yı da kurar.

İki biçimde de kurulum hizmeti etkinleştirip başlatır.

- **Kullanıcı izni:** Masaüstü uygulaması hizmeti yalnızca `usbnexus` grubundaki kullanıcılar için
  yönetebilir. İzni olmayan kullanıcıya uygulama **"Bu kullanıcıya izin ver"** düğmesi gösterir (yönetici
  parolası sorar, hemen geçerli olur). Elle: `sudo usbnexus allow-user KULLANICI`.
- **Çekirdek modülleri:** `usbip-host` ve `vhci-hcd` çoğu dağıtımda çekirdekle gelir; hizmet onları
  kendisi yükler. Eksik oldukları yerde (Ubuntu bulut çekirdekleri: `linux-modules-extra-$(uname -r)`;
  Fedora/RHEL: `kernel-modules-extra`, RPM paketi bunu önerilen bağımlılık olarak kurar) uygulama ve web
  arayüzü kurulacak paketi gösterir.
- İki rol de (sunucu ve istemci) etkindir; web arayüzü `sudo usbnexus web enable` denene kadar kapalıdır
  (ana README'ye bakın).

## Paket üretme

```sh
cargo install cargo-generate-rpm --locked
cargo install tauri-cli --version "^2" --locked

cargo build --release -p usbnexus-cli                # önce: .deb bu ikiliyi içine alır
(cd apps/desktop/src-tauri && cargo tauri build --config ../../../packaging/linux/tauri.bundle.json)
                                                     # target/release/bundle/deb/
rm -rf target/rpm-root && dpkg-deb -x target/release/bundle/deb/*.deb target/rpm-root
cargo generate-rpm -p crates/usbnexus-cli            # target/generate-rpm/usbnexus-*.rpm
```

`.rpm`, masaüstü uygulamasının dosyalarını açılmış `.deb`'den alır
(`crates/usbnexus-cli/Cargo.toml` içindeki `[package.metadata.generate-rpm]`).

Tek `.deb` `tauri.bundle.json` içinde tanımlıdır (`deb.files`, kurulum betikleri `debian/`
klasöründen). Sürüm iş akışı gibi Ubuntu 22.04'te derleyin: daha yeni bir sistemde derlenen paket,
bildirdiği `libc6 (>= 2.34)`'ten daha yeni bir glibc ister.

## Elle kurulum (paketsiz)

```sh
sudo install -m 755 target/release/usbnexus /usr/bin/usbnexus
sudo install -m 644 packaging/linux/usbnexus.service /usr/lib/systemd/system/usbnexus.service
sudo install -m 644 packaging/linux/usbnexus.sysusers /usr/lib/sysusers.d/usbnexus.conf
sudo systemd-sysusers && sudo systemctl daemon-reload && sudo systemctl enable --now usbnexus
```

- Durum: `systemctl status usbnexus`, günlük: `journalctl -u usbnexus -f`
- Ayarlar ve anahtarlar: `/var/lib/usbnexus`
- Denetim soketi: `/run/usbnexus/daemon.sock` (yalnızca `root` ve `usbnexus` grubu)
- Paket kaldırılırken (`purge`) ayarlar da silinir.
