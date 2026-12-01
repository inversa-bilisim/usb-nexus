# SPDX-License-Identifier: GPL-3.0-or-later
# USB Nexus user interface strings — Turkish.

## Command line help

app-about = Güvenli USB-over-IP: USB cihazlarını ağ üzerinden şifreli, eşleştirmeli ve otomatik yeniden bağlanarak paylaşın.
arg-lang = Arayüz dili (ör. en, tr). Varsayılan: sistem dili.
arg-state-dir = Anahtarların ve eşleştirilmiş bilgisayarların tutulduğu klasör.
arg-name = Bu bilgisayarın diğerlerine görünen adı.
arg-verbose = Ayrıntılı günlük mesajlarını göster.

cmd-daemon-about = USB Nexus hizmetini çalıştır (masaüstü uygulaması bunu kullanır).
arg-allow-all-users = Hizmeti bu bilgisayardaki tüm kullanıcılar yönetebilsin (varsayılan: usbnexus grubunun üyeleri).
arg-socket = Hizmetin yerel denetim soketinin yolu.
cmd-service-about = USB Nexus Windows hizmetini kur veya kaldır.
cmd-install-about = Hizmeti kur; şimdi ve her açılışta başlat (yönetici olarak çalıştırın).
cmd-uninstall-about = Hizmeti durdur ve kaldır.
cmd-serve-about = Bu bilgisayarın USB cihazlarını paylaş.
arg-export = Paylaşılacak cihazın veri yolu kimliği (birden çok kez verilebilir). Bkz: usbnexus local
arg-listen = Dinlenecek adres ve bağlantı noktası.
arg-pair = Açılışta eşleştirmeyi başlat ve PIN kodunu göster.
arg-no-mdns = Bu sunucuyu yerel ağda duyurma.

cmd-pin-about = Çalışan sunucuyla yeni bir bilgisayarı eşleştirmek için PIN göster.
arg-seconds = PIN kodunun geçerli kalacağı süre (saniye).

cmd-local-about = Bu bilgisayara takılı USB cihazlarını listele.
cmd-discover-about = Yerel ağdaki USB Nexus sunucularını bul.
arg-timeout = Arama süresi (saniye).
cmd-pair-about = Başka bir bilgisayarla eşleştir: oradaki kullanıcı isteği kabul eder ya da gösterilen PIN'i girersiniz.
arg-server = Sunucu: eşleştirilmiş ad, parmak izi veya adres[:port].
arg-pin = Karşı bilgisayarın gösterdiği PIN (verilmezse karşı bilgisayardan onay istenir).
cmd-list-about = Bir sunucunun paylaştığı cihazları listele.
cmd-allow-user-about = Bir kullanıcının masaüstü uygulamasından hizmeti yönetmesine izin ver (usbnexus grubuna ekler).
arg-user = Kullanıcı adı.
allow-user-invalid = “{ $user }” geçerli bir kullanıcı adı değil.
allow-user-failed = “{ $user }” usbnexus grubuna eklenemedi.
allow-user-done = “{ $user }” artık USB Nexus hizmetini yönetebilir.
allow-user-relogin = Oturumu yeniden açınca geçerli olur.
cmd-attach-about = Uzaktaki bir cihazı bu bilgisayarda kullan; bağlantı koparsa kendiliğinden yeniden bağlanır.
arg-busid = Uzaktaki cihazın veri yolu kimliği.
cmd-peers-about = Eşleştirilmiş bilgisayarları listele.
cmd-forget-about = Eşleştirilmiş bir bilgisayarı kaldır.
arg-peer = Eşleştirilmiş bilgisayarın adı veya parmak izi.

## General

error-prefix = Hata: { $detail }
hint-root = Bu işlem yönetici yetkisi gerektiriyor. sudo ile yeniden deneyin.
unsupported-os = Bu komut bu işletim sisteminde henüz desteklenmiyor.
yes = evet
no = hayır

service-installed = USB Nexus hizmeti kuruldu ve başlatıldı.
service-removed = USB Nexus hizmeti kaldırıldı.

## Server

