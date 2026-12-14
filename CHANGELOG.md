## [0.1.13] - 2026-12-14
### 🚀 新增功能

- [9a2be01](/-/commit/9a2be01d2214f5b6a33f041ea85680421bb04ac2) 新增(i18n): --lang 增加小写 -l 别名，与 -L 并存 (.workbuddy/memory/2026-12-14.md, README.md, src/cli/args.rs)

### 📝 文档更新

- [39e41ef](/-/commit/39e41efaed57afb9a6ea2c14f4450d817d58effa) 文档(docs): 同步 DEVELOPMENT/GETTING-STARTED 的 i18n 内容 (.workbuddy/memory/2026-12-14.md, docs/DEVELOPMENT.md, docs/GETTING-STARTED.md)
- [d0beb78](/-/commit/d0beb7833d70ae7782c27b4a214f42f4986b321a) 文档(.workbuddy): 新增英文 README，中文 README 设为默认 (.workbuddy/memory/2026-12-14.md, README.en.md, README.md)

## [0.1.13-beta.0] - 2026-12-14
### 🚀 新增功能

- [3b94c5e](/-/commit/3b94c5ee9f1732b4af1495042e6d10e1cad84549) 新增(i18n): 配置文件支持 language 字段，优先级最高且 help 跟随 (.rbump.config.toml, .workbuddy/memory/2026-12-14.md, README.md, src/cli/args.rs, src/config/mod.rs, src/i18n/messages.rs, src/i18n/mod.rs, src/main.rs, src/types.rs)
- [1e4c013](/-/commit/1e4c013a7b66f749e0b15a78e7b6f90f13510a8f) 新增(i18n): 支持中英双语，语言按 locale 自动检测（非中文即英文） (.workbuddy/memory/2026-12-14.md, README.md, src/cli/args.rs, src/cli/errors.rs, src/cli/interactive.rs, src/config/mod.rs, src/config/schema.rs, src/core/changelog.rs, src/core/git.rs, src/core/provider.rs, src/core/version.rs, src/i18n/messages.rs, src/i18n/mod.rs, src/lib.rs, src/main.rs, src/types.rs, src/utils/semver.rs)

### 🩹 修复 Bug

- [9d16204](/-/commit/9d16204e98924f0e230201ad4db1bcdb1be355fd) 修复(i18n): Linux 读 /etc/locale.conf 补齐系统级语言检测 (.workbuddy/memory/2026-12-14.md, README.md, src/i18n/mod.rs)
- [1fb2180](/-/commit/1fb2180f4d8668ab1abf44113d8e63f86c621e15) 修复(i18n): 自动检测系统区域语言，修复中文 Windows 误判为英文 (.workbuddy/memory/2026-12-14.md, Cargo.lock, Cargo.toml, README.md, src/i18n/mod.rs)

### ✅ 测试用例

- [20ab7e4](/-/commit/20ab7e42ca96e3feb7ee952868a55126c6aaee9f) 测试(i18n): 补充无配置文件场景的 language 回退测试 (.workbuddy/memory/2026-12-14.md, src/config/mod.rs)

## [0.1.12] - 2026-12-14
### 🚀 新增功能

- [12a05a9](/-/commit/12a05a9e8a204ac8b020605bf16ee5d27ff1f7f8) 新增(conventional): 按 commit 真推断版本并同步菜单预览 (README.md, docs/DEVELOPMENT.md, docs/GETTING-STARTED.md, src/cli/interactive.rs, src/core/changelog.rs, src/core/version.rs, src/main.rs, tests/integration_test.rs)

### 📝 文档更新

- [c3652fe](/-/commit/c3652feb274c237d8a45ae9fc33960d548035f56) 文档(.workbuddy): 更新文档以同步 conventional 版本推断的实现变更 (.workbuddy/memory/2026-12-14.md)

### ✅ 测试用例

- [18bb9b6](/-/commit/18bb9b69c3c506f1e92a073c84e396bf12bf3267) 测试(core): 核对菜单预览值与正式计算值一致 (src/cli/interactive.rs, tests/integration_test.rs)

