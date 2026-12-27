# Security Manager

*(depo / program adı: `control-panel`)*

Rust ile yazılmış, hızlı ve yerel bir **güvenlik izleme ve sistem yönetimi** uygulaması.
*"Bu bilgisayarda kim ne yaptı?"* sorusunu yanıtlar, saldırıları tespit eder ve sistemi tek
pencereden **yönetmenizi** sağlar: servisler, başlangıç uygulamaları, zamanlanmış görevler ve Docker.

## Özellikler

| Bölüm | İçerik |
| --- | --- |
| **Genel bakış** | Güvenlik puanı, koruma katmanları (güvenlik duvarı, AppArmor/SELinux, audit, bütünlük, sudo, Secure Boot, disk şifreleme, SYN koruması, fail2ban), önem sırasına göre bulgular, etkinlik zaman çizelgesi |
| **Tehdit analizi** | Kaba kuvvet (brute-force) kaynakları, SYN flood / DDoS göstergeleri, port tarama ve RST sayaçları, şüpheli süreçler, çekirdek olayları, AppArmor engellemeleri, promiscuous ağ arayüzleri |
| **Canlı ağ** | 2 saniyede bir örnekleme: TCP durumları, trafik, işlemci/bellek, en çok bağlantı kuran uzak adresler, arayüz başına trafik — yetki gerekmez |
| **Kim ne yaptı** | `sudo` komutları sıradan terminal komutlarından **ayrı**, oturumlar ve girişler, başarısız kimlik doğrulama, izlenen dosya değişiklikleri, `/etc` geçmişi (etckeeper), AIDE bütünlük denetimi, paket geçmişi |
| **Servisler** | Tüm systemd birimleri (sistem ve kullanıcı): başlat, durdur, yeniden başlat, açılışta aç/kapat ("şimdi ve açılışta" dahil); soketle başlatılan birimler *soketle hazır* olarak gösterilir; her servis için ayrıntı penceresi (özellikler, unit dosyası, günlükler); yeni servis oluşturma, override düzenleme, özel birimi silme |
| **Başlangıç uygulamaları** | XDG autostart / Windows Run anahtarları ve Başlangıç klasörü / macOS LaunchAgents — ekle, düzenle, kaldır, aç/kapat |
| **Zamanlanmış görevler** | Sistem ve kullanıcı crontab'ları, cron.d ve periyodik klasörler, at işleri, systemd zamanlayıcıları — kendi crontab'ınızda ve `/etc/cron.d` içinde hazır seçeneklerle görev ekle / düzenle / sil |
| **Docker** | Konteynerler (başlat, durdur, yeniden başlat, duraklat, sürdür, sil, port/ortam/klasörle **yeni konteyner**), canlı CPU/bellek, günlükler, imajlar (**indir**, çalıştır, sil) |
| **Güvenlik ayarları** | sudo kuralları (canlı önizlemeli **ekle / düzenle / sil**, ham düzenleyici, `visudo` doğrulaması ve otomatik geri alma), hesaplar (oluştur, kilitle, aç, yönetici yap/al, şifre, sil), AppArmor profilleri (zorunlu ↔ şikâyet), güvenlik duvarı aç/kapat ve engellenen bağlantı kaydı, **açık portu kapat / aç** ya da arkasındaki servisi durdur, SSH sunucu ayarları ve yetkili anahtarlar (ekle / kaldır), çekirdek sysctl değerleri, çekirdek kilidi — her ayar türüne uygun kontrolle (anahtar, seçim) |
| **Tek tıkla kurulum** | Eksik araçlar (fail2ban, auditd, firewalld/ufw, AppArmor, AIDE, ClamAV, USBGuard, rkhunter, Docker…) sistemin kendi paket yöneticisiyle kurulur — apt, dnf, yum, zypper, pacman, apk, Homebrew, winget, Chocolatey — soru sormadan (`-y` / `--noconfirm` / `--non-interactive`…) ve paket önbelleği tutulmadan |
| **Konum** | Uzak adreslerin (canlı bağlantılar, kaba kuvvet kaynakları, girişler, başarısız girişler) yanında ülke / şehir / ağ bilgisi; ücretsiz servislerden (ipwho.is → ipinfo.io → geojs.io, diskte önbellekli); tıklayınca iğneli mini harita (CARTO koyu / OpenStreetMap) |

