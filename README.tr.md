# USB Nexus

[English](README.md) · **Türkçe**

Ağınızdaki USB cihazlarını, bilgisayarınıza takılıymış gibi kullanın.

USB Nexus, bir bilgisayara bağlı USB cihazlarının yerel ağ üzerindeki başka bir bilgisayarda güvenli biçimde kullanılmasını sağlar.

Yazıcı, tarayıcı, lisans dongle’ı, depolama cihazı, kamera veya başka bir USB donanımı bir bilgisayara bağlı kalırken; cihazı fiziksel olarak taşımadan başka bir bilgisayardan kullanabilirsiniz.

Ücretsiz. Açık kaynak. Kendi altyapınızda çalışır.
Proje şu anda geliştirme aşamasındadır.

**Neden USB Nexus?**

İhtiyacınız olan USB cihazı başka bir bilgisayara, başka bir odaya veya ekransız çalışan bir sunucuya bağlı olabilir.
USB Nexus bunu günlük kullanım için pratik hâle getirir:
USB yazıcı ve tarayıcıları ağ üzerinde paylaşın.
Lisans ve güvenlik dongle’larını ihtiyaç duyulan bilgisayarda kullanın.
USB depolama ve özel donanımlara başka bir bilgisayardan erişin.
Her bilgisayarı sunucu, istemci veya ikisi birden olarak kullanın.
Cihazları masaüstü uygulaması ya da güvenli web arayüzünden yönetin.
Ağ kesildiğinde, servis yeniden başladığında veya cihaz çıkarılıp tekrar takıldığında bağlantıların yeniden kurulmasını sağlayın.

USB cihazı → Bilgisayar A (USB Nexus sunucusu)
                              │
                         Yerel ağ
                              │
                Bilgisayar B (USB Nexus istemcisi)
                              │
             Cihazı yerelde bağlıymış gibi kullanın

Temel USB/IP’nin ötesinde
USB Nexus, USB/IP teknolojisini temel alır; ancak eksiksiz ve yönetilebilir bir sistem için gereken ek özellikleri sunar:
Güvenli eşleştirme — bilgisayarlar bir kez eşleştirilir: karşı bilgisayardaki kullanıcı altı haneli kodu karşılaştırıp kabul eder (ya da PIN girilir); iletişim karşılıklı kimlik doğrulamalı TLS 1.3 üzerinden yürür.
Otomatik keşif — IP adresi girmeden yerel ağdaki USB Nexus bilgisayarlarını bulun.
Otomatik yeniden bağlanma — kesintilerden sonra kayıtlı cihaz bağlantıları yeniden kurulur.
Erişim kontrolü — bir cihazı paylaşırken onu eşleştirilmiş her bilgisayarın mı, yalnızca seçtiklerinizin mi kullanabileceğini belirleyin.
Güncellemeler — yeni sürümler GitHub'da bulunur ve tek tıkla kurulur (imzalı paketler).
Kuyruk ve otomatik devir — birden çok bilgisayarın aynı cihazı sırayla kullanmasını sağlayın.
Platformlar arası uygulamalar — Windows, Linux ve macOS için masaüstü desteği; ekransız sunucular için web arayüzü.
İngilizce ve Türkçe arayüz — uygulama işletim sistemi dilini izler, ayrıca manuel dil seçimi sunar.
Hedefimiz basit: USB over IP teknolojisini güvenli, anlaşılır ve günlük kullanım için pratik hâle getirmek.
Güvenli, kolay kurulan USB-over-IP çözümü (geliştirme aşamasında).

- Bir bilgisayarın USB cihazları ağ üzerinden başka bir bilgisayarda, oraya takılıymış gibi kullanılır.
- TLS 1.3 ve sertifika tabanlı karşılıklı kimlik doğrulama; bilgisayarlar bir kez, onayla ya da PIN ile
  eşleştirilir; ardından ikisi de birbirinin paylaştığı cihazları kullanabilir.
