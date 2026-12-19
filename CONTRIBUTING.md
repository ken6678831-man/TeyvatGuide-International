# 参与贡献 · Contributing

向 [TeyvatGuide-International](https://github.com/ken6678831-man/TeyvatGuide-International) 的 **international** 分支提交小范围改动。说明用户场景、改动前后行为、验证环境和未验证项。界面变更请使用模拟数据截图。安全问题请遵循 [SECURITY.md](SECURITY.md)。

Target this fork’s **international** branch. Describe the change, macOS version, architecture, checks run and any gaps. Use fictional data. Preserve the [MIT notice](LICENSE) and provide sources and redistribution terms for new assets. Do not include credentials, exports, personal paths or build products.

## 在 Apple Silicon 上构建 · Build on Apple Silicon

安装 Xcode 命令行工具、Git、Node.js、pnpm 和 Rust（含 Cargo）。首发环境使用 Node.js 24.24.0、pnpm 12.18.0 和 Rust 1.100.1。这些是参考版本，未测试最低要求。

Install Xcode Command Line Tools, Git, Node.js, pnpm and Rust with Cargo. The versions above are reference versions. Run the commands in one terminal. Use Git 2.31 or newer. The Git settings below let Cargo fetch the public Tauri plugins over HTTPS without configuring an SSH key. They apply only to the subshell.

```sh
git clone --branch international https://github.com/ken6678831-man/TeyvatGuide-International.git
cd TeyvatGuide-International
pnpm install --frozen-lockfile
(
  set -e
  export PATH="/usr/bin:$PATH"
  git --version
  export CARGO_NET_GIT_FETCH_WITH_CLI=true
  export GIT_CONFIG_COUNT=1
  export GIT_CONFIG_KEY_0='url.https://github.com/tauri-apps/plugins-workspace.git.insteadOf'
  export GIT_CONFIG_VALUE_0='ssh://git@github.com/tauri-apps/plugins-workspace.git'
  export VITE_COMMIT_HASH="$(git rev-parse --short HEAD)"
  export VITE_BUILD_TIME="$(date +%s)"
  cargo fetch --locked --manifest-path src-tauri/Cargo.toml
  pnpm tauri build --bundles app
)
```

如需复现首发源码，在安装依赖前执行 `git switch --detach intl-v0.1.0`。首次构建需联网。示例在子进程中优先使用 Xcode 命令行工具提供的 Git，需 Git 2.31 或更新版本。默认产物为 `src-tauri/target/release/bundle/macos/TG International.app`，自定义 `CARGO_TARGET_DIR` 时从该目录查找。此步骤生成本地应用，未制作发布 DMG。

For the first release, switch to the tag before installing dependencies. The build produces a local app bundle. For development, replace the last build command inside the subshell with `pnpm tauri dev`.

## 提交前检查 · Checks

文档改动核对链接、截图、版本和 `git diff --check`。代码改动按范围执行下列检查，涉及账号时使用模拟数据。请保留原版权声明，新素材须说明来源与再分发依据。

Use the checks relevant to your change. For documentation, review links, screenshots and version claims.

```sh
git diff --check
pnpm lint-vue
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib -- asia::tests
```

## 版本与发布 · Releases

- 应用使用主版本、次版本、修订号三段数字。破坏性变更、兼容新增功能和修复分别递增对应位。国际服标签使用 `intl-vX.Y.Z`，预发布追加 `-rc.N` 并标为预发布。文档提交无需发布新安装包。
- 核对 package.json、Tauri 配置和 Cargo 应用版本。发布说明写明日期、上游基线、用户可见变化、升级或数据影响、测试范围、签名与公证状态、已知限制。同步更新 [CHANGELOG](CHANGELOG.md) 和[发布说明](RELEASE_NOTES.md)。
- 附件沿用 `TeyvatGuide-International-X.Y.Z-macOS-arm64.dmg` 和 `SHA256SUMS`。发布前验证安装包、签名及摘要。公开发布须经仓库维护者确认，发布后复核下载文件。已发布标签和附件保持不变，修复使用新版本。

Use independent semantic versions and the `intl-v` tag prefix. Document compatibility, upgrade impact, testing, signing and limitations. Publish the DMG and checksum together after maintainer approval.