serve-started = “{ $name }” sunucusu { $addr } adresinde dinliyor.
serve-fingerprint = Parmak izi: { $fp }
serve-exporting = Paylaşılan cihazlar:
serve-no-exports = Paylaşılan cihaz yok. --export BUSID ekleyin (cihazları görmek için: usbnexus local).
serve-pairing-pin = Eşleştirme PIN kodu: { $pin } ({ $seconds } saniye geçerli)
serve-paired = “{ $name }” ile eşleştirildi.
serve-pairing-failed = { $addr } adresinden başarısız eşleştirme denemesi.
serve-exported = { $busid } artık “{ $client }” tarafından kullanılıyor.
serve-released = { $busid }, “{ $client }” tarafından bırakıldı.
serve-stopping = Durduruluyor; cihazlar normal sürücülerine geri veriliyor…
serve-mdns-failed = Yerel ağda bulunabilirlik kullanılamıyor: { $detail }
serve-bind-failed = { $busid } paylaşıma hazırlanamadı: { $detail }

## Pairing

pin-show = Eşleştirme PIN kodu: { $pin }
pin-hint = Diğer bilgisayarda { $seconds } saniye içinde “usbnexus pair { $name }” komutunu çalıştırın.
pin-no-server = Çalışan bir USB Nexus sunucusu bulunamadı. Başlatmak için: usbnexus serve
pair-enter-pin = Sunucuda görünen PIN kodunu girin:
pair-waiting = “{ $name }” bilgisayarının kabul etmesi bekleniyor. Orada { $code } kodunun göründüğünü kontrol edin…
pair-ok = “{ $name }” ile eşleştirildi ({ $fp }).
pair-already = “{ $name }” ile zaten eşleştirilmiş.

## Devices

local-header = Bu bilgisayardaki USB cihazları:
local-empty = USB cihazı bulunamadı.
list-header = “{ $name }” tarafından paylaşılan cihazlar:
list-empty = Bu sunucu hiçbir cihaz paylaşmıyor.
list-in-use = kullanımda
col-busid = VERİ YOLU
col-id = VID:PID
col-speed = HIZ
col-product = ÜRÜN
col-driver = SÜRÜCÜ
col-state = DURUM
col-name = AD
col-fingerprint = PARMAK İZİ
col-address = ADRES

## Discovery and peers

discover-searching = Yerel ağda aranıyor…
discover-none = Hiç USB Nexus sunucusu bulunamadı.
discover-paired = eşleştirilmiş
peers-empty = Henüz eşleştirilmiş bilgisayar yok.
forget-ok = “{ $name }” kaldırıldı.
forget-unknown = “{ $peer }” ile eşleşen bir bilgisayar yok.

## Attaching

attach-connecting = { $addr } adresine bağlanılıyor…
attach-attached = { $busid } bağlandı (sanal bağlantı noktası { $port }).
attach-disconnected = Bağlantı koptu: { $reason }
attach-retrying = { $seconds } saniye sonra yeniden bağlanılacak…
attach-detached = Cihaz ayrıldı.
attach-stop-hint = Ayırmak için Ctrl+C tuşlarına basın.

## Errors

err-pairing-required = “{ $name }” henüz bu bilgisayarla eşleştirilmemiş. Çalıştırın: usbnexus pair { $target }
err-not-found = Sunucu ağda bulunamadı.
err-version = Sunucu, USB Nexus'un uyumsuz bir sürümünü çalıştırıyor.
err-not-trusted = Bu bilgisayar sunucuyla eşleştirilmemiş.
err-pairing-closed = Sunucuda eşleştirme açık değil. Sunucuda şunu çalıştırın: usbnexus pin
err-pairing-failed = Eşleştirme başarısız. PIN kodunu kontrol edip yeniden deneyin.
err-pairing-rejected = Karşı bilgisayar eşleştirme isteğini reddetti.
err-pairing-timeout = Eşleştirme isteği zamanında yanıtlanmadı. Yeniden deneyin ya da PIN ile eşleştirin.
err-try-later = Çok fazla eşleştirme isteği gönderildi. Birkaç dakika sonra yeniden deneyin.
err-approval-unsupported = Karşı bilgisayarda eski bir USB Nexus var; yalnızca PIN ile eşleşebilir.
err-no-such-device = Sunucu bu cihazı paylaşmıyor.
err-device-busy = Cihaz başka bir bilgisayar tarafından kullanılıyor.
err-internal = Sunucu bir iç hata bildirdi.
err-protocol = Sunucudan beklenmeyen yanıt alındı.
err-connection-lost = Bilgisayarla bağlantı koptu.
err-unsupported = Bu özellik bu işletim sisteminde henüz kullanılamıyor.
err-driver-missing = usbip-win2 sürücüsü kurulu değil. USB Nexus kurulumunu yeniden çalıştırıp usbip-win2 kurulumunu onaylayın.
err-driver-outdated = Kurulu usbip-win2 sürücüsü çok eski. USB Nexus kurulumunu yeniden çalıştırıp usbip-win2 güncellemesini onaylayın.
err-vboxusb-missing = Paylaşım için gereken VirtualBox USB sürücüleri kurulu değil. USB Nexus'u yeniden kurun.
err-device-in-use-by-os = İşletim sistemi bu cihazı kendi sürücüsüyle kullanıyor; bu yüzden bu bilgisayardan paylaşılamıyor.
err-unreachable = Bilgisayara ulaşılamadı. Açık ve ağa bağlı olduğundan emin olun.
err-cancelled = İşlem iptal edildi.
err-permission-denied = USB Nexus gerekli izinlere sahip değil.
err-invalid = İstek anlaşılamadı.
err-other = Bir şeyler ters gitti: { $detail }