Durdurma, devre dışı bırakma, yeniden başlatma ve silme gibi işlemler her zaman önce onay ister.

## Kurulum

Gerekenler: Rust araç zinciri (`rustup`, Rust ≥ 1.95). Linux'ta ayrıca `polkit` (`pkexec`).

```sh
make install        # derle (release) → kur → temizle
```

`make install` şunları yapar:

* arayüzü **`~/.local/bin/control-panel`** konumuna kopyalar,
* **Security Manager**'ı *Uygulamaları Göster* / dock'a ekler (`io.github.onurdrsn.SecurityManager` masaüstü girdisi ve her boyutta simge),
* gömülü yazı tiplerini kullanıcı yazı tipi klasörüne kurar,
* yetkili yardımcıyı root sahipliğinde `/usr/local/libexec/control-panel/` altına polkit politikasıyla kurar (bir kez `sudo` şifresi sorulur),
* `cargo clean` ile derleme çıktılarını temizler.

macOS'ta aynı komut `~/Applications/Security Manager.app` oluşturur.
Windows (PowerShell): `powershell -ExecutionPolicy Bypass -File scripts\install.ps1`.

Kaldırmak için: `make uninstall`.

## Kullanım

```sh
control-panel                                   # gece yarısından bu yana
control-panel --since "2026-12-27 08:00:00"     # belirli bir zamandan bu yana
```

Pencere hemen açılır. Tam rapor yönetici yetkisi gerektirdiği için işletim sisteminin kendi onay
penceresi (polkit / UAC / macOS yetkilendirme) bir kez görünür. *Canlı ağ*, *Servisler*,
*Başlangıç*, *Zamanlanmış görevler* ve *Docker* yetkisiz de çalışır. Yenilemek için **F5**.

## Platform desteği

| Yetenek | Linux | macOS | Windows |
| --- | :---: | :---: | :---: |
| Canlı ağ, işlemci, bellek | ✓ | ✓ | ✓ |
| Servis yönetimi | systemd | launchd | Hizmet Denetimi |
| Başlangıç uygulamaları | XDG autostart | LaunchAgents | Run anahtarları, Başlangıç klasörü |
| Zamanlanmış görevler | cron, at, systemd timer | cron, periodic | Görev Zamanlayıcı |
| Docker | ✓ | ✓ (Docker Desktop) | ✓ (Docker Desktop) |
| Girişler ve başarısız girişler | `last`, journald | `last`, unified log | Güvenlik olay günlüğü |
| sudo geçmişi ve sudoers | ✓ | ✓ | — |
| Terminal komutları, dosya değişiklikleri | auditd | — | — |
| Zorunlu erişim denetimi | AppArmor / SELinux | SIP, Gatekeeper | Defender, UAC |
| Güvenlik duvarı | firewalld, ufw, nftables | Uygulama Güvenlik Duvarı, pf | Windows Güvenlik Duvarı |
| Disk şifreleme | LUKS | FileVault | BitLocker |

Bir işletim sisteminin sağlayamadığı bölümler hata vermek yerine *desteklenmiyor* olarak gösterilir.

## Geliştirme

```sh
make            # debug derleme
make run        # arayüzü başlat
make test       # birim testleri
make lint       # clippy (uyarılar hata sayılır)
make norm       # proje kuralları (NORM.md)
make check      # CI'nin çalıştırdığı her şey
make help       # tüm hedefler
```

CMake ile: `cmake -S . -B build && cmake --build build && ctest --test-dir build`.

Kod kuralları [NORM.md](../NORM.md), mimari [ARCHITECTURE.md](ARCHITECTURE.md) dosyasındadır.

## Yazar

onurdrsn — <https://github.com/onurdrsn>