## [0.1.12-beta.0] - 2026-12-14
### 🩹 修复 Bug

- [4a280d0](/-/commit/4a280d0cf8a533af9dc0598fc5d42680265eb160) 修复(P3): 发布命令白名单校验增加词边界 (src/utils/security.rs)
- [0c8a6b4](/-/commit/0c8a6b4a3395ba3e48ffb9794ebade9049aaf334) 修复(P2-3): 批量更新部分失败时返回非零退出码 (src/cli/errors.rs, src/main.rs)
- [170856e](/-/commit/170856e289a7f222635d80ca042b9e347702a25f) 修复(P2-1): CHANGELOG 新版本条目插在主标题之后 (src/core/changelog.rs)
- [208f6fb](/-/commit/208f6fbfc7c833f674174963b49be4b976ec918c) 修复(P2-2): Rust workspace 子包不再误判为默认包 (src/core/version.rs, tests/integration_test.rs)
- [0a93f2d](/-/commit/0a93f2d99251f575f04d7a6baa97fab68c0e3ada) 修复(2/2): --rust 模式读取配置并支持 --show-config (src/main.rs, tests/integration_test.rs)
- [953e3ae](/-/commit/953e3ae11a4a02efda0518769b1afa46f2b5ae92) 修复(1/2): Git 操作失败时返回错误而非成功 (src/core/version.rs, tests/integration_test.rs)

### 📝 文档更新

- [1668461](/-/commit/16684612d03b71aedfe50dbe13d3d42d995c8346) 文档(README.md): 修正 tag 前缀表对 Rust 包的错误描述 (README.md)
- [3429fe3](/-/commit/3429fe3b64b9a422d12e638bd7e7ee3451f05e3d) 文档(docs): 同步 DEVELOPMENT 规格到本次行为修正 (docs/DEVELOPMENT.md)
- [6d554b2](/-/commit/6d554b27d04fef6fea5c40d4a8d097d285f6822c) 文档(README.md): 更新 README 与入门文档的 Rust 模式配置说明 (README.md, docs/GETTING-STARTED.md)

### 🔧 工具变更

- [6a2a241](/-/commit/6a2a2413006f54f26913997b558c1f73ebda6c46) 工具(.workbuddy): 新增 workbuddy 代码质检报告文件 (.workbuddy/memory/2026-12-14.md, .workbuddy/xinpect-report.html, .workbuddy/xinpect-report.json)

## [0.1.11] - 2026-12-13
### 📦 构建系统

- [9c9e1f8](/-/commit/9c9e1f89a2d08ca17c850749b9215e2665f69b94) 构建(.rbump.config.toml): 升级版本至0.1.10并更新配置 (.rbump.config.toml, CHANGELOG.md, Cargo.toml)
- [110acc7](/-/commit/110acc7372917c4fbe93c1a175c6c6cd3d593fbc) 构建(.rbump.config.toml): 禁用 rbump 的 dryRun 模式 (.rbump.config.toml)

### 👷 CI/CD

- [6c04052](/-/commit/6c04052aa342dfaae2e4f8fd6629ba20ef376a89) CI(.cnb.yml): 增补Cargo.toml到同步白名单 (.cnb.yml, .workbuddy/memory/2026-12-13.md)

## [0.1.10] - 2026-12-13
### 📦 构建系统

- [110acc7](/-/commit/110acc7372917c4fbe93c1a175c6c6cd3d593fbc) 构建(.rbump.config.toml): 禁用 rbump 的 dryRun 模式 (.rbump.config.toml)

### 👷 CI/CD

- [6c04052](/-/commit/6c04052aa342dfaae2e4f8fd6629ba20ef376a89) CI(.cnb.yml): 增补Cargo.toml到同步白名单 (.cnb.yml, .workbuddy/memory/2026-12-13.md)

## [0.1.9] - 2026-12-13
### 👷 CI/CD

