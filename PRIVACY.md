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
- installed software and recent software changes
- command and administrator activity, where the operating system records it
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

- **Actions you start yourself.** If you install a tool or download a container image from the app, your system's
  package manager or Docker contacts its own servers.

## What is stored

- IP location results and map tiles are cached on your computer, so the same request is not repeated.
  The cache is in `%LOCALAPPDATA%\control-panel` on Windows and `~/.cache/control-panel` on Linux and macOS.
- Your review notes on findings are kept in `.config/control-panel/review.json` in your home folder.
- Temporary files used to pass data between parts of the app are deleted after use.

The report itself is not uploaded anywhere. You can delete the folders above at any time. Some of these files may
remain after the app is uninstalled.

## Sharing and sale

The developer does not collect, sell or share your personal information. Apart from the requests described above,
the app sends nothing to third parties.

## Your choices

You control all of the data because it is on your computer: delete the folders listed above, or uninstall the app.
Blocking the app's internet access stops location lookups and map downloads.

## Changes and contact

Changes to this policy are published on this page, and the full history is visible in the repository.
For questions, open an issue: <https://github.com/onurdrsn/control-panel/issues>.
Issues are public, so please do not include personal information in them.

---
