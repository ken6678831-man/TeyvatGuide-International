# TeyvatGuide-International

[English](README.en.md) · [下载 macOS 版](https://github.com/ken6678831-man/TeyvatGuide-International/releases/latest) · [功能对照](docs/asia.md) · [更新记录](CHANGELOG.md)

面向《原神》国际服 **亚洲服务器（Asia）** 的中文桌面工具。可在同一页查看树脂、委托和探索进度，也可以整理角色装备、统计祈愿、规划养成。

这是基于 [BTMuli 的 TeyvatGuide v0.14.1](https://github.com/BTMuli/TeyvatGuide/tree/v0.14.1) 的非官方 Fork，与原作者、米哈游和 HoYoverse 均无官方隶属关系。仅提供 **macOS Apple Silicon（arm64）** 版本。首发版在 macOS 27.3 测试，其他系统版本未验证，不提供 Intel、Windows 或 Linux 安装包。

![亚服概览，使用模拟角色与便笺数据](docs/images/overview.png)

*首发版亚服页面独立渲染截图，使用虚构数据，字体和窗口布局可能与应用略有差异。*

## 安装

1. 从[同一个 Release](https://github.com/ken6678831-man/TeyvatGuide-International/releases/latest) 下载 arm64 DMG 和 `SHA256SUMS`。在两份文件所在目录运行下方命令，确认对应 DMG 显示 `OK`。校验失败时停止安装。
2. 打开 DMG，把 **TG International** 拖入「应用程序」。它与原版使用不同的应用标识和数据目录，可并存。
3. 首发版采用 ad-hoc 临时签名，未经 Apple Developer ID 签名或公证。首次尝试打开后，若仅提示无法验证开发者，确认来源可信且校验通过后，可按 [Apple 指引](https://support.apple.com/zh-cn/102445) 在「系统设置 → 隐私与安全性」中为此应用选择「仍要打开」。如提示恶意软件、损坏或篡改，请停止。无需关闭 Gatekeeper。

```sh
shasum -a 256 -c SHA256SUMS
```

## 第一次使用

1. 打开「国际服 · Asia」，选择「HoYoLAB 网页登录」。在新窗口完成登录，保持窗口打开，返回主窗口点「已登录，读取亚服角色」。如有多个亚服角色，先选对角色。备用入口只接受本人的 HoYoLAB Cookie，无需国服 SToken。
2. 点击「同步亚服数据」获取便笺、战绩、角色装备和高难战绩。便笺需在 HoYoLAB 开启。单项失败时可单独刷新，无需重新同步全部数据。
3. **祈愿需单独同步**。点击祈愿记录卡片的「同步」。自动授权失败时，使用游戏内官方祈愿记录链接，或进入「祈愿统计与导入」导入 UIGF。
4. 在「角色与装备」进入「养成计划」。只同步已装备物品，缺少库存时按零计算。退出登录后仍可查看已存的本地记录。

<details>
<summary>查看登录页面（无账号数据）</summary>

![亚服登录入口和钥匙串选项](docs/images/login.png)

</details>

## 使用前须知

- 默认勾选「保持登录」，使用 macOS 钥匙串。取消勾选可仅在本次运行中使用凭据。退出登录会删除保存的亚服凭据，**本机统计仍会保留**。请勿在公开反馈中附上 Cookie、祈愿链接或个人数据。
- 高难战绩部分档期可能缺失，重启后可能需要重新登录，新角色与武器图标可能不全。首发版不含 HoYoLAB 签到。详见[功能差异与故障处理](docs/asia.md)。
- 请从本仓库 Releases 手动更新。查看[源码构建与贡献指南](CONTRIBUTING.md)或[安全反馈方式](SECURITY.md)。

## 授权与致谢

代码沿用 [MIT 许可](LICENSE)，保留 BTMuli 版权声明。游戏素材、名称、商标、字体各自受权利人条款约束，代码许可不授予这些素材的再分发权。见[上游资源来源](docs/项目资源说明.md)和[第三方许可](notices/)。

感谢 BTMuli 和上游贡献者，以及 TGAssistant、UIGF、Tauri、Vue、Vuetify、Rust、SQLite、ECharts、JetBrains Mono、Material Design Icons 和 security-framework。国际服适配开发、测试及文档使用了 OpenAI Codex 辅助。