- [31741fb](/-/commit/31741fb5291fc38841d20e0a889c643299b47743) CI(.cnb.yml): 修复 CNB 配置中正式版本 tag 未触发 GitHub 同步的问题 (.cnb.yml, .workbuddy/memory/2026-12-13.md)

## [0.1.8] - 2026-12-13
### 👷 CI/CD

- [cd9212e](/-/commit/cd9212eee3529d7c5a6d14c6323e29c28483a669) CI(.cnb.yml): 添加 GitHub Actions 自检工作流并同步配置 (.cnb.yml, .cnb/web_trigger.yml, .github/workflows/ci.yml, .workbuddy/memory/2026-12-13.md)

## [0.1.8-beta.1] - 2026-12-13
### 👷 CI/CD

- [861c346](/-/commit/861c346d96d15ce7b8adc00bbf0c58a1a9d4356d) CI(.cnb.yml): add web trigger for github publishing (.cnb.yml, .cnb/web_trigger.yml)

## [0.1.8-beta.0] - 2026-12-13
### 🩹 修复 Bug

- [a001614](/-/commit/a001614ba0b44625e8bc24589740f455040880bd) 修复(.cnb.yml): 修复 crates_pipeline 锚点类型错误导致的发布失效 (.cnb.yml, .workbuddy/memory/2026-12-13.md)

### 👷 CI/CD

- [471d478](/-/commit/471d478df3f09d5594889ef400ebf26a692f91a1) CI(.cnb.yml): 添加 GitHub 同步流水线及 tag 触发规则 (.cnb.yml)

## [0.1.7] - 2026-12-13
### 🚀 新增功能

- [83c616a](/-/commit/83c616abd35ac3d981d47dc49065cfaa66bf3992) 新增(core): 重构版本管理核心逻辑支持混合项目与统一 tag 命名规则 (.workbuddy/memory/2026-12-13.md, Cargo.lock, README.md, docs/DEVELOPMENT.md, docs/GETTING-STARTED.md, src/cli/args.rs, src/config/mod.rs, src/config/schema.rs, src/core/git.rs, src/core/provider.rs, src/core/version.rs, src/main.rs, tests/integration_test.rs)

### 🩹 修复 Bug

- [67272e3](/-/commit/67272e37b5604c3a50bc698b3a215b3591b0a20d) 修复(changelog): 修复 CHANGELOG 顶部累积空行的问题 (.workbuddy/memory/2026-12-13.md, CHANGELOG.md, src/core/changelog.rs)

## [0.1.6] - 2026-12-13
### 📦 构建系统

- [db258a4](/-/commit/db258a4a7487cc437d9844ba562824651c29992d) 构建(Cargo.lock): 更新 rbump 版本至 0.1.6-beta.0 (Cargo.lock)

## [0.1.6-beta.0] - 2026-12-13
### 🩹 修复 Bug

- [38361fd](/-/commit/38361fdf88319571ebee6581c7a488d059fd26c2) 修复(ci): 安装 clippy 组件后再执行严格检查 (.cnb.yml)
- [ec549bd](/-/commit/ec549bd0801f62245eeec8e08d20458a23d3a581) 修复(Cargo.lock): 降级 comfy-table 至 7.2.1 修复 MSRV 构建失败 (Cargo.lock, Cargo.toml, src/main.rs)
- [f088952](/-/commit/f08895220f72d1c7b299a7df667a074e9d41a7b7) 修复(Cargo.lock): 降级 comfy-table 至 8.0.0 以兼容 rustc 1.87 (Cargo.lock, Cargo.toml)

### 📝 其他

- [450f933](/-/commit/450f9336383db463a7c537745f61ac7c79e7a59b) 合并来自: 合并来自 auto/fix-clippy-component-6f53 的合并请求 #8
- [8ab1776](/-/commit/8ab1776f66b0ee0d60c2654e3362e0ef650c0f7d) 合并来自: 合并来自 auto/fix-comfy-table-msrv-0fca 的合并请求 #6
- [f187fed](/-/commit/f187fed7e7b650fb73fe6166e433698a4488aba3) 合并来自: 合并来自 auto/fix-msrv-comfy-table-ae81 的合并请求 #4