## Help layout

help-usage = Kullanım:
help-arguments = Argümanlar
help-options = Seçenekler
help-commands = Komutlar
arg-help = Yardımı göster.
arg-version = Sürümü göster.

## Peers

peers-servers = Eşleştirilmiş sunucular (bu bilgisayar onların cihazlarını kullanabilir):
peers-clients = Eşleştirilmiş istemciler (bu bilgisayarın cihazlarını kullanabilir):

## Desktop app

gui-nav-this-computer = Bu bilgisayar
gui-nav-network = Ağdaki bilgisayarlar
gui-language = Dil
gui-share = Paylaş
gui-shared = Paylaşılıyor
gui-not-shared = Paylaşılmıyor
gui-used-by = { $name } kullanıyor
gui-no-local-devices = Bu bilgisayarda USB cihazı bulunamadı.
gui-unnamed-device = USB cihazı
gui-pin-title = Eşleştirme PIN kodu
gui-pin-body = Bu PIN kodunu diğer bilgisayarda girin.
gui-pin-remaining = { $seconds } saniye daha geçerli
gui-pin-expired = PIN kodunun süresi doldu.
gui-pin-stop = Eşleştirmeyi durdur
gui-close = Kapat
gui-cancel = Vazgeç
gui-network-title = Ağdaki bilgisayarlar
gui-network-subtitle = Yerel ağınızda bulunan USB Nexus bilgisayarları.
gui-refresh = Yenile
gui-searching = Ağda aranıyor…
gui-none-found = Bilgisayar bulunamadı. Diğer bilgisayarda USB Nexus'un çalıştığından emin olun ya da adresle ekleyin.
gui-add-by-address = Adresle ekle
gui-address = Adres
gui-address-hint = ör. 192.168.1.20
gui-pair = Eşleştir
gui-paired = Eşleştirilmiş
gui-pair-title = { $name } ile eşleştir
gui-pair-body = { $name } üzerinde “Ağdaki bilgisayarlar” sayfasını açın, “Bu bilgisayarın PIN'i” düğmesine basın ve orada görünen PIN kodunu yazın.
gui-pin = PIN kodu
gui-pair-done = { $name } ile eşleştirildi.
gui-no-remote-devices = Bu bilgisayar hiçbir cihaz paylaşmıyor.
gui-connect = Bağlan
gui-disconnect = Bağlantıyı kes
gui-in-use-elsewhere = Başka bir bilgisayar kullanıyor
gui-state-connecting = Bağlanıyor…
gui-state-attached = Bağlı
gui-state-retrying = { $seconds } sn içinde yeniden bağlanacak
gui-state-stopped = Bağlantı kesildi
gui-state-failed = Başarısız
gui-reconnect = Yeniden bağlan
gui-remove = Kaldır
gui-paired-empty = Henüz yok.
gui-remove-confirm = { $name } kaldırılsın mı? Yeniden kullanmak için tekrar eşleştirmeniz gerekecek.
gui-fingerprint = Parmak izi
gui-service-denied-title = Bu kullanıcı USB Nexus hizmetini yönetemiyor
gui-service-denied-body = Yalnızca yöneticiler ve usbnexus grubundakiler yönetebilir. Bu kullanıcıya izin verin (yönetici parolası sorulur) ya da yönetici olarak şunu çalıştırın:
gui-service-denied-command = Komut:
gui-service-denied-user = KULLANICI
gui-grant-access = Bu kullanıcıya izin ver
gui-grant-access-done = İzin verildi.
gui-setup-kernel-modules = USB paylaşımı için gereken çekirdek modülleri eksik: { $modules }. Kurun; hizmet onları kendisi yükler:
gui-setup-kernel-modules-nocmd = Çoğu dağıtımda çekirdek paketiyle gelirler (Ubuntu: linux-modules-extra, Fedora: kernel-modules-extra).
gui-service-down-title = USB Nexus hizmeti çalışmıyor
gui-service-down-body = Hizmeti başlatın; bu pencere ona kendiliğinden bağlanır.
gui-service-down-linux = Linux'ta şunu çalıştırın:
gui-service-down-windows = Windows'ta yönetici olarak şunu çalıştırın:
gui-service-down-macos = macOS'ta şunu çalıştırın:
gui-retry = Yeniden dene
gui-details = Ayrıntılar
err-service-unavailable = USB Nexus hizmetine ulaşılamadı.

