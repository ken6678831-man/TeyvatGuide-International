# TeyvatGuide-International

An unofficial fork of TeyvatGuide for Genshin Impact players on the Asia server, currently available exclusively for macOS.

基于 [BTMuli/TeyvatGuide v0.14.1](https://github.com/BTMuli/TeyvatGuide/tree/v0.14.1) 的非官方分支，保留中文界面与本地统计。与原作者、米哈游及 HoYoverse 无官方隶属关系。开发和测试使用了 OpenAI Codex 辅助。

## 安装与使用 · Install

- **Apple Silicon · arm64**。在 macOS 27.3 上测试，未验证 Intel 或其他系统版本。Tested on macOS 27.3 only. The interface is in Chinese.
- 在[本仓库发布页](https://github.com/ken6678831-man/TeyvatGuide-International/releases)选择同一版本的 DMG 和校验文件。如尚无发布，请等待正式版本。下载后在文件所在目录运行下方命令，校验失败时停止安装。Download both files from the same release and verify the checksum before opening.
- 打开 DMG，将 **TG International** 拖入「应用程序」。可与原版并存。Drag the app to Applications. It has a separate bundle ID and data directory.
- 本版使用本地临时签名，未经 Apple Developer ID 签名或公证。仅在确认来源可信且校验通过后，如果首次打开提示开发者无法验证，可按 [Apple 指引](https://support.apple.com/en-us/102445) 在「系统设置 → 隐私与安全性」中为该应用选择「仍要打开」。如果系统提示恶意软件、应用损坏或文件被篡改，请停止。Do not disable Gatekeeper. For this ad-hoc signed, unnotarized build, use Apple's app-specific **Open Anyway** only if you trust the source and have verified the file.

```sh
shasum -a 256 -c SHA256SUMS
```

## 亚服功能 · Asia features

1. 从「国际服 · Asia」点击「HoYoLAB 网页登录」。完成登录后保持官网窗口开启，返回主窗口点「已登录，读取亚服角色」。支持本人 HoYoLAB Cookie 备用登录，无需国服 SToken。Use HoYoLAB web login, then confirm in the main window. Only Genshin Impact Asia accounts are supported.
2. 同步实时便笺、战绩、角色和已装备的武器与圣遗物。高难挑战可按档期独立刷新。Sync daily notes, battle records, characters and equipped gear. Abyss, Theater and Stygian Onslaught support separate refreshes.
3. 祈愿单独同步，支持官方记录链接和 UIGF 导入。养成计划按本地图鉴计算。Wish history and local build planning are available. Missing inventory is counted as zero.

完整背包、旅行者在线养成、米游社脚本与社区等未适配亚服。部分第三方登录弹窗受限。高难战绩各期与跨重启登录仍需实机复核。HoYoLAB permissions, retention windows and API changes can limit results. Full inventory and mainland-only services are outside the Asia integration. Live challenge data and session restoration still need verification.

## 隐私与版权 · Privacy and rights

保持登录默认使用 macOS 钥匙串，取消勾选可仅使用内存。退出登录会删除已保存的亚服凭据，本地统计保留。不要公开 Cookie、祈愿链接、数据库或截图中的个人信息。Remembered credentials use macOS Keychain. Signing out removes the saved login and keeps local records. Never submit credentials or private data in issues.

保留上游 [MIT 许可](LICENSE) 与 BTMuli 版权声明。游戏素材、商标和字体各自受权利人条款约束。参见[上游资源来源](docs/项目资源说明.md)和[第三方许可](notices/)。The MIT license covers the code. It does not grant rights to third-party game assets. This fork replaces the bundled Hanyi fonts with system fonts.

感谢 BTMuli、TGAssistant、UIGF、Tauri、Vue、Vuetify、Rust、SQLite、ECharts 和原项目贡献者。Thanks to the upstream contributors and the open-source projects that make this fork possible. See [release notes](RELEASE_NOTES.md).
