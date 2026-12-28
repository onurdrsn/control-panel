<div align="center">

<img src="assets/icons/png/128.png" width="96" alt="Security Manager simgesi">

# Security Manager

**Bu bilgisayarda kim ne yaptı? Saldıran var mı? Tek pencereden düzeltin.**

Rust ile yazılmış, hızlı ve yerel bir masaüstü uygulaması. Bilgisayarınızın güvenliğini izler ve yönetmenizi sağlar:
servisler, güvenlik duvarı, sudo kuralları, hesaplar, başlangıç uygulamaları, zamanlanmış görevler ve Docker.

[![ci](https://github.com/onurdrsn/control-panel/actions/workflows/ci.yml/badge.svg)](https://github.com/onurdrsn/control-panel/actions/workflows/ci.yml)
[![release](https://img.shields.io/github/v/release/onurdrsn/control-panel?label=indir)](https://github.com/onurdrsn/control-panel/releases/latest)
![platformlar](https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-blue)
![rust](https://img.shields.io/badge/rust-1.95%2B-orange)

[English](README.md) · **Türkçe**

<img src="docs/screenshots/overview.png" width="900" alt="Genel bakış: güvenlik puanı, acil bulgular ve koruma katmanları">

</div>

> Aşağıdaki ekran görüntüleri örnek veriyle alınmıştır.

---

## İçindekiler

* [Neden?](#neden)
* [Ekran görüntüleri](#ekran-görüntüleri)
* [Hazır paketler](#hazır-paketler)
* [Özellikler](#özellikler)
* [Güvenlik modeli](#güvenlik-modeli)
* [Platform desteği](#platform-desteği)
* [Kaynaktan kurulum](#kaynaktan-kurulum)
* [Kullanım](#kullanım)
* [Geliştirme](#geliştirme)
* [Proje yapısı](#proje-yapısı)

## Neden?

Linux neredeyse her şeyi zaten kaydeder: `journald`, `auditd`, `sudo` kayıtları, `last`, firewalld, AIDE, etckeeper…
Ama cevaplar onlarca araca ve kayıt biçimine dağılmıştır. Security Manager hepsini tek yerde toplar,
**sade bir dille açıklar**, önemli olanı öne çıkarır ve her bulguya onu düzelten bir düğme koyar.

* **Tek puan, sıralı bulgular.** Kritik olanlar en üstte. İncelediğiniz bir bulguyu *Gördüm* diye işaretlersiniz,
  artık puanı düşürmez.
* **Ham kayıt değil, açıklama.** Engellenen bir paket ham çekirdek satırı olarak değil,
  *"yerel ağdaki bir cihaz UDP 15600'e yayın yaptı; zararsız keşif, `public` bölgesi reddetti"* diye gösterilir.
* **Sadece izleme değil, yönetim.** Servisi başlat/durdur, portu kapat, sudo kuralı ekle, hesabı kilitle,
  fail2ban kur: hepsi onaylı, doğrulamalı ve hata olursa otomatik geri alınır.
* **Hızlı ve hafif.** Yerel Rust + egui. Pencere anında açılır, veriler arka planda toplanır.

## Ekran görüntüleri

<table>
<tr>
<td width="50%"><img src="docs/screenshots/threats.png" alt="Tehdit analizi ve açıklanan engellenmiş paket"><br>
<b>Tehdit analizi</b>: kaba kuvvet, SSH, SYN seli, port tarama, şüpheli süreçler. Her çekirdek olayı açıklanır:
nereden geldi, ne yapmaya çalıştı, neden engellendi.</td>
<td width="50%"><img src="docs/screenshots/map.png" alt="Uzak adresin haritası"><br>
<b>Konum</b>: her uzak adresin ülkesi, şehri ve ağı; tıklayınca harita.</td>
</tr>
<tr>
<td><img src="docs/screenshots/services.png" alt="Servis listesi"><br>
<b>Servisler</b>: tüm systemd birimleri (sistem ve kullanıcı); başlat / durdur / yeniden başlat ve açılışta aç/kapat.</td>
<td><img src="docs/screenshots/service-detail.png" alt="Servis ayrıntı penceresi"><br>
<b>Servis ayrıntısı</b>: özellikler, unit dosyası, günlükler; hata veren birimde hatanın sade açıklaması.</td>
</tr>
<tr>
<td><img src="docs/screenshots/startup.png" alt="Başlangıç uygulamaları"><br>
<b>Başlangıç uygulamaları</b>: XDG autostart, Windows Run anahtarları, macOS LaunchAgents; ekle, düzenle, kaldır, aç/kapat.</td>
<td><img src="docs/screenshots/schedule.png" alt="Yeni zamanlanmış görev"><br>
<b>Zamanlanmış görevler</b>: cron, at ve systemd zamanlayıcıları; hazır seçenekler ve okunur zamanlama.</td>
</tr>
</table>

## Hazır paketler

Her [sürümde](https://github.com/onurdrsn/control-panel/releases/latest) hazır paketler bulunur:

| Sistem | Dosya | Kurulum |
| --- | --- | --- |
| **Windows 10 / 11** | `SecurityManager-<v>-windows-x64-setup.exe` | kurulumu çalıştırın (ya da `-portable.zip`) |
| **Debian, Ubuntu, Mint, Pop!_OS** | `security-manager_<v>_amd64.deb` | `sudo apt install ./security-manager_<v>_amd64.deb` |
| **Fedora, RHEL, Alma, Rocky** | `security-manager-<v>-1.x86_64.rpm` | `sudo dnf install ./security-manager-<v>-1.x86_64.rpm` |
| **openSUSE** | `security-manager-<v>-1.x86_64.rpm` | `sudo zypper install ./security-manager-<v>-1.x86_64.rpm` |
| **Arch, Manjaro ve diğer dağıtımlar** | `SecurityManager-<v>-x86_64.AppImage` | `chmod +x` ile çalıştırılabilir yapıp açın (ya da `linux-x86_64.tar.gz`) |
| **macOS 11+** (Apple Silicon + Intel) | `SecurityManager-<v>-macos-universal.dmg` | *Uygulamalar*'a sürükleyin; ilk açılışta sağ tık → *Aç* |
| Kaynak kod | `control-panel-<v>-source.zip` / `.tar.gz` | bkz. [Kaynaktan kurulum](#kaynaktan-kurulum) |

`SHA256SUMS.txt` tüm dosyaların özetini içerir. AppImage yetkili yardımcıyı içinde taşır ve ilk açılışta kurmayı
önerir (şifre bir kez sorulur). macOS sürümü Apple onaylı (notarized) olmadığı için ilk açılışta sağ tık → *Aç* gerekir.

## Özellikler

### İzleme: *kim ne yaptı*

| Sayfa | Gösterdikleri |
| --- | --- |
| **Genel bakış** | Güvenlik puanı, acil bulgular (tek tıkla *Gördüm*), koruma katmanları (güvenlik duvarı, AppArmor/SELinux, audit, AIDE, sudo, Secure Boot, disk şifreleme, SYN koruması, fail2ban), etkinlik grafiği |
| **Tehdit analizi** | Kaba kuvvet kaynakları, SSH saldırıları, SYN seli / DDoS belirtileri, port taraması (bir kaynağın birçok portu denemesi) ile zararsız yerel yayınların ayrımı, şüpheli süreçler (silinmiş dosyadan / geçici klasörden çalışan), çekirdek olayları, AppArmor/SELinux engellemeleri, dinleme modundaki ağ kartları |
| **Canlı ağ** | Yetki gerektirmeden 2 saniyede bir: TCP durumları, trafik, işlemci/bellek, uzak bağlantılar ve **her bağlantının arkasındaki program** (PID, kullanıcı, dosya yolu, klasörü aç), arayüz başına trafik |
| **sudo komutları** | Yetkili çalıştırılan her komut, sıradan terminal komutlarından **ayrı**; reddedilen denemeler vurgulu |
| **Terminal komutları** | Terminalde yazılan komutlar (auditd); kullanıcıya, klasöre, yalnızca root'a, başarısızlara göre süzme |
| **Oturumlar ve girişler** | Açık oturumlar, giriş geçmişi, başarısız kimlik doğrulama ve kaynağın konumu |
| **Dosya değişiklikleri** | İzlenen dosyalar (sudoers, SSH, PAM, cron, systemd…), uygulamanın kendi yaptığı değişiklikler *SİZ* olarak işaretli, `/etc` geçmişi (etckeeper), ayrıntılı **AIDE bütünlük** denetimi; *bu yolu yok say* ve *yeni temel olarak kabul et* |
| **Paketler** | Kurulan / kaldırılan / güncellenen paketler ve bunu yapan paket yöneticisi komutları |

### Yönetim

| Sayfa | Yapabildikleriniz |
| --- | --- |
| **Servisler** | Başlat, durdur, yeniden başlat, açılışta aç/kapat (*şimdi ve açılışta* dahil), hata durumunu temizle, yeni servis oluştur, override düzenle, özel birimi sil; soketle başlayan birimler *soketle hazır* olarak gösterilir |
| **Başlangıç uygulamaları** | Ekle, düzenle, kaldır, aç/kapat |
| **Zamanlanmış görevler** | Kendi crontab'ınızda ve `/etc/cron.d` içinde görev ekle / düzenle / sil; at işleri ve systemd zamanlayıcıları |
| **Docker** | Konteynerler: başlat, durdur, yeniden başlat, duraklat, sürdür, sil, **yeni çalıştır** (port, ortam değişkeni, klasör, yeniden başlatma); canlı CPU/bellek; günlükler; imajlar: **indir**, çalıştır, sil |
| **Güvenlik ayarları** | sudo kuralları (canlı önizlemeli **ekle / düzenle / sil**, `visudo` doğrulaması, hata olursa geri alma); hesaplar (oluştur, kilitle, aç, yönetici yap/al, şifre, sil); AppArmor profilleri (zorunlu ↔ şikâyet); güvenlik duvarı aç/kapat ve engellenen bağlantı kaydı; **dinleyen portu kapat / aç**; SSH sunucu ayarları ve yetkili anahtarlar; çekirdek sysctl değerleri; çekirdek kilidi |
| **Tek tıkla kurulum** | Eksik araçlar (fail2ban, auditd, firewalld/ufw, AppArmor, AIDE, ClamAV, USBGuard, rkhunter, Docker…) dağıtımın kendi paket yöneticisiyle (apt, dnf, yum, **zypper**, pacman, apk, Homebrew, winget, Chocolatey) soru sormadan ve paket önbelleği tutmadan kurulur. Ekranda gösterilen komut, çalışan komutun ta kendisidir. |

## Güvenlik modeli

Sistem ayarlarını değiştiren bir araç kendisi bir açık olmamalı:

* **İki ayrı süreç.** Pencere sizin kullanıcınızla çalışır. Root gerektiren her iş, polkit / UAC / macOS yetkilendirmesiyle
  başlatılan küçük bir yardımcıya (`control-panel-helper`) gider; şifrenizi sistem sorar.
* **Sabit komut listesi.** Yardımcı yalnızca kısa bir istek listesini kabul eder (`unit restart sshd.service`,
  `port close 8080/tcp`, `install fail2ban zypper`, …). Her argüman yardımcının içinde yeniden doğrulanır; pencere ele
  geçirilse bile yardımcıya başka bir şey yaptıramaz.
* **Komut satırında gizli veri yok.** Dosya içerikleri ve şifreler yalnızca sahibinin okuyabildiği (0600) geçici bir dosyayla taşınır.
* **Önce doğrula, sonra uygula; olmazsa geri al.** sudoers değişiklikleri `visudo` ile, SSH değişiklikleri `sshd -t` ile,
  AIDE değişiklikleri `aide --config-check` ile denetlenir. Denetim başarısızsa önceki dosya geri yüklenir.
  Düzenlenen sistem dosyalarının yedeği `/var/lib/control-panel/backup` altında tutulur.
* **Önce onay.** Durdurma, devre dışı bırakma, kapatma, silme ve sonlandırma her zaman onay ister.
* **Sürüm denetimi.** Uygulama eski ya da eksik yardımcıyı fark eder ve güncellemeyi önerir.
* **Gizlilik.** Konum sorgusu ücretsiz servislere (ipwho.is → ipinfo.io → geojs.io) yalnızca uzak IP adresini,
  genel bir User-Agent ile gönderir; sonuçlar diskte önbelleklenir. Bunun dışında bilgisayardan hiçbir şey çıkmaz.

## Platform desteği

| Yetenek | Linux | macOS | Windows |
| --- | :---: | :---: | :---: |
| Canlı ağ, işlemci, bellek | ✓ | ✓ | ✓ |
| Bağlantının arkasındaki program | ✓ | — | ✓ |
| Servisler | systemd | launchd | Hizmet Denetimi |
| Başlangıç uygulamaları | XDG autostart | LaunchAgents | Run anahtarları, Başlangıç klasörü |
| Zamanlanmış görevler | cron, at, systemd timer | cron, periodic | Görev Zamanlayıcı |
| Docker | ✓ | ✓ (Docker Desktop) | ✓ (Docker Desktop) |
| Girişler ve başarısız girişler | `last`, journald | `last`, unified log | Güvenlik olay günlüğü |
| sudo geçmişi ve sudoers | ✓ | ✓ | — |
| Terminal komutları, dosya değişiklikleri | auditd | — | — |
| Dosya bütünlüğü | AIDE, etckeeper | — | — |
| Zorunlu erişim denetimi | AppArmor / SELinux | SIP, Gatekeeper | Defender, UAC |
| Güvenlik duvarı | firewalld, ufw, nftables | Uygulama Güvenlik Duvarı, pf | Windows Güvenlik Duvarı |
| Disk şifreleme | LUKS | FileVault | BitLocker |

Bir işletim sisteminin sağlayamadığı bölümler hata vermek yerine *desteklenmiyor* olarak gösterilir.

## Kaynaktan kurulum

Gerekenler: Rust ≥ 1.95 (`rustup`). Linux'ta ayrıca `polkit` (`pkexec`).

```sh
git clone https://github.com/onurdrsn/control-panel.git
cd control-panel
make install        # derle (release) → kur → temizle
```

`make install`:

* uygulamayı **`~/.local/bin/control-panel`** konumuna kopyalar,
* **Security Manager**'ı uygulama menüsüne ve dock'a ekler (`io.github.onurdrsn.SecurityManager` girdisi ve her boyutta simge),
* yazı tiplerini kurar,
* yardımcıyı root sahipliğinde `/usr/local/libexec/control-panel/` altına polkit politikasıyla kurar
  (bir kez `sudo` sorar; bu mümkün değilse uygulamada **Yardımcıyı kur / güncelle** düğmesi çıkar),
* `cargo clean` ile derleme çıktısını siler.

macOS'ta aynı komut `~/Applications/Security Manager.app` oluşturur.
Windows (PowerShell): `powershell -ExecutionPolicy Bypass -File scripts\install.ps1`.
Kaldırmak için: `make uninstall`.

## Kullanım

```sh
control-panel                                   # gece yarısından bu yana
control-panel --since "2026-12-27 08:00:00"     # belirli bir zamandan bu yana
```

Pencere hemen açılır. Tam rapor yönetici yetkisi gerektirdiği için sistemin onay penceresi bir kez görünür.
*Canlı ağ*, *Servisler*, *Başlangıç*, *Zamanlanmış görevler* ve *Docker* yetkisiz de çalışır. Yenilemek için **F5**.
*Gördüm* ile işaretlenen bulgular `~/.config/control-panel/review.json` dosyasında saklanır.

## Geliştirme

```sh
make            # debug derleme
make run        # uygulamayı başlat
make test       # tüm birim testleri
make lint       # clippy (uyarılar hata sayılır)
make norm       # proje kuralları (NORM.md)
make check      # CI'nin çalıştırdığı her şey
make shots      # her sayfanın ekran görüntüsü (REPORT=ornek.json)
make help       # tüm hedefler
```

CMake ile: `cmake -S . -B build && cmake --build build && ctest --test-dir build`.

CI her gönderimde Linux, macOS ve Windows üzerinde biçim, clippy, test ve norm denetimini çalıştırır.
`v*` biçiminde bir etiket gönderildiğinde tüm paketler derlenir ve sürüm yayınlanır.

## Proje yapısı

```
crates/core       model, ayrıştırıcılar, analiz, istek doğrulama: G/Ç yok, tamamen birim testli
crates/platform   işletim sistemi katmanı: toplayıcılar, yönetim, yetki yükseltme, canlı örnekleyici
crates/helper     yetkili yardımcı: veri toplama + doğrulanmış sabit işlem listesi
crates/gui        egui / eframe masaüstü uygulaması
tools/norm        kural denetleyici (başlık, ≤ 50 satır fonksiyon, ≤ 300 satır dosya, ≤ 120 sütun)
packaging         masaüstü girdisi, polkit politikası, macOS paketi, .deb/.rpm/AppImage/.dmg/kurulum betikleri
scripts           kurulum / kaldırma / yazı tipleri
```

Ayrıntılar: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) ve [NORM.md](NORM.md).

## Yazı tipleri

Arayüz [Inter](https://rsms.me/inter/) ve [JetBrains Mono](https://www.jetbrains.com/lp/mono/)
(SIL Open Font License, lisanslar `assets/fonts/` içinde) ile Phosphor simgelerini gömülü taşır.

## Yazar

**onurdrsn**: <https://github.com/onurdrsn>