## Web interface

gui-web-login-title = { $name } oturumunu aç
gui-web-password = Parola
gui-web-sign-in = Giriş yap
gui-web-sign-out = Çıkış yap
gui-web-wrong-password = Parola yanlış.
gui-web-locked = Çok fazla deneme. { $seconds } saniye sonra yeniden deneyin.
cmd-web-about = Web arayüzünü aç veya kapat.
cmd-enable-about = Web arayüzünü aç (ilk seferde parola sorar).
cmd-disable-about = Web arayüzünü kapat.
cmd-password-about = Web arayüzü parolasını değiştir.
cmd-status-about = Web arayüzünün açık olup olmadığını ve adresini göster.
arg-lan = Ağdaki diğer bilgisayarlardan erişime izin ver.
arg-port = Web arayüzünün TCP bağlantı noktası.
web-on = Web arayüzü açık:
web-off = Web arayüzü kapalı.
web-local-only = Yalnızca bu bilgisayardan açılabilir. Diğer bilgisayarlar için --lan kullanın.
web-fingerprint = Tarayıcı sertifika uyarısı verecek; sertifikanın parmak izi şu olmalı: { $fp }
web-trusted = Bu bilgisayardaki tarayıcılar sertifikaya güvenir; başka bilgisayarlar uyarı verecek. Sertifikanın parmak izi: { $fp }
web-not-running = Web arayüzü etkin ama başlatılamadı: { $detail }
web-password-prompt = Yeni web arayüzü parolası:
web-password-repeat = Parolayı tekrar girin:
web-password-mismatch = Parolalar eşleşmiyor.
web-password-set = Web arayüzü parolası değiştirildi.
err-weak-password = Parola en az 8 karakter olmalıdır.
err-port-in-use = Bu port başka bir program tarafından kullanılıyor. Başka bir port seçin.
err-password-required = Önce bir web arayüzü parolası belirleyin: usbnexus web password
err-forbidden = Bu yalnızca bilgisayarın kendisinden değiştirilebilir.
err-not-logged-in = Lütfen yeniden giriş yapın.

## Hotplug, access control and usage log