- Ağdaki sunucular kendiliğinden bulunur (mDNS); ağ kopmasında, hizmet yeniden başladığında ya da cihaz
  çıkarılıp takıldığında bağlantılar kendiliğinden geri kurulur.
- Masaüstü uygulaması (Windows, Linux, macOS), ekransız sunucular için web arayüzü ve kurulum paketleri.
- Arayüz Türkçe ve İngilizce; işletim sisteminin dilini izler.

## Yapı

| Yol | Ne |
|---|---|
| `crates/usbnexus-proto` | USB/IP kablo protokolü (spesifikasyondan sıfırdan yazıldı) |
| `crates/usbnexus-core` | TLS tüneli, PIN ile eşleştirme, mDNS ile bulma, otomatik yeniden bağlanma, erişim denetimi, kullanım kaydı, web arayüzü, platform arka uçları |
| `crates/usbnexus-i18n` | Arayüz çevirileri ([Fluent](https://projectfluent.org/)) |
| `crates/usbnexus-cli` | `usbnexus` komut satırı aracı ve hizmet |
| `apps/desktop` | Masaüstü uygulaması (Tauri 2; `apps/desktop/ui` içindeki arayüz web arayüzüyle ortak) |
| `packaging/linux` | systemd hizmeti, deb/rpm betikleri |
| `packaging/windows` | Windows hizmeti, kurulum (NSIS) sayfaları, pakete eklenen sürücüler |
| `packaging/macos` | launchd hizmeti, `.pkg` üretme betiği |
| `locales/` | Çeviri dosyaları: `en.ftl`, `tr.ftl` |

## Diller

Arayüz **Türkçe, İngilizce, Almanca, İspanyolca, Fransızca, İtalyanca, Portekizce (Brezilya), Rusça,
Japonca ve Basitleştirilmiş Çince**. Dil işletim sisteminden alınır (komut satırında ayrıca `LANG`);
`--lang tr` ile değiştirilebilir, uygulamada da bir dil kutusu vardır. Yeni bir dil eklemek için
`locales/en.ftl` dosyasını kopyalayıp çevirin, `crates/usbnexus-i18n/src/lib.rs` içindeki `LOCALES` ve
`NSIS_LANGUAGES` listelerine ve Windows kurulumunun dil listesine ekleyin. Eksik çeviri olursa testler
başarısız olur. Kurulum metinleri de aynı dosyalardan üretilir.

## Masaüstü uygulaması

<p align="center"><img src="docs/screenshots/this.png" width="720" alt="Bu bilgisayardaki cihazlar"></p>

| | |
|---|---|
| <img src="docs/screenshots/network.png" width="400" alt="Ağdaki bilgisayarlar ve birinin paylaştığı cihazlar"> | <img src="docs/screenshots/share.png" width="400" alt="Cihaz paylaşırken: kimler kullanabilsin"> |
| <img src="docs/screenshots/request.png" width="400" alt="Başka bir bilgisayar eşleşmek istiyor: kodu karşılaştırıp kabul edin"> | |

Uygulama yetkisiz bir kullanıcı olarak çalışır ve tüm işleri arka plandaki **USB Nexus hizmetine**
(`usbnexus daemon`) yaptırır. Pencere kapatılsa bile paylaşımlar ve bağlantılar sürer; hizmet yeniden
başladığında kayıtlı bağlantılar kendiliğinden geri kurulur.

- **Bildirim alanı:** Pencere kapatılınca uygulama bildirim alanında (tepside) kalır; oturum açılınca
  kendiliğinden başlayabilir (Ayarlar → Başlangıç).
- **Neler değişti:** [CHANGELOG.md](CHANGELOG.md) (İngilizce, altında Türkçesi).
- **Sorun giderme:** `usbnexus log debug` hizmetin ayrıntılı günlük tutmasını sağlar (Windows'ta
  `service.log`, Linux'ta journal); `usbnexus log info` normale döndürür.
- **Kullanım şekli (roller):** Bir bilgisayar *sunucu* (USB cihazlarını paylaşır), *istemci* (başka
  bilgisayarların cihazlarını kullanır) ya da ikisi birden olabilir. Seçilmeyen rolün ekranları gizlenir;
  roller Windows kurulumunda seçilir, Ayarlar'dan değiştirilebilir.
- **Cihaz ayrıntıları:** Paylaşılan bir cihaza tıklayınca kimin kullandığı, sırada kimlerin beklediği,
  otomatik devir ve izin ayarları görünür.
- **Sıra ve otomatik devir:** Bir USB cihazını aynı anda tek bilgisayar kullanabilir. Diğerleri sıraya
  girer ve cihaz bırakılınca alır. Lisans dongle'ı ve yazıcılarda 30 saniye (cihaz başına ayarlanabilir)
  kullanılmayan cihaz sıradakine devredilir; bellek ve klavye/fare gibi cihazlar aksi seçilmedikçe
  kullananda kalır.

Donanım olmadan denemek için (demo cihazlarla):

```sh
cargo build -p usbnexus-cli -p usbnexus-desktop
export USBNEXUS_SOCKET=/tmp/usbnexus-demo.sock
target/debug/usbnexus daemon --demo --state-dir /tmp/usbnexus-demo --socket $USBNEXUS_SOCKET &
target/debug/usbnexus-desktop
```

## Kurulum paketleri

| Platform | Paketler | Notlar |
|---|---|---|
| Windows 10/11 | `USB Nexus_*_x64-setup.exe` | [packaging/windows](packaging/windows/README.tr.md): roller, web arayüzü ve pakete eklenen sürücüler kurulumda ayarlanır |
| Debian 12+/Ubuntu 22.04+ | `USB.Nexus_*_amd64.deb` (tek paket: masaüstü uygulaması, hizmet ve komut satırı) | [packaging/linux](packaging/linux/README.tr.md) |
| Fedora/RHEL/openSUSE | `usbnexus-*.rpm`, `USB Nexus-*.rpm` | [packaging/linux](packaging/linux/README.tr.md) |
| macOS | `USB Nexus-*.pkg`, sürümlerde yok: bir Mac'te üretilir | [packaging/macos](packaging/macos/README.tr.md) |

Bir `v*` sürüm etiketi gönderildiğinde `.github/workflows/release.yml` macOS dışında hepsini üretir ve taslak bir
GitHub sürümüne ekler; deneme paketleri için iş akışı elle de başlatılabilir.

## Web arayüzü

| | |
|---|---|
| <img src="docs/screenshots/web-login.png" width="400" alt="Web arayüzü girişi"> | <img src="docs/screenshots/web-main.png" width="400" alt="Web arayüzü"> |

Ekransız sunucular (ör. yazıcı paylaşan bir Raspberry Pi) tarayıcıdan yönetilebilir. Arayüz masaüstü
uygulamasıyla aynıdır; hizmet tarafından HTTPS ile sunulur. Windows'ta kurulum ayarlar; diğerlerinde
açılana kadar **kapalıdır**:

```sh
sudo usbnexus web enable          # yalnızca bu bilgisayardan: https://localhost:3242 (parola sorar)
sudo usbnexus web enable --lan    # ağdaki diğer bilgisayarlardan da
sudo usbnexus web status          # adresler ve sertifika parmak izi
sudo usbnexus web password        # parolayı değiştir
sudo usbnexus web disable
```

- Parola Argon2 ile saklanır; aynı adresten 5 hatalı denemeden sonra giriş 60 saniye kilitlenir.
- Sertifika kendinden imzalıdır. Windows ve macOS'ta hizmet sertifikayı bilgisayarın güvenilen
  sertifikalarına ekler; o bilgisayardaki tarayıcılar uyarısız açar. Başka bilgisayarlar (ve Linux) ilk
  girişte uyarır; `web status` çıktısındaki parmak iziyle doğrulayın. `https://` yazmadan
  `localhost:3242` yazılırsa yönlendirilir.
- Oturum çerezi `HttpOnly; Secure; SameSite=Strict`, sayfalar sıkı bir CSP ile sunulur.
- Web arayüzünün kendi ayarları (açık/kapalı, ağdan erişim, port, parola) masaüstü uygulamasından,
  komut satırından ya da web arayüzünün kendisinden değiştirilebilir (bu sayfayı erişilemez kılacak bir
  değişiklikten önce uyarır).

## Derleme (geliştiriciler için)

Kurulum paketlerini kullananların bu bölümle işi yok; paketler gereken kütüphaneleri kendileri
kurar. Kaynak koddan derlemek için Linux'ta önce sistem kütüphaneleri gerekir:

```sh
sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev
```

```sh
cargo build --release      # çıktılar: target/release/usbnexus, target/release/usbnexus-desktop
cargo test --workspace
```

## Komut satırından kullanım (Linux)

Paketle kurulan hizmet çekirdek modüllerini (`usbip-host`, `vhci-hcd`) kendisi yükler; eksiklerse
masaüstü ve web arayüzü kurulacak paketi söyler. Hizmet olmadan, elle denemek için:

```sh
# Sunucu (USB cihazının takılı olduğu bilgisayar)
sudo modprobe usbip-host                    # yalnızca hizmet çalışmıyorsa
sudo usbnexus local                         # paylaşılabilecek cihazları listeler
sudo usbnexus serve --export 1-2 --pair     # 1-2 cihazını paylaşır, PIN gösterir
sudo usbnexus pin                           # (çalışan sunucu için) yeni PIN üretir

# İstemci (cihazı kullanacak bilgisayar)
sudo modprobe vhci-hcd                      # yalnızca hizmet çalışmıyorsa
sudo usbnexus discover                      # ağdaki sunucuları bulur
sudo usbnexus pair ofis-pc                  # ofis-pc'deki kullanıcı kabul eder (ya da: --pin 123456)
sudo usbnexus list ofis-pc                  # paylaşılan cihazları listeler
sudo usbnexus attach ofis-pc 1-2            # cihazı bağlar; bağlantı koparsa kendisi yeniden bağlanır
```

Ulaşılabilen başka ağlardaki (örneğin bir yönlendirici ya da güvenlik duvarı arkasındaki) bilgisayarlar
mDNS ile bulunamaz; o ağların IP bloklarını Ayarlar → Diğer ağlar bölümüne ekleyin ya da:

```sh
sudo usbnexus networks 192.168.12.0/24     # bu bloğu da tara (en fazla /22); durdurmak için --clear
```

Bağlantı TLS 1.3 ile şifrelenir. İki taraf da birbirini eşleştirme sırasında kaydedilen sertifika
parmak iziyle doğrular. Sunucunun IP adresi değişse bile istemci onu yerel ağda (mDNS) parmak izinden
yeniden bulur.

### Takılıp çıkarılan cihazlar

Paylaşılan cihazlar bağlantı noktasıyla değil **VID:PID + seri numarasıyla** tanınır; cihaz hangi USB
bağlantı noktasına takılırsa takılsın paylaşılmaya devam eder. Seri numarası olmayan cihazlar
bağlantı noktasından izlenir (arayüzde "bağlantı noktasıyla izleniyor" notu görünür).

- Çıkarılan paylaşılmış cihaz listede "takılı değil" olarak kalır, geri takılınca yeniden paylaşılır.
- İstemci cihaz yoksa "cihaz bekleniyor" durumunda kalır ve cihaz takılınca kendiliğinden bağlanır.
- Sunucu cihaz listesini birkaç saniyede bir yoklar. Eski (bus id ile kaydedilmiş) ayarlar kendiliğinden
  taşınır.

```sh
sudo usbnexus local                                   # CİHAZ KİMLİĞİ sütunu: 0781:5567:4C5300…
sudo usbnexus attach ofis-pc 0781:5567:4C5300…        # kimlikle (bus id de kabul edilir)
```

### Erişim denetimi ve kullanım kaydı

Kimlik bilgisayar başınadır (eşleştirilmiş sertifika) ve eşleştirme her zaman gereklidir. Bir cihaz
paylaşılırken uygulama kimlerin kullanabileceğini sorar: **eşleştirilmiş her bilgisayar** ya da
**yalnızca seçili bilgisayarlar**; bu seçim daha sonra cihazın ayrıntılarından değiştirilebilir. Bir
bilgisayarın kullanamayacağı cihazlar ona hiç gösterilmez; izin kaldırıldığında etkin bağlantı hemen
kesilir. (0.1.x'te sunucu genelinde bir "kısıtlı" ayar vardı; güncellemede her cihazın kendi ayarına
dönüştürülür.)

Eşleştirme istekleri reddedilebilir ya da kalıcı olarak engellenebilir; engellenen bilgisayarlar "Ağdaki
bilgisayarlar" sayfasında listelenir ve engel oradan kaldırılabilir.

```sh
sudo usbnexus access                                     # paylaşılan cihazları kimler kullanabilir
sudo usbnexus access 0781:5567:4C5300… --only laptop     # ya da: --everyone
sudo usbnexus history               # eşleştirmeler, yanlış PIN'ler, kullanım, reddedilen istekler
sudo usbnexus history --csv > kayit.csv
```

Kullanım kaydı `usage.log` dosyasında tutulur: 90 gün (Ayarlar'dan değiştirilebilir), en fazla 10 MB.

### Güncellemeler

Hizmet GitHub'da günde bir kez yeni sürüm arar (Ayarlar → Güncellemeler; kapatılabilir). "Güncelle"
düğmesi kuruluma uygun paketi (Windows kurulumu, `.deb`, `.rpm`) indirir, imzasını programa gömülü
anahtarla doğrular ve kurar; hizmet kendiliğinden yeniden başlar. Elle yapılmış kurulumlar yalnızca
bildirim alır.

```sh
sudo usbnexus update --check     # yalnızca bak
sudo usbnexus update             # bak ve kur
```

## Platform durumu

| Senaryo | Sürücü | Durum |
|---|---|---|
| Windows sunucu (bilgisayardaki cihazı paylaşma) | VBoxUSB (Oracle + Microsoft imzalı, GPL-3.0), pakette | Çalışıyor (Windows 11'de denendi) |
| Windows istemci | usbip-win2 (Microsoft attestation imzalı, BSD-2-Clause), pakette | Çalışıyor (Windows 11'de denendi; [ayrıntılar](packaging/windows/README.tr.md)) |
| Linux sunucu ↔ Linux istemci | Çekirdekteki `usbip-host` / `vhci-hcd` | Yazıldı; donanım testi bekliyor |
| Masaüstü uygulaması | Tauri; Windows'ta hizmetle adlandırılmış kanal, Linux/macOS'ta Unix soketi | Windows'ta denendi; Linux/macOS bekliyor |
| Web arayüzü | Hizmet tarafından HTTPS ile sunulur | Denendi (yerel ve ağdan) |
| macOS sunucu | libusb (programa gömülü) | Yazıldı; macOS'un kendi sürücüsünü kullandığı cihazlar hariç ([ayrıntılar](packaging/macos/README.tr.md)) |
| macOS istemci | — | Mümkün değil (Apple sanal USB denetleyiciye izin vermiyor) |

## Lisans

USB Nexus özgür yazılımdır: [GNU Genel Kamu Lisansı sürüm 3](LICENSE) veya (tercihinize göre) daha sonraki
bir sürümün koşulları altında yeniden dağıtabilir ve/veya değiştirebilirsiniz (`GPL-3.0-or-later`).
