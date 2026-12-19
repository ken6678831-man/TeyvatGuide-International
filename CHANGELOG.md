# 更新记录 · Changelog

国际服单独编号。上游版本见 [TeyvatGuide v0.14.1 原始记录](docs/changelogs/upstream-0.14.1.md)。

## 0.2.0

- 亚服首页新增 HoYoLAB 一键签到与可选启动签到，默认关闭自动签到。
- 侧栏社区入口改为通过默认浏览器打开 HoYoLAB。国服账号入口独立保留。
- 移除胡桃云登录、云同步、云端统计和专用 JSON 导入。保留本地记录与 UIGF 导入。

Adds manual and opt-in startup check-in, links to HoYoLAB and removes HuTao Cloud integration.

## [intl-v0.1.0](https://github.com/ken6678831-man/TeyvatGuide-International/releases/tag/intl-v0.1.0) · 2026-12-17

基于 BTMuli/TeyvatGuide v0.14.1（`1b1da1d`）的首个国际服版本，发布提交 `8c699996`。

- 新增亚服首页、HoYoLAB 网页与 Cookie 登录、多角色切换及可选钥匙串存储。
- 接入实时便笺、战绩探索、角色装备和分项高难战绩同步。祈愿单独同步，保留 UIGF 导入与统计。
- 养成计划使用本地快照和图鉴。更新部分角色、武器、材料图标和卡池数据。
- 独立应用标识与数据目录，更新查询指向个人 Fork。关闭自定义日志输出并移除前端 Sentry 上报。
- 仅发布 macOS arm64 临时签名 DMG，未经公证。高难档期、跨重启登录和缺图问题见[已知限制](docs/asia.md)。

First Asia release for Apple Silicon Macs. Includes HoYoLAB login, optional Keychain storage, Daily Notes, battle and challenge records, equipped gear, separate wish sync and local planning. See [installation and limitations](README.en.md).