arg-device = Cihaz: kimlik veya veri yolu kimliği (bkz. usbnexus list SUNUCU).
cmd-access-about = Paylaşılan cihazları kimlerin kullanabileceğini göster veya değiştir.
arg-shared-device = Paylaşılan cihaz: kimlik veya veri yolu kimliği (bkz. usbnexus access).
arg-everyone = Eşleştirilmiş her bilgisayar cihazı kullanabilir.
arg-only = Cihazı yalnızca bu eşleştirilmiş bilgisayarlar (ad veya parmak izi) kullanabilir.
access-everyone = Eşleştirilmiş her bilgisayar
access-only = Yalnızca: { $computers }
access-none-shared = Paylaşılan cihaz yok.
col-access = KİMLER KULLANABİLİR
arg-no-server = Bu bilgisayarın USB cihazlarını paylaşmayı kurma.
arg-no-client = Diğer bilgisayarların USB cihazlarını kullanmayı kurma.
arg-web = Web arayüzü: off (kapalı), local (yalnızca bu bilgisayar) veya network (tüm ağ).
arg-web-port = Web arayüzünün portu (varsayılan 3242).
arg-web-password-file = Yeni web arayüzü parolasını içeren dosya.
cmd-history-about = Bu bilgisayarın paylaşılan cihazlarının kullanım kaydını göster.
arg-csv = Tüm kayıtları CSV olarak yazdır (ör. bir dosyaya kaydetmek için).
arg-limit = Gösterilecek kayıt sayısı.
cmd-log-about = Hizmetin ne kadar ayrıntılı günlük tutacağını göster ya da değiştir.
arg-level = info (varsayılan), debug ya da trace. Hemen geçerli olur; info üstü sorun ararken kullanılır.
cmd-update-about = USB Nexus'un yeni sürümünü ara ve kur.
arg-check = Yalnızca bak, kurma.
update-none = USB Nexus { $version } en yeni sürüm.
update-found = USB Nexus { $version } hazır: { $url }
update-manual = Bu kurulum kendini güncelleyemiyor; yeni sürümü yukarıdaki sayfadan indirin.
update-installing = İndiriliyor ve kuruluyor; hizmet kendiliğinden yeniden başlayacak…
update-failed = Güncelleme başarısız oldu: { $detail }
col-device-id = CİHAZ KİMLİĞİ
col-time = ZAMAN (UTC)
col-event = OLAY
col-computer = BİLGİSAYAR
col-duration = SÜRE
state-unplugged = takılı değil
state-no-permission = izin yok
serve-denied = “{ $client }” bilgisayarının { $busid } cihazını kullanma izni yok.
attach-waiting-device = Cihaz sunucuya takılı değil; takılması bekleniyor…
attach-queued = Cihazı başka bir bilgisayar kullanıyor; bu bilgisayar sırada { $position }.
log-level = Günlük düzeyi: { $level }
history-header = Kullanım kaydı (kayıtlar { $days } gün saklanır):
history-empty = Kullanım kaydı boş.
history-paired = eşleştirildi
history-pairing-failed = yanlış PIN
history-attached = kullanmaya başladı
history-detached = kullanmayı bıraktı
history-denied = reddedildi (izin yok)
err-access-denied = Bu bilgisayarın bu cihazı kullanma izni yok.

