# Changelog

The section for a version tag becomes the text of its GitHub release
(`release.yml` copies it into the draft). Keep the English part first and
the Turkish part after the `---` line of each version.

## 1.1.3

Upgrading keeps shared devices, paired computers and settings.

- **Computers on the network:** a device added to this computer shows its
  real state in the computer's panel ("Waiting for the device", "Paused",
  "Connecting", ...), like on *This computer*. Until now it said
  "Connected" even when the device was not plugged in on the other
  computer.
- **Settings → Web interface:** the addresses are listed beside the
  settings, one per line, and open in the browser when clicked.

---

Güncellemede paylaşılan cihazlar, eşleştirilmiş bilgisayarlar ve ayarlar
korunur.

- **Ağdaki bilgisayarlar:** bu bilgisayara eklenmiş bir cihaz, bilgisayarın
  panelinde de *Bu bilgisayar* sayfasındaki gerçek durumunu gösterir
  ("Cihaz bekleniyor", "Durduruldu", "Bağlanıyor" vb.). Şimdiye kadar
  cihaz diğer bilgisayara takılı değilken bile "Bağlı" yazıyordu.
- **Ayarlar → Web arayüzü:** adresler ayarların yanında alt alta
  listelenir; tıklanınca tarayıcıda açılır.

## 1.1.2

Upgrading keeps shared devices, paired computers and settings.