### 📦 构建系统

- [e3381f6](/-/commit/e3381f6195514867dce9f9641b45663f67e14150) 构建(.cnb.yml): 配置 crates.io 发布白名单及相关文件 (.cnb.yml, .rbump.config.toml, .workbuddy/memory/2026-12-13.md, Cargo.toml, LICENSE)

## [0.1.5] - 2026-12-13
### 📦 构建系统

- [517fcc0](/-/commit/517fcc04fe8881244d6ff06b1ec7c816cbb2933c) 构建(.cnb.yml): 升级 rbump 版本至 0.1.4 并更新 CNB 配置 (.cnb.yml, .workbuddy/memory/2026-12-13.md, Cargo.lock)

## [0.1.4] - 2026-12-13
### 🚀 新增功能

- [8bc568d](/-/commit/8bc568dfed567479c33d9e2a10d7f8bfd99f0d90) 新增(core): 新增控制台美化与 CNB 手动发布配置 (.cnb.yml, .cnb/web_trigger.yml, .workbuddy/memory/2026-12-13.md, Cargo.lock, Cargo.toml, src/cli/errors.rs, src/cli/interactive.rs, src/core/version.rs, src/main.rs, src/utils/logger.rs)

## [0.1.3] - 2026-12-13
### 🩹 修复 Bug

- [7d6e325](/-/commit/7d6e325a02e74aaa1f223f0e74c41f201df8f7c1) 修复(.workbuddy): 修正 semver 版本递增逻辑对齐 npm 规则 (.workbuddy/memory/2026-12-13.md, src/utils/semver.rs)

## [0.1.3-beta.0] - 2026-12-13
### 📝 其他

- [389ed66](/-/commit/389ed665111d325c5c946a888f9de172eca31368) 修复批量版本更新仅校验首个包tag冲突(core): 修复批量版本更新仅校验首个包tag冲突、预发布版release递增逻辑及超长版本号panic问题 (.workbuddy/memory/2026-12-13.md, .workbuddy/removed-ci-config/.cnb.yml, .workbuddy/removed-ci-config/.cnb/web_trigger.yml, src/cli/args.rs, src/config/schema.rs, src/core/changelog.rs, src/core/version.rs, src/main.rs, src/types.rs, src/utils/semver.rs, tests/integration_test.rs)

## [0.1.2] - 2026-08-29
### 🔧 工具变更

- [f874784](/-/commit/f874784eb794e5b925e8e97b59338d8bfa7e7c78) 工具(Cargo.lock): release rbump v0.1.1, add getting started doc (Cargo.lock, README.md, docs/GETTING-STARTED.md)

# Changelog

## [0.1.1] - 2026-08-29
### 🩹 修复 Bug

- [3eb024e](/-/commit/3eb024ea9e8539916519e0806223359b200a0d61) 修复(git): 使用 git add -A 以包含新增的 CHANGELOG.md (src/core/git.rs, src/core/version.rs)

### 🔧 工具变更

- [b944191](/-/commit/b944191b649de56993892de830eddb6c33c0b224) 工具(core): 初始化 rbump 项目，完成基础框架与核心功能实现 (.gitignore, Cargo.lock, Cargo.toml, README.md, docs/DEVELOPMENT.md, src/cli/args.rs, src/cli/errors.rs, src/cli/interactive.rs, src/cli/mod.rs, src/config/mod.rs, src/config/schema.rs, src/core/changelog.rs, src/core/git.rs, src/core/mod.rs, src/core/provider.rs, src/core/version.rs, src/lib.rs, src/main.rs, src/types.rs, src/utils/logger.rs, src/utils/mod.rs, src/utils/path.rs, src/utils/security.rs, src/utils/semver.rs, tests/integration_test.rs)