gui-nav-history = Geçmiş
gui-nav-settings = Ayarlar
gui-not-plugged-in = Takılı değil
gui-tracked-by-port = bağlantı noktasıyla izleniyor
gui-tracked-by-port-hint = Bu cihazın seri numarası yok; bu yüzden takılı olduğu USB bağlantı noktasından tanınır. Yeniden aynı bağlantı noktasına takın.
gui-no-permission = İzin yok
gui-connect-when-plugged-in = Cihaz takılır takılmaz kendiliğinden bağlanır.
gui-state-waiting-device = Cihaz bekleniyor
gui-state-queued = Başka bilgisayar kullanıyor; sırada { $position }.
gui-save = Kaydet
gui-saved = Kaydedildi.
gui-copy = Kopyala
gui-copied = Kopyalandı.
gui-access-title = Bu cihazı kimler kullanabilir
gui-access-everyone = Eşleştirilmiş tüm bilgisayarlar
gui-access-some = Seçili bilgisayarlar ({ $count })
gui-access-nobody = Henüz hiçbir bilgisayar
gui-access-mode-open = Eşleştirilmiş tüm bilgisayarlar
gui-access-mode-open-body = Bu bilgisayarla eşleştirilmiş her bilgisayar kullanabilir.
gui-access-mode-selected = Yalnızca seçili bilgisayarlar
gui-access-mode-selected-body = Yalnızca aşağıda işaretlenen bilgisayarlar kullanabilir.
gui-access-computers = Kullanmasına izin verilen bilgisayarlar
gui-access-revoke-note = İzni kaldırılan bilgisayarın cihazla bağlantısı hemen kesilir.
gui-roles-title = Kullanım şekli
gui-roles-body = Seçilmeyen kullanımın ekranları gizlenir. Eklenen kullanım için gerekenler kurulur.
gui-role-server = Sunucu olarak kullan (bu bilgisayarın USB cihazlarını paylaş)
gui-role-client = İstemci olarak kullan (diğer bilgisayarların USB cihazlarını kullan)
gui-roles-client-note = Gerekirse usbip-win2 sürücüsü kurulur; USB cihazları birkaç saniye kesilir ve Windows'un yeniden başlatılması gerekebilir.
gui-roles-applying = Uygulanıyor…
gui-reboot-required = Kurulumun tamamlanması için bilgisayarı yeniden başlatın.
gui-used-by-waiting = { $name } kullanıyor · { $count } bilgisayar bekliyor
gui-col-permissions = İzinler
gui-col-status = Durum
gui-in-use-title = Şu an kullanan
gui-nobody-using = Şu an cihazı kimse kullanmıyor.
gui-since = { $time }'den beri
gui-disconnect-user = Bağlantıyı kes
gui-disconnected-note = { $name } bağlantısı kesildi. Cihazı istemeye devam ederse birkaç saniye içinde yeniden bağlanır; kalıcı olarak engellemek için soldaki listede işaretini kaldırıp kaydedin.
gui-queue-title = Sırada bekleyenler ({ $count })
gui-queue-empty = Bekleyen yok.
gui-badge-using = kullanıyor
gui-badge-queued = sırada ({ $position }.)
gui-handover-title = Otomatik devir
gui-handover-default-on = Varsayılan (açık, { $seconds } sn)
gui-handover-default-off = Varsayılan (kapalı)
gui-handover-on = Açık
gui-handover-off = Kapalı
gui-handover-before = Başka bir bilgisayar beklerken
gui-handover-after = saniye kullanılmazsa sıradakine geçer.
gui-kind-storage = Depolama
gui-kind-input = Klavye / fare
gui-kind-printer = Yazıcı
gui-kind-dongle = Lisans dongle'ı
gui-kind-other = Diğer cihaz
gui-web-title = Web arayüzü
gui-web-body = Bu bilgisayarı tarayıcıdan, parolayla yönetin.
gui-web-confirm-off = Web arayüzü kapatılsın mı? Bu sayfa çalışmayı durduracak. Masaüstü uygulamasından ya da bilgisayarın kendisinde “usbnexus web enable” komutuyla yeniden açılabilir.
gui-web-confirm-local = Erişim yalnızca bu bilgisayardan olsun mu? Bu sayfa ağdan açıldı ve çalışmayı durduracak.
gui-web-turned-off = Web arayüzü kapalı. Masaüstü uygulamasından ya da bilgisayarın kendisinde “usbnexus web enable” komutuyla yeniden açılabilir.
gui-web-enabled = Web arayüzü açık
gui-web-access-local = Yalnızca bu bilgisayar
gui-web-access-network = Tüm ağ
gui-web-port = Port
gui-web-new-password = Yeni parola
gui-web-repeat-password = Yeni parola (tekrar)
gui-web-password-keep = En az 8 karakter. Boş bırakırsanız mevcut parola korunur.
gui-web-password-required = En az 8 karakter.
gui-web-mismatch = Parolalar uyuşmuyor.
gui-web-open-at = Adres:
gui-web-fingerprint = Tarayıcı sertifika uyarısı verir; sertifikanın parmak izi { $fp }.
gui-web-trusted = Bu bilgisayardaki tarayıcılar sertifikaya güvenir; başka bilgisayarlar uyarı verir. Sertifikanın parmak izi { $fp }.
gui-retention-title = Kullanım kaydı
gui-retention-body = Eşleştirmeler, yanlış PIN girişleri, cihaz kullanımı ve reddedilen istekler kaydedilir. Eski kayıtlar kendiliğinden silinir.
gui-retention-days = Kayıtların saklanacağı süre (gün)
gui-settings-title = Ayarlar
gui-startup-title = Başlangıç
gui-startup-body = Pencere kapatılınca USB Nexus bildirim alanında kalır; paylaşımlar ve bağlantılar zaten hizmet tarafından yürütülür.
gui-startup-enabled = Oturum açtığımda otomatik başlat
gui-tray-open = USB Nexus'u aç
gui-tray-quit = Çıkış
gui-history-title = Geçmiş
gui-history-subtitle = Bu bilgisayarın cihazlarını kimin, ne zaman kullandığı. Kayıtlar { $days } gün saklanır.
gui-history-empty = Henüz hiçbir şey kaydedilmedi.
gui-history-export = CSV olarak dışa aktar
gui-history-time = Zaman
gui-history-event = Olay
gui-history-computer = Bilgisayar
gui-history-device = Cihaz
gui-history-device-id = Cihaz kimliği
gui-history-duration = Süre
gui-history-paired = Eşleştirildi
gui-history-pairing-failed = Yanlış PIN
gui-history-attached = Kullanmaya başladı
gui-history-detached = Kullanmayı bıraktı
gui-history-denied = Reddedildi: izin yok

