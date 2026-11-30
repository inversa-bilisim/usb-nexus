# Changelog

The section for a version tag becomes the text of its GitHub release
(`release.yml` copies it into the draft). Keep the English part first and
the Turkish part after the `---` line of each version.

## Unreleased

- **Pairing works both ways.** Pairing two computers once with a PIN now
  lets each use the other's shared devices (access settings still apply).
  Until now the computer that typed the PIN could use the other's devices
  but not the other way round, which needed a second pairing. Computers
  paired with an older version keep their one-way pairing; pair them again
  from the other side if needed.
- Desktop app and web interface: after pairing, the other computer's
  devices open right away. Before, the computer kept its "Pair" button
  until the app was restarted.
- Linux: the "allow this user" button works at once (the package now
  installs `acl` and `pkexec`); the command shown next to it carries the
  real user name and can be copied.

---

- **Eşleştirme iki yönlü.** İki bilgisayar bir kez PIN ile eşleştirildiğinde
  artık her biri diğerinin paylaştığı cihazları kullanabiliyor (erişim
  ayarları yine geçerli). Şimdiye kadar yalnızca PIN'i giren bilgisayar
  diğerinin cihazlarını kullanabiliyordu; tersi için ikinci bir eşleştirme
  gerekiyordu. Eski sürümle eşleştirilmiş bilgisayarlar tek yönlü kalır;
  gerekirse diğer taraftan bir kez daha eşleştirin.
- Masaüstü uygulaması ve web arayüzü: eşleştirmeden sonra diğer
  bilgisayarın cihazları hemen açılıyor. Önceden bilgisayar, uygulama
  yeniden açılana kadar "Eşleştir" düğmesiyle kalıyordu.
- Linux: "Bu kullanıcıya izin ver" düğmesi hemen etkili oluyor (paket artık
  `acl` ve `pkexec` paketlerini de kuruyor); yanındaki komut gerçek
  kullanıcı adını içeriyor ve kopyalanabiliyor.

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
