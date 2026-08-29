# rbump

企业级版本管理工具（独立 Rust 实现，行为对齐原 TS 版工具），支持单包和 Monorepo 场景。

**纯 Rust、零 Node 依赖**：不依赖 Node.js / npm / 任何 JS 运行时；配置仅支持 TOML / YAML，由 Rust 原生解析。

## ✨ 功能特性

- **版本管理**：`major / minor / patch / next / pre-patch / pre-minor / pre-major / as-is / conventional` 九种升级类型
- **双生态**：Node 项目（`package.json`，支持 pnpm/npm 发布）与 Rust 项目（`Cargo.toml`，`toml_edit` 保格式写回，支持 cargo publish）
- **Monorepo**：多包配置、`all` 批量更新、逐包交互选择
- **Git 集成**：自动 commit / 打 tag（`v{ver}` 或 `{name}@{ver}`）/ 推送，tag 重复检测
- **CHANGELOG 生成**：conventional commit 解析、emoji 分组、keepachangelog / conventional 双格式检测、commit 链接（GitHub/GitLab/Bitbucket/Gitee/Coding）
- **路径模式**：`rbump ./packages/my-pkg minor` 直接指定项目目录
- **安全检查**：路径越界校验、发布命令白名单、脏工作区确认
- **Dry-run**：完整预览将要执行的操作

> 🆕 **新环境（无 Node.js 的机器）从零开始？** 请直接看 [docs/GETTING-STARTED.md](docs/GETTING-STARTED.md) —— 含 Rust 工具链安装、git 准备、构建、安装到 PATH、配置字段全表与排错。

## 📦 安装

### 从源码构建（推荐）

依赖：仅 Rust 工具链（1.75+，[rustup](https://rustup.rs)）与系统 git。

```bash
git clone <repo-url> rbump
cd rbump
cargo build --release
# 产物：target/release/rbump(.exe)
```

### 安装到 PATH

```bash
cargo install --path .
# 之后可直接使用 rbump 命令
```

无 Node 环境要求——任何能装 Rust 工具链的系统（Linux / macOS / Windows）均可编译运行。

## 🚀 使用

### 单包项目（零配置）

```bash
rbump patch          # 升级补丁版本（自动识别 package.json / Cargo.toml）
rbump minor          # 升级小版本
rbump -r patch       # 显式 Rust 项目模式
rbump                # 交互式选择版本类型
```

零配置时默认操作当前目录的 `package.json`；含 `Cargo.toml` 的目录请加 `-r`。

### Monorepo

项目根目录创建 `.rbump.config.toml`（或 `.rbump.config.yaml`）：

```toml
[packagePaths]
default = "package.json"
cli = "packages/cli/package.json"

[git]
tagPrefix = "v"
push = true
changelog = true

[publish]
command = "pnpm publish --access public --no-git-checks"
```

```bash
rbump cli patch      # 更新指定包
rbump all minor      # 批量更新所有包
rbump all            # 逐包交互式选择
rbump --show-config  # 查看当前合并后的配置
```

### 路径模式

```bash
rbump ./packages/my-pkg patch   # 更新指定 Node 项目
rbump ./backend -r minor        # 更新指定 Rust 项目
```

### 常用选项

| 选项 | 说明 |
|---|---|
| `-d, --dry-run` | 预览模式，不落盘 |
| `-n, --no-commit` | 禁用自动提交 |
| `-p, --no-push` | 禁用推送 |
| `--no-tag` / `--no-changelog` | 禁用打 tag / CHANGELOG |
| `--custom 1.2.3` | 指定自定义版本号 |
| `-P, --publish` | 更新后发布 |
| `-u, --allow-uncommitted` | 容忍脏工作区 |
| `-c, --show-config` | 显示当前配置 |
| `-v, --verbose` | 详细输出 |

完整选项说明见 `rbump --help`。

## 🔧 开发

```bash
cargo test            # 运行全部测试（单元 + 集成，集成测试需要系统 git）
cargo clippy          # lint（当前 0 警告）
cargo build --release # 构建发布版
```

- 项目结构、行为规格、与原 TS 版工具的对齐说明见 [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)
- 配置文件：仅识别 `.rbump.config.toml / .yaml / .yml`（可用环境变量 `RBUMP_CONFIG` 显式指定），明确不支持 JS 生态配置格式
- 设计约束：不依赖 Node/npm 生态；git 操作通过系统 git CLI 完成（不引入 libgit2）

## 与原 TS 版工具的差异

| 项 | 原 TS 版 | rbump (Rust) |
|---|---|---|
| 运行时 | Node.js >= 18 | 无（原生二进制） |
| 配置格式 | TS/JS/JSON/YAML/TOML | 仅 TOML/YAML |
| Cargo.toml 写回 | 正则替换 | toml_edit（保留注释与格式） |
| `rbump patch`（单位置类型参数） | 会被误判为包名 | 自动识别为类型，操作 default 包 |
| dry-run 脏工作区 | 阻断 | 仅警告（只读操作不落盘） |

## License

MIT
