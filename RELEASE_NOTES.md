# TG International 0.2.0 · macOS arm64

基于 BTMuli/TeyvatGuide v0.14.1。面向原神国际服亚服玩家，保留中文界面。

- 登录后在亚服首页点击「一键签到」。如需启动时自动签到，请同时启用「保持登录」和「启动时自动签到」。自动签到默认关闭，已签时跳过，遇到验证请前往 HoYoLAB。
- 原侧栏米游社社区入口改为打开 HoYoLAB 官网，浏览器可能需要单独登录。国服专用接口保留原认证方式。
- 移除胡桃云账号、祈愿云同步、深渊与剧诗上传和云端统计、胡桃专用 JSON 导入。本地记录、祈愿统计和 UIGF 导入保留。

## 安装与升级

从同一发布页下载 DMG 和 SHA256SUMS，按 [README](README.md) 校验后安装。升级前建议备份本地记录，退出旧版后替换 TG International.app。沿用国际服应用标识和数据目录。仅提供 Apple Silicon 版本，使用 ad-hoc 签名，未经 Apple 公证。

签到逻辑通过模拟测试，未用真实账号验证领取奖励或跨重启自动签到。登录过期、风控验证和接口变化可能影响签到。高难战绩与图标限制见[功能对照](docs/asia.md)。

## English

The Asia dashboard now supports manual and optional startup check-in. Enable remembered login for startup check-in. The community shortcut opens HoYoLAB in your browser. HuTao Cloud features and the dedicated JSON importer have been removed. Local records and UIGF import remain available.

Back up local data before upgrading. This Apple Silicon build is ad-hoc signed and unnotarized. Check-in was tested with simulated data. Live rewards and sign-in across restarts remain unverified. See the [installation guide](README.en.md).