- **Windows: updating from the app works.** "Install update" in the app or
  the web interface stopped the USB Nexus service without installing
  anything: the installer, started in the background by the service,
  could not close the open desktop app and gave up. It now closes the app
  itself and opens it again when the update is installed. Should an
  installation stop half-way, the service and the app are started again,
  so the computer keeps working with the version it had. Computers with
  1.0.0 or 1.1.1 can update to this version from the app.
  **If a computer was left without its service** ("The USB Nexus service
  is not running" after updating), install this version by hand with
  `USB.Nexus_1.1.2_x64-setup.exe` from this page, or start the service
  again in an administrator PowerShell: `Start-Service usbnexus`.
- Windows: the installer waits until the service has really stopped
  before replacing its files, and the service's messages are written to
  `service.log` in `C:\ProgramData\USB Nexus`.

---

Güncellemede paylaşılan cihazlar, eşleştirilmiş bilgisayarlar ve ayarlar
korunur.

- **Windows: uygulama içinden güncelleme çalışıyor.** Uygulamadaki ya da
  web arayüzündeki "Güncellemeyi kur" düğmesi USB Nexus hizmetini
  durduruyor, ama hiçbir şey kurmuyordu: hizmetin arka planda başlattığı
  kurulum programı açık olan masaüstü uygulamasını kapatamayınca
  vazgeçiyordu. Artık uygulamayı kendisi kapatıyor ve güncelleme
  kurulunca yeniden açıyor. Kurulum yarıda kalırsa hizmet ve uygulama
  yeniden başlatılır; bilgisayar eski sürümüyle çalışmaya devam eder.
  1.0.0 ve 1.1.1 kullanan bilgisayarlar bu sürüme uygulama içinden
  güncellenebilir.
  **Güncellemeden sonra hizmeti durmuş kalan bir bilgisayar varsa**
  ("USB Nexus hizmeti çalışmıyor"), bu sürümü bu sayfadaki
  `USB.Nexus_1.1.2_x64-setup.exe` ile elle kurun ya da yönetici olarak
  açılmış PowerShell'de hizmeti yeniden başlatın: `Start-Service usbnexus`.
- Windows: kurulum programı dosyaları değiştirmeden önce hizmetin gerçekten
  durmasını bekliyor; hizmetin mesajları `C:\ProgramData\USB Nexus`
  içindeki `service.log` dosyasına da yazılıyor.

## 1.1.1

Upgrading keeps shared devices, paired computers and settings. (1.1.0
was not published because its Windows installer could not be built;
1.1.1 is the same version with that fixed.)

- **Computers have names you choose.** The Windows installer asks for this
  computer's name (the Windows name is filled in and can be changed); it
  can be changed later with the pencil next to the name on *This
  computer*, in the web interface or with `usbnexus name`. Other computers
  show this name, and the Windows (system) name next to the IP address.
  A new name reaches paired computers the next time they connect, without
  pairing again. Using a name that another computer already has is
  allowed, with a warning. Computers still on 1.0.0 keep showing the old
  names until they are updated too.
- **The right address in the sidebar.** The address of the network card
  is shown first; VPN and virtual adapters (WireGuard, OpenVPN, Hyper-V,
  VirtualBox, Docker, ...) come last.
- **Computers on the network:** the online state is next to the
  computer's name and "Unpair" at the top; the pairing date moved under
  "Details". A device this computer uses shows "Connected" next to its
  name and a "Detach" button.
- Settings are more compact.
- **Linux (Fedora/RHEL/openSUSE): one package.** The desktop app, the
  service and the command line tool are now a single `usbnexus` `.rpm`
  (`sudo dnf install ./usbnexus-*.rpm`). The desktop package of 1.0.0
  could not be installed with dnf ("nothing provides usbnexus >= 0.1.0");
  the new package replaces both old ones and keeps the settings. Like the
  `.deb`, it pulls in GTK and WebKitGTK.

---

Güncellemede paylaşılan cihazlar, eşleştirilmiş bilgisayarlar ve ayarlar
korunur. (1.1.0, Windows kurulumu derlenemediği için yayımlanmadı; 1.1.1
aynı sürümün bu hatası giderilmiş hâlidir.)

- **Bilgisayarlara istediğiniz adı verebilirsiniz.** Windows kurulumu bu
  bilgisayarın adını sorar (Windows adı hazır gelir, değiştirilebilir);
  ad sonradan *Bu bilgisayar* sayfasında adın yanındaki kalemle, web
  arayüzünden ya da `usbnexus name` ile değiştirilebilir. Diğer
  bilgisayarlar bu adı, IP adresinin yanında da Windows (sistem) adını
  gösterir. Yeni ad, eşleştirilmiş bilgisayarlara bir sonraki
  bağlantıda, yeniden eşleştirmeden ulaşır. Başka bir bilgisayarın
  kullandığı ad uyarıyla birlikte verilebilir. Hâlâ 1.0.0 kullanan
  bilgisayarlar, onlar da güncellenene kadar eski adları gösterir.
- **Sol menüde doğru adres.** Önce ağ kartının adresi gösterilir; VPN ve
  sanal bağdaştırıcılar (WireGuard, OpenVPN, Hyper-V, VirtualBox, Docker
  vb.) sona gider.
- **Ağdaki bilgisayarlar:** çevrimiçi durumu bilgisayarın adının
  yanında, "Eşleştirmeyi kaldır" üstte; eşleştirme tarihi "Ayrıntılar"
  altına taşındı. Bu bilgisayarın kullandığı bir cihazın adının yanında
  "Bağlı" yazar, sağda "Çıkar" düğmesi vardır.
- Ayarlar sayfası daha derli toplu.
- **Linux (Fedora/RHEL/openSUSE): tek paket.** Masaüstü uygulaması, hizmet
  ve komut satırı aracı artık tek bir `usbnexus` `.rpm` paketi
  (`sudo dnf install ./usbnexus-*.rpm`). 1.0.0'ın masaüstü paketi dnf ile
  kurulamıyordu ("nothing provides usbnexus >= 0.1.0"); yeni paket iki
  eski paketin yerini alır ve ayarları korur. `.deb` gibi GTK ve
  WebKitGTK'yı da kurar.

## 1.0.0

The first stable version. Upgrading keeps shared devices, paired computers
and settings.

- **A simpler interface.** Four pages instead of six. *This computer*
  shows its name and address, its USB devices (shared ones first) and the
  devices of other computers it uses, which can be paused, resumed or
  removed. *Computers on the network* lists paired computers and others
  found on the network; clicking a paired computer shows the devices it
  shares with an "Add" button. The sidebar shows the computer's name and
  address; fingerprints moved into "Details".
- **Pairing without a PIN.** Click "Pair" next to a computer: its user
  sees the request with a six-digit code that this computer shows too,
  and accepts. Requests can be rejected or blocked for good (blocked
  computers can be unblocked); after three unanswered or rejected
  requests a computer waits ten minutes. Pairing with a PIN still works.
- **Pairing works both ways.** One pairing lets each computer use the
  other's shared devices, as far as their permissions allow.
- **Who may use a device is chosen when it is shared:** every paired
  computer, or only selected ones. The server-wide setting and the
  first-run question are gone; a "restricted" setting of 0.1.x is kept
  device by device. Devices a computer may not use are not offered to it.
  Command line: `usbnexus access` replaces `usbnexus policy`.
- **Other networks.** Computers behind a router or firewall (for example
  two networks joined by OPNsense) are found by adding their address
  block, e.g. `192.168.12.0/24`, in Settings → Other networks
  (`usbnexus networks`); paired computers that changed address are found
  there again.
- **Updates from GitHub.** The service looks for a new version once a day
  (can be turned off) and installs it with one click after checking its
  signature. Command line: `usbnexus update`.
- **Linux (Debian/Ubuntu): one package** for the desktop app, the service
  and the command line tool, which replaces both 0.1.1 packages. It needs
  Debian 12 or Ubuntu 22.04 or newer; headless servers install the binary
  and the service by hand (packaging/linux/README.md). Fedora/RHEL/openSUSE
  stay two `.rpm` packages.
- Linux: the "allow this user" button works at once (the package installs
  `acl` and `pkexec`); the command next to it shows the real user name and
  can be copied.
- Desktop app: exporting the history as CSV works (a save dialog opens).
- No macOS package in the releases any more; build it on a Mac with
  `packaging/macos/build-pkg.sh` if needed.

---

İlk kararlı sürüm. Güncellemede paylaşılan cihazlar, eşleştirilmiş
bilgisayarlar ve ayarlar korunur.

- **Daha sade arayüz.** Altı yerine dört sayfa. *Bu bilgisayar* sayfasında
  bilgisayarın adı ve adresi, USB aygıtları (paylaşılanlar üstte) ve
  kullandığı başka bilgisayarların cihazları var; bunlar durdurulabilir,
  yeniden başlatılabilir ya da silinebilir. *Ağdaki bilgisayarlar*
  sayfası eşleştirilmiş bilgisayarları ve ağda bulunan diğerlerini
  listeler; eşleştirilmiş bir bilgisayara tıklayınca paylaştığı cihazlar
  "Ekle" düğmesiyle görünür. Sol menüde bilgisayarın adı ve adresi var;
  parmak izleri "Ayrıntılar" altına taşındı.
- **PIN'siz eşleştirme.** Bir bilgisayarın yanındaki "Eşleştir"e basın:
  oradaki kullanıcı, bu bilgisayarda da görünen altı haneli kodla birlikte
  isteği görür ve kabul eder. İstekler reddedilebilir ya da kalıcı olarak
  engellenebilir (engel kaldırılabilir); yanıtsız ya da reddedilmiş üç
  istekten sonra bilgisayar on dakika bekler. PIN ile eşleştirme de
  çalışmaya devam ediyor.
- **Eşleştirme iki yönlü.** Tek eşleştirmeyle iki bilgisayar da
  birbirinin paylaştığı cihazları, izinler ölçüsünde kullanabilir.
- **Cihazı kimlerin kullanabileceği paylaşırken seçilir:** eşleştirilmiş
  her bilgisayar ya da yalnızca seçilenler. Sunucu genelindeki ayar ve
  ilk açılış sorusu kalktı; 0.1.x'teki "kısıtlı" ayar cihaz cihaz korunur.
  Bir bilgisayarın kullanamayacağı cihazlar ona gösterilmez. Komut
  satırında `usbnexus policy` yerine `usbnexus access` var.
- **Diğer ağlar.** Bir yönlendirici ya da güvenlik duvarı arkasındaki
  bilgisayarlar (örneğin OPNsense ile birleştirilmiş iki ağ), IP blokları
  (ör. `192.168.12.0/24`) Ayarlar → Diğer ağlar bölümüne eklenerek bulunur
  (`usbnexus networks`); adresi değişen eşleştirilmiş bilgisayarlar da
  orada yeniden bulunur.
- **GitHub'dan güncelleme.** Hizmet günde bir kez yeni sürüm arar
  (kapatılabilir) ve imzasını doğruladıktan sonra tek tıkla kurar. Komut
  satırı: `usbnexus update`.
- **Linux (Debian/Ubuntu): tek paket.** Masaüstü uygulaması, hizmet ve
  komut satırı aracı tek bir `.deb`'de; 0.1.1'in iki paketinin yerini
  alır. Debian 12 ya da Ubuntu 22.04 veya daha yenisi gerekir; ekransız
  sunucularda ikili ve hizmet elle kurulur (packaging/linux/README.tr.md).
  Fedora/RHEL/openSUSE'de iki `.rpm` paketi kalıyor.
- Linux: "Bu kullanıcıya izin ver" düğmesi hemen etkili oluyor (paket
  `acl` ve `pkexec` paketlerini de kuruyor); yanındaki komut gerçek
  kullanıcı adını gösteriyor ve kopyalanabiliyor.
- Masaüstü uygulaması: geçmişi CSV olarak dışa aktarma çalışıyor
  (kaydetme penceresi açılır).
- Sürümlerde artık macOS paketi yok; gerekirse bir Mac'te
  `packaging/macos/build-pkg.sh` ile üretilir.

## 0.1.2

- **Linux (Debian/Ubuntu): one package.** The desktop app, the service and
  the command line tool are now a single `.deb`, which can also be opened
  with the desktop's software installer. Up to 0.1.1 the desktop package
  needed the separate service package installed together with it;
  installing only the desktop package (the obvious one) failed with a
  dependency error. The new package replaces both old ones and keeps the
  settings, keys and paired computers. It needs Debian 12 or Ubuntu 22.04
  or newer.
- The package also pulls in GTK and WebKitGTK; on a headless server that
  runs only the service, install the binary and the service by hand
  (packaging/linux/README.md).
- Fedora/RHEL/openSUSE stay two `.rpm` packages, installed together.
- No macOS package any more in the releases; build it on a Mac with
  `packaging/macos/build-pkg.sh` if needed.
- Desktop app: exporting the history as CSV now works (a save dialog
  opens).

---

- **Linux (Debian/Ubuntu): tek paket.** Masaüstü uygulaması, hizmet ve
  komut satırı aracı artık tek bir `.deb`; masaüstünün yazılım
  yükleyicisiyle de açılabiliyor. 0.1.1'e kadar masaüstü paketi ayrı
  hizmet paketiyle birlikte kurulmak zorundaydı; yalnızca masaüstü paketini
  (akla gelen dosyayı) kurmak bağımlılık hatası veriyordu. Yeni paket iki
  eskisinin yerini alır; ayarlar, anahtarlar ve eşleşmiş bilgisayarlar
  korunur. Debian 12 ya da Ubuntu 22.04 veya daha yenisi gerekir.
- Paket GTK ve WebKitGTK'yı da kurar; yalnızca hizmeti çalıştıran ekransız
  bir sunucuda ikili ve hizmet elle kurulur (packaging/linux/README.tr.md).
- Fedora/RHEL/openSUSE'de iki `.rpm` paketi kalıyor, birlikte kurulur.
- Sürümlerde artık macOS paketi yok; gerekirse bir Mac'te
  `packaging/macos/build-pkg.sh` ile üretilir.
- Masaüstü uygulaması: geçmişi CSV olarak dışa aktarma artık çalışıyor
  (kaydetme penceresi açılır).

## 0.1.1

Second pre-release. Tested on two Windows 11 computers, including moving a
shared USB stick between ports while another computer uses it. Linux and
macOS packages are built but not yet tried on real hardware.

- **Hotplug:** a device that is unplugged and plugged in again (also on
  another port) comes back to the computer using it by itself, without
  errors. The server waits for the operating system to finish setting up a
  freshly plugged-in device, ends the session of an unplugged device at
  once, and the client waits briefly before attaching again.
- **Languages:** German, Spanish, French, Italian, Portuguese (Brazil),
  Russian, Japanese and Simplified Chinese, in the app, the web interface,
  the command line and the installer (English and Turkish as before).
- **Web interface:** its own settings (on/off, this computer or the whole
  network, port, password) can now be changed from the web interface too.
  It asks before a change that would cut the current page off, follows a
  port change, and keeps you signed in. A port used by another program is
  refused before anything is saved.
- **Desktop app:** the history CSV export opens a save dialog.
- **Diagnostics:** `usbnexus log debug` makes the service log in detail;
  `usbnexus log info` returns to normal.

Known limitations: the installer is not code-signed (Windows SmartScreen
shows "More info → Run anyway"); the installer itself is in English for
languages it does not have.

---

İkinci ön sürüm. İki Windows 11 bilgisayarda denendi; paylaşılan bir USB
bellek başka bir bilgisayar kullanırken porttan porta taşındı. Linux ve
macOS paketleri derleniyor ama gerçek donanımda henüz denenmedi.

- **Çıkar-tak:** Çıkarılıp yeniden takılan (başka porta da olsa) cihaz, onu
  kullanan bilgisayara hatasız geri geliyor. Sunucu yeni takılan cihazın
  işletim sistemince kurulmasını bekliyor, çıkarılan cihazın oturumunu
  hemen kapatıyor, istemci yeniden bağlanmadan önce kısa süre bekliyor.
- **Diller:** Almanca, İspanyolca, Fransızca, İtalyanca, Portekizce
  (Brezilya), Rusça, Japonca ve Basitleştirilmiş Çince; uygulamada, web
  arayüzünde, komut satırında ve kurulum sihirbazında (İngilizce ve Türkçe
  eskisi gibi).
- **Web arayüzü:** Kendi ayarları (açık/kapalı, yalnızca bu bilgisayar ya
  da tüm ağ, port, parola) artık web arayüzünden de değiştirilebiliyor.
  Sayfayı erişilemez kılacak değişiklikten önce soruyor, port değişince
  yeni adrese gidiyor, oturum açık kalıyor. Başka programın kullandığı
  port kaydedilmeden reddediliyor.
- **Masaüstü uygulaması:** Geçmiş CSV dışa aktarma kaydetme penceresi açıyor.
- **Sorun giderme:** `usbnexus log debug` hizmetin ayrıntılı günlük
  tutmasını sağlar; `usbnexus log info` normale döndürür.

Bilinen sınırlar: kurulum dosyası kod imzalı değil (Windows SmartScreen'de
"Daha fazla bilgi → Yine de çalıştır"); kurulum sihirbazının bilmediği
dillerde sihirbaz İngilizce.

## 0.1.0

First pre-release: USB over IP inside mutually authenticated TLS with PIN
pairing, automatic discovery and reconnection; server and client roles;
device details, waiting queue and automatic handover; access control and
usage log; web interface; Windows installer with role selection and the
bundled usbip-win2 driver; Linux deb/rpm and macOS pkg packages; English
and Turkish interface.

---

İlk ön sürüm: karşılıklı doğrulamalı TLS içinde USB over IP, PIN ile
eşleştirme, otomatik bulma ve yeniden bağlanma; sunucu ve istemci rolleri;
cihaz ayrıntıları, bekleme sırası ve otomatik devir; erişim denetimi ve
kullanım kaydı; web arayüzü; rol seçimli ve usbip-win2 sürücüsü gömülü
Windows kurulumu; Linux deb/rpm ve macOS pkg paketleri; Türkçe ve
İngilizce arayüz.
