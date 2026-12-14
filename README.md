# rbump

中文 | [English](README.en.md)

企业级版本管理工具，支持单包与 Monorepo，覆盖 **Node（`package.json`）** 和 **Rust（`Cargo.toml`）** 两类项目。

**纯 Rust 实现，零 Node 依赖**：不依赖 Node.js / npm / 任何 JS 运行时；配置只认 TOML / YAML；Git 操作直接调用系统 `git`。产物是单个原生二进制，Linux / macOS / Windows 均可运行。

---

## 目录

- [功能特性](#功能特性)
- [多语言](#多语言)
- [安装](#安装)
- [快速开始](#快速开始)
- [命令行参考](#命令行参考)
- [版本升级类型](#版本升级类型)
- [配置文件](#配置文件)
- [工作模式](#工作模式)
- [Git 与 CHANGELOG](#git-与-changelog)
- [发布](#发布)
- [典型工作流](#典型工作流)
- [常见问题](#常见问题)
- [相关文档](#相关文档)

---

## ✨ 功能特性

- **9 种升级类型**：`major / minor / patch / next / pre-patch / pre-minor / pre-major / as-is / conventional`，预发布规则对齐 npm `semver`（含"预发布毕业"行为）
- **双生态**：Node 项目支持 pnpm/npm 发布；Rust 项目用 `toml_edit` 保格式写回 `Cargo.toml`（保留注释与排版），支持 `cargo publish`
- **混合 Monorepo**：同一仓库中 Node 包与 Rust 包混用时，按每个包的文件路径自动判定生态，无需手动切换
- **Monorepo 编排**：多包配置、`all` 批量更新、逐包交互式选择
- **Git 集成**：自动 commit / 打 tag / push，tag 重复检测（冲突时在任何文件写入前中止）
- **CHANGELOG 生成**：解析 conventional commits、emoji 分组，自动识别 keepachangelog / conventional 两种已有格式并追加，commit 链接自动适配 GitHub / GitLab / Bitbucket / Gitee / Coding
- **Dry-run**：完整预览每个包的版本变化、tag、CHANGELOG 和 Git/发布开关，不落盘
- **终端友好**：TTY 下彩色输出与表格预览，CI / 重定向时自动降级为纯文本，`NO_COLOR` 可强制关闭颜色
- **多语言**：中文 / 英文双语，CLI 参数、`--help`、日志、错误提示与 CHANGELOG 分组标题均随语言切换

---

## 🌐 多语言

rbump 支持 **中文（zh）** 与 **英文（en）** 两种输出语言。语言按以下优先级确定（高 → 低）：

| 优先级 | 方式 | 示例 |
|---|---|---|
| 1 | 配置文件顶层 `language`（最高） | `.rbump.config.toml` 里写 `language = "zh"`，覆盖下面所有方式（含 `--help`） |
| 2 | CLI 参数 `--lang` / `-L` / `-l` | `rbump --lang en patch`、`rbump -l zh patch`（也支持 `--lang=en`） |
| 3 | 环境变量 `RBUMP_LANG` | `RBUMP_LANG=zh rbump patch` |
| 4 | 自动检测：locale 变量 + 系统区域 | POSIX 变量（`LC_ALL` / `LC_MESSAGES` / `LANG`）与系统区域语言**任一含 `zh` 即中文**，否则英文 |
| 5 | 默认 | 无以上信号时为**英文** |

说明：

- **配置文件 `language` 优先级最高**：项目一旦指定，命令行 `--lang` 和环境变星都盖不过它，连 `--help` 也会跟随。适合在语言检测不可靠的环境（鸿蒙、无 locale 变量的 CI）固定语言；临时改语言请修改配置文件或注释掉该字段。
- 语言规则是「**非中文即英文**」：自动检测时只要检测到中文信号就用中文，否则英文。
- **自动检测同时看系统级语言信号**（三平台各有可靠来源）：
  - Windows：`GetUserPreferredUILanguages`（系统首选语言）
  - macOS：`CFLocaleCopyPreferredLanguages`（系统首选语言）
  - Linux：`/etc/locale.conf`（systemd 系统配置，独立于 shell 环境变量，读 `LANG` / `LC_ALL` / `LC_MESSAGES` / `LANGUAGE`）
  这一点很关键：Windows 上 `LANG`/`LC_ALL` 常被 Git Bash 伪造成 `en_US`，Linux 上 shell 环境变量也可能与系统配置不一致——程序因此额外读取系统级来源，中文系统即使 locale 显示英文也会自动显示中文。想强制切换用 `--lang` 或 `RBUMP_LANG`。
- `C` / `POSIX` / 空值在 locale 变量里视为"未指定"并跳过，不会误判为中文。
- `--lang` 只影响输出文案，**不改变版本号、tag、commit message 等业务内容**。
- 作为库调用（`VersionManager` 等）时默认中文、不读取环境变量，语言由 CLI 入口统一决定，避免影响上游程序。
- 语言会同步作用于 `--help` 示例、预览表格、日志、错误提示，以及 **CHANGELOG 的分组标题**（如 `新增功能` ↔ `Features`）。已写入 CHANGELOG 的历史内容不会被改写。

```bash
# 中文输出并查看帮助
rbump --lang zh --help

# 用环境变量临时切中文
RBUMP_LANG=zh rbump patch

# 按系统 locale 自动选择（中文 locale 输出中文，其余一律英文）
rbump patch
```

---

## 📦 安装

### 从 crates.io 安装（最省事）

```bash
cargo install rbump
# 装到 ~/.cargo/bin（Windows 为 %USERPROFILE%\.cargo\bin），确保该目录在 PATH 中
```

> 需要 Rust 工具链，但不需要克隆源码。更新到最新版用 `cargo install rbump --force`。

### 从源码构建

依赖：Rust 工具链（stable，建议 1.75+，[rustup](https://rustup.rs)）与系统 `git`。**不需要 Node.js，也不需要 C/C++ 编译器**。

```bash
git clone https://cnb.cool/mznjs/rust/rbump.git
cd rbump
cargo build --release
# 产物：target/release/rbump（Windows 为 rbump.exe）
```

### 安装到 PATH

```bash
cargo install --path .
# 之后可在任意目录直接使用 rbump 命令
```

也可以直接把 `target/release/rbump(.exe)` 复制到任意已在 `PATH` 中的目录；运行二进制本身不需要 Rust 工具链。

### 验证安装

```bash
rbump --version
rbump --help
```

> 全新机器（无 Rust 工具链）的分平台安装步骤见 [docs/GETTING-STARTED.md](docs/GETTING-STARTED.md)。

---

## 🚀 快速开始

以下命令都假设当前终端已位于项目根目录，且该目录是 git 仓库。

### 1. 单包 Node 项目（零配置）

```bash
rbump patch              # 1.2.3 → 1.2.4，自动 commit + tag v1.2.4 + 更新 CHANGELOG
rbump minor              # 1.2.3 → 1.3.0
rbump major              # 1.2.3 → 2.0.0
rbump patch --no-push    # 只提交到本地，不推送远端
```

零配置时默认操作当前目录的 `package.json`。

### 2. 单包 Rust 项目

含 `Cargo.toml` 的项目加 `-r`（或 `--rust`），用 `toml_edit` 保格式写回版本号：

```bash
rbump -r patch           # 0.4.1 → 0.4.2，tag 为 my-crate@0.4.2
rbump --rust minor
```

Rust 模式同样读取 `.rbump.config.*` 中的 `git` / `defaults` / `publish` 配置（`packagePaths` 由根 `Cargo.toml` 覆盖），`--show-config` 也可用。

### 3. Monorepo（配置驱动）

在项目根目录创建 `.rbump.config.toml`：

```toml
[packagePaths]
default = "package.json"
cli = "packages/cli/package.json"
core = "packages/core/package.json"

[git]
push = false             # 本地提交，CI 里再推送
tagPrefix = "v"
```

```bash
rbump cli patch          # 只更新 cli 包
rbump all minor          # 批量更新所有包
rbump all                # 逐包交互式选择升级类型
rbump --show-config      # 查看最终生效的配置
```

### 4. 路径模式（不写配置，直接指目录）

```bash
rbump ./packages/my-pkg patch     # 更新该目录下的 package.json
rbump ./backend -r minor          # 更新该目录下的 Cargo.toml
```

### 5. 先预览再执行

```bash
rbump all minor --dry-run
```

---

## 📖 命令行参考

```
rbump [PACKAGE|PATH] [TYPE] [选项]
```

### 位置参数

| 参数 | 说明 |
|---|---|
| `PACKAGE` | 配置 `[packagePaths]` 中声明的包名，或 `all`（所有包），或项目目录路径 |
| `TYPE` | 版本升级类型，见[版本升级类型](#版本升级类型)。单独写类型时（如 `rbump patch`）默认操作 `default` 包 |

### 选项

| 选项 | 说明 |
|---|---|
| `-d, --dry-run` | 预览模式，只显示将要执行的操作，不落盘、不提交、不推送 |
| `-v, --verbose` | 详细输出 |
| `-n, --no-commit` | 禁用自动 git 提交 |
| `-p, --no-push` | 禁用自动推送 |
| `--no-tag` | 不打 tag |
| `--tag-prefix <PREFIX>` | 覆盖 tag 前缀，默认 `v` |
| `--no-changelog` | 不生成 / 更新 CHANGELOG |
| `--custom <VERSION>` | 直接写死指定版本（忽略升级类型） |
| `-u, --allow-uncommitted` | 允许在有未提交更改时继续 |
| `-P, --publish` | 更新后执行发布命令 |
| `-c, --show-config` | 打印当前生效的配置并退出 |
| `-r, --rust` | Rust 项目模式，操作 `Cargo.toml` |
| `-l, -L, --lang <LANG>` | 输出语言：`zh`（中文）/ `en`（英文），详见[多语言](#多语言) |
| `-h, --help` | 显示帮助 |
| `--version` | 显示版本号 |

> 配置字段用 **camelCase**（如 `tagPrefix`、`autoCommit`），CLI 选项用 **kebab-case**（如 `--tag-prefix`、`--no-push`），注意区分。

---

## 🔢 版本升级类型

预发布标识符统一为 **`beta`**。下表的"当前版本"列以 `1.2.3` 为例（正式版）：

| 类型 | 规则 | 结果 |
|---|---|---|
| `major` | 主版本 +1，minor/patch 清零，去掉预发布 | `2.0.0` |
| `minor` | 次版本 +1，patch 清零，去掉预发布 | `1.3.0` |
| `patch` | patch +1，去掉预发布 | `1.2.4` |
| `next` | 与 `patch` 相同 | `1.2.4` |
| `pre-patch` | patch +1 并加 `-beta.0` | `1.2.4-beta.0` |
| `pre-minor` | minor +1，patch 清零，加 `-beta.0` | `1.3.0-beta.0` |
| `pre-major` | major +1，低位清零，加 `-beta.0` | `2.0.0-beta.0` |
| `as-is` | 保持当前版本不变（通常配合 `--custom` 写死版本） | `1.2.3` |
| `conventional` | 从上次 tag 以来的 commit subject 推断级别：`feat!` / `BREAKING` → major，`feat` → minor，`fix` / `perf` → patch，无可发布 commit 回退 patch；同时生成分组 CHANGELOG | `1.3.0`（有 feat 时） |

### 预发布版本的"毕业"行为

当前版本已是预发布时，正式版递增遵循 npm `semver` 规则——**先"毕业"到同版本号的正式版，而不是盲目进位**：

| 当前版本 | `patch` | `minor` | `major` |
|---|---|---|---|
| `1.0.0-beta.1` | `1.0.0` | `1.0.0` | `1.0.0` |
| `1.2.0-beta.1` | `1.2.0` | `1.2.0` | `2.0.0` |
| `1.2.3-beta.1` | `1.2.3` | `1.3.0` | `2.0.0` |

已是预发布时：`pre-patch` 对末位数字 +1（预发布标识不是 `beta` 则重置为 `beta.0`）；`pre-minor` 与 `pre-major` 则直接进位到下一个 minor / major 的 `beta.0`。

| 当前版本 | `pre-patch` | `pre-minor` | `pre-major` |
|---|---|---|---|
| `1.2.3-beta.0` | `1.2.3-beta.1` | `1.3.0-beta.0` | `2.0.0-beta.0` |
| `1.3.0-beta.0` | `1.3.0-beta.1` | `1.4.0-beta.0` | `2.0.0-beta.0` |
| `1.0.0-rc.0` | `1.0.0-beta.0` | `1.1.0-beta.0` | `2.0.0-beta.0` |

> 版本号解析较宽松：容忍前导 `v`（`v1.2.3`）与 `=`（`=1.2.3`），缺省 patch 位会补齐（`1.2` 视为 `1.2.0`）。

---

## ⚙️ 配置文件

### 文件查找顺序

rbump 只识别以下三种文件名，按优先级取第一个找到的：

| 文件名 | 格式 |
|---|---|
| `.rbump.config.toml` | TOML（推荐） |
| `.rbump.config.yaml` | YAML |
| `.rbump.config.yml` | YAML |

1. 若设置了环境变量 `RBUMP_CONFIG`，优先加载它指向的文件（相对路径按当前目录解析）；
2. 否则在当前工作目录按上表顺序查找；
3. 都找不到时使用内置默认配置（仅操作 `package.json` 这个 `default` 包）。

> 明确**不支持** `.rbump.config.js / .ts / .json` 等 JS 生态配置格式。配置文件里写的 `package.json` / `Cargo.toml` 是**被操作对象**，不是 rbump 自身的配置格式。

### 配置字段

配置包含顶层字段 `language` 与四个配置段 `[packagePaths]`、`[defaults]`、`[git]`、`[publish]`，均为可选。

#### 顶层 `language` —— 输出语言

| 字段 | 类型 | 默认 | 说明 |
|---|---|---|---|
| `language` | string | 自动检测 | `"zh"` 中文 / `"en"` 英文（也接受 `zh-CN`、`en-US`、`中文`、`英文` 等写法） |

这是**优先级最高**的语言设置：配置文件一旦指定，就覆盖 `--lang`、`RBUMP_LANG` 和系统 locale 自动检测——包括 `--help` 的输出语言。适合在语言检测不可靠的环境（如鸿蒙、无 locale 变量的 CI）里固定语言。非法值会被忽略，回落到下一级设置。详见[多语言](#多语言)。

#### `[packagePaths]` —— 声明要管理的包

| 键 | 含义 |
|---|---|
| `<包名>` | 包名 → 相对项目根目录的清单文件路径 |

- 键名 `default` 有特殊含义：代表根目录主包。
- 路径必须是项目内的相对路径，rbump 会做越界校验。
- 声明顺序会被保留，`all` 批量更新按此顺序处理。
- 支持同一文件中混写 `package.json` 与 `Cargo.toml`，rbump 按各包路径自动判定生态。

#### `[git]`

| 字段 | 类型 | 默认 | 说明 |
|---|---|---|---|
| `autoCommit` | bool | `true` | 更新后自动 `git commit` |
| `push` | bool | `true` | commit 后自动 `git push` |
| `tag` | bool | `true` | 是否打 tag |
| `tagPrefix` | string | `"v"` | tag 前缀（详见[tag 命名规则](#tag-命名规则)） |
| `changelog` | bool | `true` | 是否生成 / 更新 CHANGELOG |
| `commitMessage` | string | `"chore: bump version to {{newVersion}}"` | 提交信息模板，`{{newVersion}}` 会被替换 |
| `commitPath` | string | 空 | 生成 commit 链接时拼到仓库 URL 后的路径，一般可省略（自动推断） |

#### `[defaults]` —— 把常用选项写进配置

| 字段 | 类型 | 默认 | 说明 |
|---|---|---|---|
| `releaseType` | string | `patch` | 不传类型时的默认升级类型 |
| `dryRun` | bool | `false` | 默认开启预览模式 |
| `verbose` | bool | `false` | 默认详细输出 |
| `allowUncommitted` | bool | `false` | 默认容忍脏工作区 |
| `publish` | bool | `false` | 默认发布 |

#### `[publish]`

| 字段 | 类型 | 默认 | 说明 |
|---|---|---|---|
| `command` | string | Node：`pnpm publish --access public --no-git-checks`<br>Rust：`cargo publish` | 加 `-P/--publish` 时执行的命令 |

### 配置示例

**TOML：**

```toml
language = "zh"   # 可选：输出语言，优先级最高

[packagePaths]
default = "package.json"
cli = "packages/cli/package.json"
core = "packages/core/package.json"

[defaults]
releaseType = "patch"
dryRun = false

[git]
autoCommit = true
push = false
tag = true
tagPrefix = "v"
changelog = true
commitMessage = "chore: bump version to {{newVersion}}"

[publish]
command = "pnpm publish --access public --no-git-checks"
```

**YAML（等价写法）：**

```yaml
language: zh   # 可选：输出语言，优先级最高
packagePaths:
  default: package.json
  cli: packages/cli/package.json
defaults:
  releaseType: patch
  dryRun: false
git:
  autoCommit: true
  push: false
  tag: true
  tagPrefix: v
  changelog: true
  commitMessage: "chore: bump version to {{newVersion}}"
publish:
  command: "pnpm publish --access public --no-git-checks"
```

> 用 `rbump --show-config` 可打印实际加载的配置文件路径与所有合并后的值，排查配置是否生效。

---

## 🧭 工作模式

| 模式 | 触发方式 | 配置来源 | `--show-config` |
|---|---|---|---|
| 配置模式 | `rbump cli patch`、`rbump all minor`、`rbump patch` | `.rbump.config.*` 或 `RBUMP_CONFIG` | ✅ 生效 |
| Node 路径模式 | `rbump ./packages/x patch` | 加载配置里的 git/defaults/publish，`packagePaths` 由路径参数覆盖 | ✅ 生效 |
| Rust 单包模式 | `rbump -r patch` | 加载配置里的 git/defaults/publish，`packagePaths` 由根 `Cargo.toml` 覆盖 | ✅ 生效 |
| 交互式批量 | `rbump all`（不带类型，TTY 环境） | 配置模式 + 逐包选择类型 | — |

说明：

- **配置模式**主要面向 Node Monorepo：靠 `[packagePaths]` 编排多个包。
- **Rust 单包模式**读取配置文件中的 `git` / `defaults` / `publish`，CLI 参数（`--no-commit` / `--no-push` / `--tag-prefix` 等）优先覆盖；`packagePaths` 始终由根 `Cargo.toml` 决定。
- **混合仓库**推荐用配置模式，把 `package.json` 与 `Cargo.toml` 都写进 `[packagePaths]`，rbump 会逐包按路径判定生态。
- **非交互环境**（CI / 脚本）下，`rbump all` 必须显式给出升级类型，否则会因需要交互选择而报错。

---

## 🔀 Git 与 CHANGELOG

### tag 命名规则

| 场景 | tag 格式 | 示例 |
|---|---|---|
| Node 主包（`default`），默认前缀 `v` | `v{version}` | `v1.2.4` |
| Node 子包 | `{包名}@{version}` | `cli@1.2.4` |
| Rust 包（包括主包） | `{包名}@{version}` | `my-crate@0.4.2` |
| 自定义前缀（`--tag-prefix` / `tagPrefix` ≠ `v`，仅对 Node 包生效） | `{前缀}{version}`（Rust 包不受影响，仍为 `{包名}@{version}`） | `rel1.2.4` |

打 tag 前会检查 tag 是否已存在；冲突时在任何文件写入前中止，避免"版本已改、tag 没打"的不一致状态。

### 脏工作区

- 默认要求工作区干净，避免在不一致状态下提交。
- `--dry-run` 只警告不阻断（只读操作不落盘）。
- 交互式环境会询问是否继续；CI / 脚本等非交互环境会直接报错退出。
- 确认安全时可加 `-u, --allow-uncommitted` 跳过检查。

### CHANGELOG

- 开启时（默认）自动生成 / 追加 `CHANGELOG.md`。
- 解析 conventional commits（`feat:` / `fix:` 等）按类型分组，带 emoji。
- 自动识别已有文件格式（keepachangelog / conventional）并追加到对应位置。
- commit 链接根据 `git remote` 自动推断，支持 GitHub、GitLab、Bitbucket、Gitee、Coding。

---

## 📤 发布

加 `-P, --publish` 时，rbump 会在版本更新完成后按包执行 `[publish].command`（未配置时用生态默认值：Node 为 `pnpm publish --access public --no-git-checks`，Rust 为 `cargo publish`）。

```bash
rbump cli patch --publish       # Node 包发布
rbump -r patch -P               # Rust 包发布
```

- 发布命令会经过安全白名单校验；非法命令在写文件之前就被拒绝。
- 发布前建议先用 `--dry-run` 预览确认版本与 tag 正确。
- 发布到 crates.io 需要本地已配置 `CARGO_REGISTRY_TOKEN` 或已 `cargo login`。

---

## 💡 典型工作流

**A. 本地发版，暂不推远端**

```bash
rbump patch --no-push
# 检查 git log / tag / CHANGELOG 无误后：
git push && git push --tags
```

**B. 发布前预览（CI / 新人最安全）**

```bash
rbump all minor --dry-run
```

**C. 指定精确版本**

```bash
rbump --custom 1.5.0
```

**D. Monorepo 逐包不同版本**

```bash
rbump all            # 交互式为每个包选 major / minor / patch
```

**E. 更新并发布**

```bash
rbump cli patch --publish
```

**F. 排查配置是否生效**

```bash
rbump --show-config
```

---

## ❓ 常见问题

**Q：提示 "Cargo.toml 文件不存在" / "未找到 package.json"**
Rust 项目忘了加 `-r`，或路径模式指向的目录里没有对应清单文件。

**Q：提示"检测到未提交的 Git 更改"并中止**
先提交现有改动；确认安全时可加 `-u / --allow-uncommitted`。dry-run 下只会警告。

**Q：配置没生效 / 用了默认配置**
文件名必须严格是 `.rbump.config.toml / .yaml / .yml`，且位于运行 `rbump` 的目录。用 `rbump --show-config` 查看实际加载结果；也可用 `RBUMP_CONFIG=./path/to/config.toml rbump ...` 显式指定。Rust 单包模式（`-r`）同样会读取配置文件。

**Q：YAML / TOML 字段名不生效**
配置字段统一用 camelCase（`autoCommit`、`tagPrefix`、`commitMessage`），CLI 选项用 kebab-case（`--no-push`、`--tag-prefix`）。

**Q：`rbump all` 在 CI 里报"未指定版本类型"**
非交互环境必须显式传类型，如 `rbump all patch`。

**Q：路径越界安全错误**
`[packagePaths]` 中的路径必须是项目内的相对路径；rbump 会校验清单文件不超出项目根目录。

**Q：`--show-config` 在 Rust 模式没反应**
Rust 单包模式已支持 `rbump -r patch --show-config`：打印合并后的配置并退出，不执行版本更新。若仍无输出，确认运行目录与配置文件位置一致。

---

## 📚 相关文档

- [docs/GETTING-STARTED.md](docs/GETTING-STARTED.md) —— 全新环境从零安装、完整字段说明与排错
- [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) —— 项目结构、行为规格与开发说明

---

## License

[MIT](LICENSE)
