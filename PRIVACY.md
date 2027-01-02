# Privacy Policy — Security Manager

**Effective date:** 1 January 2027 · [Türkçe](#gizlilik-politikası--security-manager)

Security Manager is an open-source desktop application developed by Onur Dursun
([onurdrsn](https://github.com/onurdrsn)). It shows security information about your own computer.

**In short:** there is no account, no advertising, no analytics and no telemetry. Your security report stays on
your computer. The developer operates no server and receives no data from the app.

## What the app reads on your computer

To build its report, the app reads information that can include personal information. Depending on the operating
system and edition, this includes:

- user account names, sign-in records and failed sign-in attempts
- IP addresses of network connections and sign-ins
- running programs, services, startup programs and scheduled jobs
- installed programs (name, version, publisher, installation date) and recent software changes
- command and administrator activity, where the operating system records it
- on Windows, the PowerShell command history of the current user only, never of another user. Values that may be
  passwords, tokens or keys are hidden before they are shown. The history is not copied to disk and not sent anywhere
- on Windows, a system snapshot: the hosts file, Startup folders, scheduled tasks, services and the registry entries
  that start or redirect programs. It is compared with the previous one to show what changed
- security settings such as firewall, disk encryption and SSH configuration

This information is processed on your computer. It is not sent to the developer.

## What is sent over the internet

- **Location of IP addresses.** To show where a connection comes from, the app sends the remote public IP address
  to one of these services, trying the next one only if the previous one fails:
  [ipwho.is](https://ipwho.is), [ipinfo.io](https://ipinfo.io), [geojs.io](https://www.geojs.io).
  Private and local network addresses are never sent.
- **Map images.** Map tiles are downloaded from [OpenStreetMap](https://www.openstreetmap.org). The request shows
  which area of the map is being displayed.

As with any internet request, these services also see your own public IP address. They process it under their own
privacy policies. All requests use HTTPS and a generic User-Agent that does not identify you.

- **Update checks (GitHub edition only).** The app asks `api.github.com` for the number of the latest version, at most
  once every 24 hours, and whenever you press **Check now**. Nothing about you or your computer is sent, apart from what
  every internet request contains, such as your IP address. If you choose **Update**, the package is downloaded from
  `github.com`. You can turn the automatic check off in **Settings › Updates › Automatically check for updates**.
  The Microsoft Store edition does not contain this function; the Microsoft Store updates it.
- **Actions you start yourself.** If you install a tool or download a container image from the app, your system's
  package manager or Docker contacts its own servers.

## What is stored

- IP location results and map tiles are cached on your computer, so the same request is not repeated.
  The cache is in `%LOCALAPPDATA%\control-panel` on Windows and `~/.cache/control-panel` on Linux and macOS.
- On Windows, the last system snapshot and the changes found (up to 1000) are kept in the same folder, in
  `system-snapshot.json`.
- The GitHub edition keeps the time and result of the last update check there, in `update-check.json`. A downloaded
  update is deleted after use.
- Your settings and your review notes on findings are kept in `settings.json` and `review.json`, in the
  `.config/control-panel` folder in your home folder.
- Temporary files used to pass data between parts of the app are deleted after use.

The report itself is not uploaded anywhere. You can delete the folders above at any time. Some of these files may
remain after the app is uninstalled.

## Sharing and sale

The developer does not collect, sell or share your personal information. Apart from the requests described above,
the app sends nothing to third parties.

## Your choices

You control all of the data because it is on your computer: delete the folders listed above, or uninstall the app.
Blocking the app's internet access stops location lookups, map downloads and update checks.

## Changes and contact

Changes to this policy are published on this page, and the full history is visible in the repository.
For questions, open an issue: <https://github.com/onurdrsn/control-panel/issues>.
Issues are public, so please do not include personal information in them.

---

# Gizlilik Politikası — Security Manager

**Yürürlük tarihi:** 1 Ocak 2027 · [English](#privacy-policy--security-manager)

Security Manager, Onur Dursun ([onurdrsn](https://github.com/onurdrsn)) tarafından geliştirilen açık kaynaklı bir
masaüstü uygulamasıdır. Kendi bilgisayarınızın güvenlik bilgilerini gösterir.

**Kısaca:** hesap, reklam, analiz ve telemetri yoktur. Güvenlik raporunuz bilgisayarınızda kalır. Geliştirici
herhangi bir sunucu işletmez ve uygulamadan veri almaz.

## Uygulama bilgisayarınızda neleri okur?

Uygulama, raporunu hazırlamak için kişisel bilgi içerebilecek bilgileri okur. İşletim sistemine ve sürüme göre
bunlar şunlardır:

- kullanıcı hesabı adları, oturum açma kayıtları ve başarısız oturum açma denemeleri
- ağ bağlantılarının ve oturum açmaların IP adresleri
- çalışan programlar, servisler, başlangıç programları ve zamanlanmış görevler
- kurulu programlar (ad, sürüm, yayıncı, kurulum tarihi) ve son yazılım değişiklikleri
- işletim sistemi kaydediyorsa komut ve yönetici etkinliği
- Windows'ta yalnızca geçerli kullanıcının PowerShell komut geçmişi; başka bir kullanıcınınki asla okunmaz. Şifre,
  token veya anahtar olabilecek değerler gösterilmeden önce gizlenir. Geçmiş diske kopyalanmaz ve hiçbir yere
  gönderilmez
- Windows'ta bir sistem görüntüsü: hosts dosyası, Başlangıç klasörleri, zamanlanmış görevler, servisler ve program
  başlatan ya da yönlendiren kayıt defteri girdileri. Nelerin değiştiğini göstermek için öncekiyle karşılaştırılır
- güvenlik duvarı, disk şifreleme ve SSH yapılandırması gibi güvenlik ayarları

Bu bilgiler bilgisayarınızda işlenir. Geliştiriciye gönderilmez.

## İnternet üzerinden neler gönderilir?

- **IP adreslerinin konumu.** Bir bağlantının nereden geldiğini göstermek için uygulama, uzaktaki genel IP adresini şu
  servislerden birine gönderir; sıradakini yalnızca önceki başarısız olursa dener: [ipwho.is](https://ipwho.is),
  [ipinfo.io](https://ipinfo.io), [geojs.io](https://www.geojs.io). Özel ve yerel ağ adresleri asla gönderilmez.
- **Harita görselleri.** Harita parçaları [OpenStreetMap](https://www.openstreetmap.org)'ten indirilir. İstek, haritanın
  hangi bölgesinin görüntülendiğini gösterir.

Her internet isteğinde olduğu gibi bu servisler de sizin genel IP adresinizi görür ve onu kendi gizlilik politikalarına
göre işler. Bütün istekler HTTPS ve sizi tanımlamayan genel bir User-Agent kullanır.

- **Güncelleme denetimi (yalnızca GitHub sürümü).** Uygulama `api.github.com` adresine son sürümün numarasını en çok
  24 saatte bir ve **Şimdi denetle** düğmesine bastığınızda sorar. IP adresiniz gibi her internet isteğinde bulunan
  bilgiler dışında sizin veya bilgisayarınızın hakkında hiçbir şey gönderilmez. **Güncelle** derseniz paket
  `github.com` üzerinden indirilir. Otomatik denetimi **Ayarlar › Güncellemeler › Güncellemeleri otomatik denetle**
  seçeneğinden kapatabilirsiniz. Microsoft Store sürümünde bu işlev yoktur; onu Microsoft Store günceller.
- **Kendi başlattığınız işlemler.** Uygulamadan bir araç kurar veya konteyner imajı indirirseniz sisteminizin paket
  yöneticisi ya da Docker kendi sunucularına bağlanır.

## Neler saklanır?

- IP konum sonuçları ve harita parçaları, aynı istek yinelenmesin diye bilgisayarınızda önbelleğe alınır. Önbellek
  Windows'ta `%LOCALAPPDATA%\control-panel`, Linux ve macOS'ta `~/.cache/control-panel` klasöründedir.
- Windows'ta son sistem görüntüsü ve bulunan değişiklikler (en çok 1000) aynı klasördeki `system-snapshot.json`
  dosyasında tutulur.
- GitHub sürümü, son güncelleme denetiminin zamanını ve sonucunu aynı yerdeki `update-check.json` dosyasında tutar.
  İndirilen güncelleme kullanıldıktan sonra silinir.
- Ayarlarınız ve bulgularla ilgili inceleme notlarınız ev klasörünüzdeki `.config/control-panel` klasöründe,
  `settings.json` ve `review.json` dosyalarında tutulur.
- Uygulamanın parçaları arasında veri aktarmak için kullanılan geçici dosyalar kullanıldıktan sonra silinir.

Raporun kendisi hiçbir yere yüklenmez. Yukarıdaki klasörleri istediğiniz zaman silebilirsiniz. Bu dosyaların bir kısmı
uygulama kaldırıldıktan sonra da kalabilir.

## Paylaşım ve satış

Geliştirici kişisel bilgilerinizi toplamaz, satmaz veya paylaşmaz. Yukarıda anlatılan istekler dışında uygulama üçüncü
taraflara hiçbir şey göndermez.

## Seçenekleriniz

Bütün veriler bilgisayarınızda olduğu için denetim sizdedir: yukarıdaki klasörleri silin veya uygulamayı kaldırın.
Uygulamanın internet erişimini engellemek konum sorgularını, harita indirmelerini ve güncelleme denetimini durdurur.

## Değişiklikler ve iletişim

Bu politikadaki değişiklikler bu sayfada yayımlanır; tüm geçmiş depoda görülebilir.
Sorularınız için bir issue açın: <https://github.com/onurdrsn/control-panel/issues>.
Issue'lar herkese açıktır; lütfen kişisel bilgi yazmayın.