## Windows installer (setup-*): generated into packaging/windows/strings.nsh;
## plain text only (no { $variables }).
setup-roles-title = Kullanım şekli
setup-roles-subtitle = USB Nexus'u bu bilgisayarda nasıl kullanacağınızı seçin.
setup-role-server = Sunucu olarak kullanacağım
setup-role-client = İstemci olarak kullanacağım
setup-role-web = Web'den erişim olacak
setup-usbip-install-note = usbip-win2 sürücüsü de kurulacak. Kurulum sırasında USB cihazları birkaç saniye kesilir; ardından Windows'un yeniden başlatılması gerekir.
setup-usbip-update-note = Kurulu usbip-win2 sürücüsü çok eski, güncellenecek. Kurulum sırasında USB cihazları birkaç saniye kesilir; ardından Windows'un yeniden başlatılması gerekir.
setup-usbip-present-note = usbip-win2 sürücüsü bu bilgisayarda zaten kurulu.
setup-usbip-failed = usbip-win2 sürücüsü kurulamadı. Daha sonra USB Nexus kurulumunu yeniden çalıştırarak tekrar deneyebilirsiniz.
setup-service-failed = USB Nexus hizmeti kurulamadı. Ayrıntılar kurulum günlüğünde.
setup-web-title = Web arayüzü
setup-web-subtitle = Bu bilgisayarı tarayıcıdan yönetmek için ayarlar.
setup-web-access = Erişim:
setup-web-local = Yalnızca bu bilgisayar
setup-web-network = Tüm ağ
setup-web-port = Port:
setup-web-port-free = ✓ Port kullanılabilir
setup-web-port-busy = ✗ Bu port başka bir program tarafından kullanılıyor
setup-web-port-invalid = ✗ 1 ile 65535 arasında bir sayı girin
setup-web-password = Parola:
setup-web-password-repeat = Parola (tekrar):
setup-web-password-hint = En az 8 karakter.
setup-web-password-keep = En az 8 karakter. Boş bırakırsanız mevcut parola korunur.

## 1.0 interface

gui-service-running = Hizmet çalışıyor
gui-my-devices = USB aygıtlarım
gui-my-devices-hint = Paylaşmak için anahtarı açın
gui-share-title = { $name } paylaşılsın
gui-share-body = Bu cihazı kimler kullanabilsin? Yalnızca eşleştirilmiş bilgisayarlar bağlanabilir.
gui-no-paired-yet = Henüz eşleştirilmiş bilgisayar yok.
gui-share-later = Bu seçimi daha sonra cihaza tıklayarak değiştirebilirsiniz.
gui-state-paused = Durduruldu
gui-from-computer = { $name } bilgisayarından
gui-resume = Başlat
gui-pause = Durdur
gui-delete = Sil
gui-attached-title = Bağlandığım cihazlar
gui-attached-hint = Başka bilgisayarlardan bu bilgisayara eklenenler
gui-attached-empty = Henüz başka bir bilgisayarın cihazını eklemediniz. “Ağdaki bilgisayarlar” sayfasından ekleyebilirsiniz.
gui-offline = Çevrimdışı
gui-online = Çevrimiçi
gui-paired-section = Eşleştirilmiş
gui-found-section = Ağda bulunan
gui-blocked-section = Engellenen bilgisayarlar
gui-unblock = Engeli kaldır
gui-pick-computer = Paylaştığı cihazları görmek için eşleştirilmiş bir bilgisayar seçin.
gui-pin-of-this = Bu bilgisayarın PIN'i
gui-panel-no-client = Bu bilgisayarda istemci rolü kapalı.
gui-add = Ekle
gui-added-here = Bağlı
gui-only-allowed-note = Yalnızca kullanmanıza izin verilen cihazlar listelenir.
gui-loading = Yükleniyor…
gui-paired-on = Eşleştirildi: { $date }
gui-shared-devices = Paylaştığı cihazlar
gui-unpair = Eşleştirmeyi kaldır
gui-request-title = { $name } bilgisayarında onay bekleniyor
gui-request-body = { $name } ekranında bir eşleştirme isteği açıldı. Orada görünen kod bununla aynı olmalı.
gui-pair-with-pin = PIN ile eşleştir
gui-request-remaining = Yanıt bekleniyor · { $time } kaldı
gui-pair-failed-title = Eşleştirilemedi
gui-address-body = Karşı bilgisayardan onay istenir. Ağda bulunamıyorsa adresini girin.
gui-other-computer = karşı bilgisayar
gui-incoming-title = Eşleştirme isteği
gui-incoming-body = Bu bilgisayar eşleşmek istiyor. Kabul ederseniz iki bilgisayar da birbirinin paylaştığı cihazları, verilen izinlere göre kullanabilir.
gui-block = Kalıcı olarak engelle
gui-reject = Reddet
gui-accept = Kabul et
gui-incoming-check = { $name } ekranındaki kodla aynıysa kabul edin · { $time } kaldı
gui-update-title = Güncellemeler
gui-update-current = Kurulu sürüm: { $version }
gui-update-available = Yeni sürüm: { $version }
gui-update-latest-none = En yeni sürümü kullanıyorsunuz.
gui-update-install = Güncelle
gui-update-notes = Neler yeni?
gui-update-confirm = Güncelleme kurulurken kullanılan USB cihazların bağlantısı kısa süre kesilir. Devam edilsin mi?
gui-update-installing = Güncelleme indiriliyor ve kuruluyor; USB Nexus birazdan kendiliğinden yeniden başlayacak.
gui-update-manual = Bu kurulum kendini güncelleyemiyor; yeni sürümü sürüm sayfasından indirin.
gui-update-error = Son kontrol başarısız oldu.
gui-update-checked = Son kontrol: { $time }
gui-update-check = Şimdi kontrol et
gui-update-auto = Her gün kendiliğinden kontrol et
gui-update-prereleases = Deneme sürümlerini de göster
gui-update-banner = USB Nexus { $version } hazır.
gui-badge-everyone = Herkes
gui-badge-computers = { $count } bilgisayar

