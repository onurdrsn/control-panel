# Changelog

All notable changes to Security Manager. Dates are UTC.

## [1.0.3] - 2027-01-02

### Changed
- **One `.msix`**: the GitHub Release now contains the Microsoft Store package itself. The separate unsigned
  package for Windows 11 is gone; use the setup program or the portable zip outside the Store.
- Windows programs (setup and portable too), `.deb`, `.rpm` and `.dmg` name their publisher, taken from the
  repository variables.

## [1.0.2] - 2027-01-02

### Added
- **Settings page** (sidebar › App › Settings): language, theme, interface size, about.
- **18 languages**: English, Türkçe, Deutsch, Français, Español, Italiano, Português, Nederlands,
  Svenska, Dansk, Norsk bokmål, Suomi, Polski, Русский, Українська, 中文, 日本語, 한국어.
  Every screen, table, dialog, toast and helper message is translated. On the first start the system
  language is used automatically.
  Chinese, Japanese and Korean use a CJK font installed on the system.
- **8 themes**: Midnight blue (default), Graphite, Nord, Night purple, Forest, High contrast,
  Light and Sand. Switching repaints at once.
- Interface size presets (85 %–150 %), also via Ctrl + / Ctrl −.
- Settings are saved to `<config dir>/control-panel/settings.json`.
- `make i18n-sync`; `make norm` now fails when a string is missing in any language.
- `CP_LANG` / `CP_THEME` environment overrides (used by the screenshot tour).
- **Windows: terminal commands** from your own PowerShell history. Values that may be secrets are hidden;
  entries without a recorded time say so.
- **Windows: System Changes** page: hosts, Startup folders, scheduled tasks, services and critical registry
  entries are compared with the previous scan, with old and new values.
- **Windows: Programs** page: installed programs with version, publisher and installation date.
- **Updates** (GitHub edition): a daily check that can be turned off, a banner for new versions, and an
  installer that only accepts packages listed in a signed manifest. See `docs/RELEASING.md`.
- **Account lockout** switch on Windows, and one-click installs through winget.
- Windows and macOS system accounts are explained next to their names.
- License: **Apache License 2.0 with the Commons Clause**. You may use, change and share the project;
  selling it is not allowed.

### Changed
- Pages, tabs and cards that the operating system cannot have are no longer shown.
- The Microsoft Store edition no longer shows buttons that need administrator rights or install software.
- The privacy policy covers the new features and is now also in Turkish.

### Fixed
- **AIDE "cannot get lock for aide.db.new"**: rebuilding the baseline now waits (up to 10 minutes)
  for a running AIDE scan, such as the nightly check, instead of failing. A lock error is explained
  in plain words, and the `'S' attribute is DEPRECATED` warning lines are no longer shown as the
  error.
- **File changes showed too little**: an entry like "permissions changed" now shows the full path
  of each changed file (relative names are joined to their folder), whether each file was created
  or deleted, the command line, the working folder, the system call by name with its meaning
  (`fchmodat`, `renameat2`, …) and a note for package managers and systemd-tmpfiles.
  Empty `(null)` names and rpm's `;hash` suffixes are removed. This also applies to scheduled-task
  (cron) changes.

### Türkçe özet
- Yeni **Ayarlar** sayfası: dil, tema, arayüz boyutu, hakkında.
- **18 dil**; ilk açılışta bilgisayarın dili otomatik seçilir. Arayüzün tamamı çevrildi.
- **8 tema** (koyu ve açık seçenekler).
- **Windows**: kendi PowerShell geçmişiniz, sistem değişiklikleri, kurulu programlar, hesap kilitleme ve
  winget ile kurulum.
- **Güncellemeler** (GitHub sürümü): günde bir denetim, imzalı ve doğrulanmış kurulum; ayarlardan kapatılabilir.
- Microsoft Store sürümünde yönetici yetkisi isteyen düğmeler gizlendi.
- AIDE "kilit alınamadı" hatası giderildi: çalışan gece taraması bitene kadar beklenir.
- Dosya değişikliklerinde değişen dosyaların tam yolu, komut, klasör ve sistem çağrısının anlamı
  gösterilir; cron değişiklikleri de buna dahil.
- Lisans: Apache 2.0 + Commons Clause. Kullanabilir, geliştirebilir ve paylaşabilirsiniz; satamazsınız.

## [1.0.1] - 2027-01-01

### Added
- **Microsoft Store edition** (`store` feature): reads what the current user may see and never asks for
  administrator rights. Packages: `.msix` for the Store, and an unsigned `.msix` for Windows 11.
- Privacy policy (`PRIVACY.md`), `scripts/release.sh` and a workflow that takes the store screenshots.

### Türkçe özet
- **Microsoft Store sürümü**: yalnızca geçerli kullanıcının görebildiğini okur, yönetici izni istemez.
- Gizlilik politikası, yayın betiği ve mağaza ekran görüntüleri için iş akışı.

## [1.0.0] - 2026-12-27

First public release: security overview and score, live network, sudo/terminal/session history,
file-change tracking, packages, services, startup apps, scheduled tasks, Docker, firewall, SSH,
kernel and account management through a validated privileged helper; packages for Windows,
Debian/Ubuntu, Fedora/openSUSE, AppImage and macOS.
