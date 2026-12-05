<div align="center">

<img src="docs/logo-256.png" alt="WacOS logo" width="112" height="112">

# WacOS

**An independent, macOS-inspired desktop shell for Windows 11** — menu bar, Dock, a Finder-style file manager,
a Spotlight-style launcher, Control Center and Liquid Glass, written from scratch in native Rust.

[![Latest release](https://img.shields.io/github/v/release/Eternity070628/WacOS?style=flat&label=Release)](https://github.com/Eternity070628/WacOS/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Eternity070628/WacOS/total?style=flat&label=Downloads&color=brightgreen)](https://github.com/Eternity070628/WacOS/releases)
[![Stars](https://img.shields.io/github/stars/Eternity070628/WacOS?style=flat&logo=github&label=Stars)](https://github.com/Eternity070628/WacOS/stargazers)
![Windows 11](https://img.shields.io/badge/Windows-11-0078D4?style=flat&logo=windows11&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-native-B7410E?style=flat&logo=rust&logoColor=white)

[![Download WacOS](https://img.shields.io/badge/DOWNLOAD-WacOS_for_Windows_11-0A84FF?style=for-the-badge&logo=windows11&logoColor=white)](https://github.com/Eternity070628/WacOS/releases/latest)
[![QQ group](https://img.shields.io/badge/QQ_GROUP-1126958153-12B7F5?style=for-the-badge&logo=tencentqq&logoColor=white)](#community)

</div>

WacOS runs on top of Windows — same kernel, drivers and programs — and replaces what you see and touch: the menu
bar, the Dock, a Finder-style file manager, Spotlight, Control Center, Notification Center, Mission Control,
Launchpad, window title bars and a set of built-in apps. It is an independent project, a desktop shell in the
spirit of macOS, written from scratch: pick the **Golden Gate**, **Tahoe-style Liquid Glass**, **Sequoia-style** or
**classic 2007 Aqua (Leopard-style)** look. Everything is native Rust (Win32, Direct2D, DirectComposition), with no
Electron and no web views.

## Highlights

- **Menu bar** with the front app's real menus, status icons, the system tray, and an option to put it at the
  bottom beside the Dock.
- **Dock** with magnification, running indicators, stacks, minimized windows and the Trash; bottom, left or right,
  smart hide, and its own spacing, rounding, glass color and opacity.
- **Finder**, **Spotlight** (apps, files, folders, the web, math, and about 200 Windows settings), **Control Center**,
  **Notification Center**, **Mission Control**, **Launchpad**, **Quick Look**, **Stage Manager** and **Hot Corners**.
- **Mac title bars** (traffic lights, rounded corners, shadows) on other apps' windows, including GTK apps; with
  the experimental option for apps that draw their own title bar (Chrome, Edge, Discord, Electron apps).
- **Mac-style alerts** in place of Windows message boxes, and the Mac-style Open/Save panel through Finder.
- **Built-in apps**: System Settings, Activity Monitor, Terminal, Calculator, Notes, Reminders, Calendar, TextEdit,
  Preview, Photos, Music, QuickTime Player, Clock, Weather, Contacts, Time Machine and more.
- **Siri with AI**: ask by typing or by voice, using the AI service you choose with your own key, a local model
  (Ollama, LM Studio) or an AI app you are already signed in to.
- **Dynamic Island** for music, timers, notifications and volume, with an optional encrypted clipboard history.
- **Game Mode**, memory pressure and App Nap, icon styles, accent colors, 13 languages.

## Screenshots

| Golden Gate | Tahoe-style Liquid Glass |
|---|---|
| ![Desktop, Golden Gate](docs/screenshots/golden-gate-desktop.png) | ![Desktop, Tahoe](docs/screenshots/desktop.png) |
| **Sequoia-style** | **Classic 2007 Aqua (Leopard-style)** |
| ![Desktop, Sequoia](docs/screenshots/sequoia-desktop.png) | ![Dock, Leopard](docs/screenshots/leopard-dock.png) |

Themes are chosen in System Settings > Appearance > Theme. Switching a theme never changes your wallpaper.
More screenshots (Finder, Control Center, Quick Look, System Settings, and each theme) are in
[`docs/screenshots`](docs/screenshots).

## Install

1. Download `WacOS-<date>.zip` from the [latest release](https://github.com/Eternity070628/WacOS/releases/latest).
2. Extract it anywhere and open **`WacOSSetup.exe`**: it installs, updates, changes and uninstalls WacOS.

WacOS installs for your user only, without administrator rights, in `%LOCALAPPDATA%\Programs\WacOS`, and logs
everything it changes in `instalacao.log` there. Uninstall from **Settings > Apps > Installed apps > WacOS**.
Quit the shell with `Ctrl+Alt+Shift+F12`; emergency exit (brings Explorer back) is `Ctrl+Alt+Shift+F11`.

The setup also lets you install only the built-in apps, only the Mac title bars on your other apps, or both, and
keep the Windows taskbar and Explorer as they are. The release zip may include fonts, sounds, cursors and
wallpapers that were not written for WacOS: they are not part of the repository, they belong to their owners,
they are not covered by the WacOS license, and they are included for personal, non-commercial use on your own
machine only. If you are a rights holder and want an asset removed, open an issue and it will be left out of the
next package.

## Updates

New versions are published as numbered releases (`build-N`). **System Settings > General > Software Update** checks
GitHub on its own, shows the installed and the latest version with the commits you do not have yet, and **Update
Now** opens `WacOSSetup.exe`, which downloads the package, verifies its SHA-256 against the published one and
installs it. Only programs, icons and sounds are replaced; your settings stay.

## Privacy and safety

No telemetry, no accounts, no server of ours. WacOS contacts a small, documented set of hosts: `api.open-meteo.com`
and `geocoding-api.open-meteo.com` (weather and city search), `date.nager.at` (public holidays),
`suggestqueries.google.com` (Spotlight suggestions, on by default) and `api.github.com` with `github.com` (update
check and package download). Run it behind a firewall and watch for yourself: the update check shows up as
`powershell.exe`. It installs one scheduled task with normal user rights — no services, no drivers, no
administrator rights — and uninstalling removes everything.

The title bar DLL never loads into games, launchers or anything with anti-cheat, and refuses to start inside a
game even if it did. Add exceptions in `%APPDATA%\Shell\janelas-excluidas.txt`. All the source is in this
repository: read it and build it yourself.

## Community

Questions, bug reports and feature requests are welcome.

- **QQ group: `1126958153`** — search that number in QQ and join. It is the quickest way to reach me, and the best
  place to report a problem or ask for help in Chinese.
- **[Issues](https://github.com/Eternity070628/WacOS/issues)** — the place for a reproducible bug or a concrete
  request. Screenshots and short videos help a lot.
- **Pull requests are welcome.** See [CONTRIBUTING.md](CONTRIBUTING.md).

## Build

WacOS is written in **Rust** since build-63 (the old C++ edition in `src/` is frozen, tag `cpp-final`). Requirements:
[Rust](https://rustup.rs) (stable, plus the `i686-pc-windows-msvc` target for the 32-bit title bar DLL), Visual
Studio 2022 Build Tools (MSVC linker) and the Windows 10/11 SDK (`rc.exe` for icons and version information).

```
rustup target add i686-pc-windows-msvc
powershell -File rust-teste\build-rust.ps1 -Unica     everything, output in rust-teste\dist\WacOS-Unica\bin
cd rust-teste && cargo build -p wacos-shell            quick check of one crate
tools\empacotar.ps1 -Bin rust-teste\dist\WacOS-Unica\bin   the installer package (dist\WacOS-<date>.zip)
```

## Layout

All the code lives in `rust-teste/`, a Cargo workspace:

- `shell`: the shell (menu bar, Dock, Spotlight, Control Center, Mission Control, Dynamic Island, Liquid Glass).
- `apps/*`: Finder, System Settings (`ajustes`), Activity Monitor (`monitor`) and the other built-in apps.
- `janelas`: the Mac title bars injected into other apps; `dialogo`: the Mac-style panels and alerts.
- `comum`: shared code (names, language files in `comum/idioma`, glass, shadows, settings).
- `instalador`: install, update and uninstall scripts. `tools`: build and packaging tools.
- `src/`: the old C++ edition, kept for reference only; pull requests there are not accepted anymore.

## License

**WacOS is source-available, not open source.** Copyright (c) 2026, all rights reserved. See [LICENSE](LICENSE) for
the full terms. You can read the code, build it and run WacOS on your own PCs for personal use, and send pull
requests; you cannot copy the code into another project, redistribute WacOS (re-uploads, mirrors, repacks, modded
builds) or use it commercially without written permission. Want to use or port something from WacOS? Open an issue
and ask first.

The icons, fonts, sounds, cursors and wallpapers bundled in a release package, and every other third-party asset,
are not covered by that license: they belong to their owners, are included for personal, non-commercial use only,
and any rights holder can ask for one to be removed. One Windhawk mod in `docs/windhawk/bloqueio-sequoia/` is
derived from GPL-3.0 code and keeps that license.

## Note

WacOS is not an Apple product and has no affiliation with, endorsement from or sponsorship by Apple Inc. It is not
a port, a copy or a modified version of macOS: it is an independent, personal, non-commercial shell for Windows
that takes visual inspiration from the macOS look. Apple, macOS, Mac OS X, Finder, Spotlight, Siri, Liquid Glass
and Apple Intelligence are trademarks of Apple Inc., used here only to describe which look each theme was inspired
by. All of them belong to Apple. Third-party icons, fonts, sounds, cursors and wallpapers included in a release
package remain the property of their owners and are meant for personal use only.