## Other networks

gui-networks-title = Diğer ağlar
gui-networks-body = Bu bilgisayarın kendi ağındaki bilgisayarlar kendiliğinden bulunur. Ulaşılabilen başka ağlardaki (örneğin bir yönlendirici ya da güvenlik duvarı arkasındaki) bilgisayarları da bulmak için o ağların IP bloklarını ekleyin.
gui-networks-block = IP bloğu
gui-networks-note = Örneğin 192.168.12.0/24 (en fazla 1024 adres) ya da tek bir adres. USB Nexus'a TCP 3241 portundan ulaşılabilmelidir.
gui-networks-scanned = Ayrıca taranıyor: { $networks }
gui-networks-hint = Başka ağlardaki (yönlendirici arkasındaki) bilgisayarları bulmak için IP bloklarını Ayarlar → Diğer ağlar bölümüne ekleyin.
err-invalid-network = 192.168.12.0/24 gibi bir IP bloğu (en fazla /22, 1024 adres) ya da tek bir IPv4 adresi girin.
cmd-networks-about = Yerel ağın dışında taranan IP bloklarını göster veya ayarla.
arg-blocks = Taranacak IP blokları, ör. 192.168.12.0/24 (listenin yerine geçer).
arg-clear = Yeniden yalnızca yerel ağı tara.
networks-none = Yalnızca yerel ağda aranıyor.
networks-header = Ayrıca aranan ağlar:

## Computer names

gui-rename = Adını değiştir
gui-rename-title = Bu bilgisayarın adı
gui-rename-body = Diğer bilgisayarlar bu bilgisayarı bu adla görür.
gui-computer-name = Ad
gui-name-taken = Ağda { $name } adlı başka bir bilgisayar var. Bu adı yine de kullanabilirsiniz, ancak iki bilgisayar karıştırılabilir.
gui-rename-hostname = Sistem adı: { $hostname }. Adresin yanında gösterilir.
gui-detach = Çıkar
err-invalid-name = 1 ile 40 karakter arasında bir ad girin.
cmd-name-about = Diğer bilgisayarların gördüğü adı gösterir veya değiştirir.
arg-new-name = Yeni ad (en fazla 40 karakter).
arg-name-file = Bu bilgisayarın adını içeren dosya.
name-current = Ad: { $name }
name-hostname = Sistem adı: { $hostname }
name-changed = Bu bilgisayarın adı artık { $name }.
col-hostname = SİSTEM ADI
setup-name = Bu bilgisayarın adı (diğer bilgisayarlar bu adı görür):
