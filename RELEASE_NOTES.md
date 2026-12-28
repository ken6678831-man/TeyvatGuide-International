# TG International 0.5.0 · macOS Apple Silicon

从 0.2.0 可直接升级。此版本汇总 0.3.x 至 0.5.0 的本地开发成果，基于 BTMuli/TeyvatGuide v0.14.1。

## 新功能

- **亚服兑换码**。在「国际服 · Asia」输入单个兑换码，核对角色后确认。成功后到游戏邮件领取奖励。本机按角色记录兑换码、时间和结果，区分本次成功与已使用或同类奖励已领。已知成功的码会阻止重复提交。网络异常时请先检查邮件，应用不会自动重试。
- **统一账号管理**。在侧栏添加和切换多个 HoYoLAB 亚服账号与米游社国服账号。支持记住上次选择、按角色设置启动签到、单独移除账号并保留本机游戏记录。自动签到默认关闭，只针对启动时选中的角色。
- **复制祈愿链接**。亚服首页和祈愿统计页均可复制临时查询链接。角色登录与祈愿授权分开处理，缺少授权时可在官方账号页补充验证。请仅粘贴到可信工具，勿公开分享。

## 安装与升级

1. 下载本页的 DMG 与 `SHA256SUMS`，在下载目录运行 `shasum -a 256 -c SHA256SUMS`，确认结果为 `OK`。
2. 建议先备份本地记录。退出旧版，将 TG International 拖入「应用程序」并替换同名应用。沿用原应用标识和数据目录，原亚服钥匙串条目保留。无需卸载旧版。
3. 仅提供 macOS arm64 版，使用 ad-hoc 签名，未经 Apple 公证。首次启动见[安装说明](README.md)。应用内可能显示构建标识 `0.5.0-local`，正式发布使用同一份已验证的 0.5.0 安装包。

## 验证与限制

64 项 Rust 测试通过，前端类型检查和模拟兑换流程通过。已核验 DMG、签名和架构。真实兑换、不同账号的登录恢复与自动签到、第三方工具兼容性未全面验证。兑换记录仅覆盖本机应用内确认的结果，无法回溯官网或游戏内历史。验证受限时请使用[官方兑换页](https://genshin.hoyoverse.com/en/gift)。

## English

Upgrade directly from 0.2.0. Redeem Asia gift codes with per-character local history, switch between saved HoYoLAB Asia and mainland accounts, and copy temporary wish links for trusted tools. Optional startup check-in applies only to the selected role. Never share wish links publicly.

Back up local records, verify the DMG with `shasum -a 256 -c SHA256SUMS`, quit the old app and replace it in Applications. This Apple Silicon build is ad-hoc signed and unnotarized. The internal build label may read `0.5.0-local`. Live redemption, session restoration, check-in and third-party compatibility have limited verification. See the [English guide](README.en.md).
