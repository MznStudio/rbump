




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

