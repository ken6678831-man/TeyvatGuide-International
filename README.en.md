# TeyvatGuide-International

[中文](README.md) · [Download for macOS](https://github.com/ken6678831-man/TeyvatGuide-International/releases/latest) · [Change history](CHANGELOG.md)

An unofficial fork of TeyvatGuide for Genshin Impact players on the Asia server, currently available exclusively for macOS.

Based on [BTMuli’s TeyvatGuide v0.14.1](https://github.com/BTMuli/TeyvatGuide/tree/v0.14.1). This project is independent of the original author, miHoYo and HoYoverse. The interface is in Chinese. The first release was tested on **Apple Silicon (arm64) running macOS 27.3**. Other macOS versions are unverified. No Intel, Windows or Linux packages are provided.

![Asia dashboard rendered from the release component with fictional data](docs/images/overview.png)

*The dashboard and [login view](docs/images/login.png) were rendered in isolation with simulated data. Fonts and window layout may differ.*

## Install and update

1. Download the arm64 DMG and `SHA256SUMS` from the [same release](https://github.com/ken6678831-man/TeyvatGuide-International/releases/latest). Run the command below in their directory. Continue only if the DMG reports `OK`.
2. Open the DMG and drag **TG International** to Applications. It has its own bundle ID and data directory and can coexist with TeyvatGuide.
3. The first build is ad-hoc signed, without Developer ID signing or Apple notarization. If macOS cannot verify the developer after you try to open it, follow [Apple’s instructions](https://support.apple.com/en-us/102445) for **System Settings → Privacy & Security → Open Anyway** only if you trust the source and verified the file. Stop on malware, damage or tampering warnings. Keep Gatekeeper enabled. Use this fork’s Releases for manual updates.

```sh
shasum -a 256 -c SHA256SUMS
```

## Connect and sync

- On **国际服 · Asia**, choose **HoYoLAB 网页登录**. Sign in, leave the window open and return to **已登录，读取亚服角色**. Select your Asia profile. Your own HoYoLAB Cookie is a fallback. No mainland SToken is required.
- **保持登录** uses macOS Keychain by default. Uncheck it for a session-only login. Signing out removes the saved Asia credentials and keeps local records.
- **同步亚服数据** refreshes Daily Notes, Battle Chronicle, characters, equipped weapons and artifacts, and challenges. Enable Daily Notes in HoYoLAB. Retry individual cards or use **同步高难战绩** for challenge history.
- **祈愿记录 → 同步** fetches wishes separately. If authorization fails, use an official in-game wish history URL or import a UIGF file via **祈愿统计与导入**.
- **养成计划** uses local character snapshots and reference data. Missing inventory counts as zero. Full inventory, Traveler planning and mainland community features are outside Asia support.

Challenge seasons may be incomplete, new item icons may be missing and sessions may expire across restarts. Some third-party login pop-ups may fail. Version 0.1.0 does not include HoYoLAB check-in. See the [detailed comparison in Chinese](docs/asia.md), [build and contribution guide](CONTRIBUTING.md) and [security policy](SECURITY.md). Never post credentials, wish URLs or account data.

## Credits

The [MIT license](LICENSE) retains BTMuli’s copyright. Game assets, trademarks and fonts remain subject to their respective terms. The code license grants no redistribution rights to game artwork. See [upstream sources](docs/项目资源说明.md) and [third-party notices](notices/).

Thanks to BTMuli, upstream contributors, TGAssistant, UIGF, Tauri, Vue, Vuetify, Rust, SQLite, ECharts, JetBrains Mono, Material Design Icons and security-framework. OpenAI Codex assisted with development, testing and documentation.
