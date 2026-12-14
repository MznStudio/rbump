# rbump 新环境使用说明（从零开始）

> 面向一台**没有 Node.js、没有 npm、甚至可能是全新安装的操作系统**的机器，如何从零把 rbump 装好、配好并投入日常版本发布。
> rbump 是**纯 Rust**实现的版本管理工具：不依赖任何 JS 运行时，配置只认 `TOML / YAML`，git 操作直接调用系统 `git` CLI。

---

## 0. 这份文档解决什么

你拿到的机器可能：

- 只有操作系统，没装任何开发工具；
- 装了 Node 但你不希望版本发布工具依赖 npm（CI 缓存、构建时长、版本漂移都更省心）；
- 或者就是想在一个纯净环境跑一个原生二进制。

读完本文你可以：① 装好 Rust 工具链 ② 装好 git ③ 拿到 rbump 二进制 ④ 写对配置文件 ⑤ 跑通单包 / Monorepo / Rust 项目三种场景。

---

## 1. 环境要求（先确认）

| 项目 | 要求 | 说明 |
|---|---|---|
| 操作系统 | Linux / macOS / Windows 10+ | 跨平台一致，产物是单一原生二进制 |
| Rust 工具链 | `rustup` 管理的 stable（建议 ≥ 1.74） | 仅编译时需要；运行 rbump 不需要 Rust |
| 系统 git | ≥ 2.x，且在 `PATH` 中 | rbump 的 commit / tag / 取 commit 历史都调系统 `git` |
| C/C++ 编译器 | **不需要** | 全部依赖都是纯 Rust crate，无 openssl / sqlite 等 C 绑定 |
| 磁盘空间 | 源码 + 首次编译约 300–600 MB | 编译产物在 `target/`，发布二进制仅约 3 MB |
| Node.js / npm | **不需要** | 这是 rbump 相对原 TS 版的核心优势 |

> ⚠️ **前提**：rbump 的 Git 集成（自动提交、打 tag、生成 CHANGELOG 所需的 commit 历史）依赖一个**已初始化的 git 仓库**。请在你的项目根目录先 `git init`（或 clone 已有的仓库）再运行 rbump。

---

## 2. 安装 Rust 工具链（分平台）

rbump 是 Rust 项目，需要先有 `rustc` + `cargo`。最简单的方式是 `rustup`。

### 2.1 Linux

```bash
# 安装 rustup（会顺带装 stable 工具链与 cargo）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# 让 cargo 进入当前 shell 环境
source "$HOME/.cargo/env"
# 验证
rustc --version
cargo --version
```

### 2.2 macOS

```bash
# 方式 A：官方脚本（同 Linux）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# 方式 B：Homebrew
brew install rustup
rustup-init
```

> macOS 首次编译可能需要命令行开发工具：`xcode-select --install`。

### 2.3 Windows

1. 安装 **Visual Studio Build Tools**（或 Visual Studio Community），勾选工作负载 **“使用 C++ 的桌面开发”** —— 这会提供 MSVC 链接器（`link.exe`），否则 `cargo build` 会报 “linker not found”。
   - 若你更想用 GNU 工具链：安装 **MinGW-w64**，然后 `rustup toolchain install stable-gnu` 并 `rustup default stable-gnu`。
2. 从 <https://rustup.rs> 下载并运行 `rustup-init.exe`，一路回车（默认 MSVC target）。
3. **重新打开**一个终端（让 `cargo` 进入 `PATH`），验证：

```powershell
rustc --version
cargo --version
```

> 仅需要“编译 / 运行 rbump”的话，装好链接器 + rustup 即可，不必完整安装 Visual Studio IDE。

---

## 3. 安装 git（若系统还没有）

rbump 运行时直接调用 `git` 命令，必须可用：

```bash
# Linux (Debian/Ubuntu)
sudo apt-get install -y git
# Linux (RHEL/Fedora)
sudo dnf install -y git
# macOS
brew install git
# Windows：从 https://git-scm.com 下载安装，安装时保持默认（把 git 加入 PATH）
```

验证：

```bash
git --version
```

---

## 4. 获取 rbump 源码

```bash
git clone <repo-url> rbump
cd rbump
```

如果你只是想用、不想自己编译，也可以直接下载发布页的预编译二进制（详见第 12 节），跳过第 5 节。

---

## 5. 从源码构建

```bash
cd rbump
cargo build --release
```

- 首次编译会联网从 crates.io 下载依赖（clap / serde / toml / …），耗时取决于网速，通常 **1–3 分钟**。
- 产物位置：
  - Linux / macOS：`target/release/rbump`
  - Windows：`target/release/rbump.exe`
- 发布配置已开启 `lto = true` 与 `strip = true`（见 `Cargo.toml`），所以二进制体积小、启动快。

> 离线环境：可提前 `cargo vendor` 或配置私有 crates 镜像后再构建。

---

## 6. 安装到 PATH（三种方式，任选其一）

### 方式 A：用 cargo 安装（最省事，推荐）

```bash
cargo install --path .
```

装好后 `rbump` 会出现在 `~/.cargo/bin`（Windows 为 `%USERPROFILE%\.cargo\bin`），只要该目录在 `PATH` 即可全局调用。

### 方式 B：直接复制二进制

```bash
# Linux / macOS
sudo cp target/release/rbump /usr/local/bin/

# Windows（PowerShell，需管理员）
copy target\release\rbump.exe C:\Windows\System32\
# 或复制到任意你已在 PATH 中的目录
```

### 方式 C：用绝对路径调用（不想污染 PATH）

```bash
/path/to/rbump/target/release/rbump --version
```

### 验证安装

```bash
rbump --version   # 应输出 rbump 0.1.1（或当前版本）
rbump --help      # 应列出全部选项
```

---

## 7. 配置文件（核心）

### 7.1 文件从哪来、叫什么

rbump **只会读取以下三种名字之一**的配置文件（按此顺序，找到第一个即用，其余忽略）：

| 文件名 | 格式 |
|---|---|
| `.rbump.config.toml` | TOML |
| `.rbump.config.yaml` | YAML |
| `.rbump.config.yml` | YAML |

查找规则：

1. 若设置了环境变量 **`RBUMP_CONFIG`**，优先加载它指向的文件（相对路径基于当前目录解析，也可用绝对路径）；
2. 否则在**当前工作目录**下按上表顺序查找；
3. 都找不到 → 使用内置默认配置（仅操作 `package.json` 这一个“default”包）。

> ⚠️ **明确不支持** `package.json`、`.rbump.config.ts / .js / .json` 等 JS 生态配置作为 rbump 自身的配置来源（这是与原 TS 版的关键差异，也是对“纯 Rust、零 Node”约束的坚持）。
> 注意：`.rbump.config.toml` 里写的 `package.json` / `Cargo.toml` **是被操作对象**，不是 rbump 的配置格式，照常使用。

### 7.2 完整配置字段与默认值

配置包含顶层字段 `language` 与四段：`[packagePaths]`、`[git]`、`[publish]`（可选）、`[defaults]`（可选），均为可选。

#### 顶层 `language` —— 输出语言

| 字段 | 类型 | 默认 | 说明 |
|---|---|---|---|
| `language` | string | 自动检测 | `"zh"` 中文 / `"en"` 英文（也接受 `zh-CN`、`en-US`、`中文`、`英文`） |

这是**优先级最高**的语言设置：一旦指定，就覆盖 `--lang`、`RBUMP_LANG` 和系统 locale 自动检测，连 `--help` 也会跟随。适合在语言检测不可靠的环境（鸿蒙、无 locale 变量的 CI）固定语言；非法值忽略、回落到下一级。

语言优先级（高 → 低）：配置文件 `language` > `--lang`（`-l`/`-L`）> `RBUMP_LANG` > 系统信号（POSIX locale 变量 + 系统区域 + Linux `/etc/locale.conf`，任一含 `zh` 即中文）> 默认英文。`--lang` 只影响输出文案，不改版本号/tag/commit message。

#### `[packagePaths]` —— 声明要管理的包

| 键 | 含义 | 默认 |
|---|---|---|
| `<包名>` | 包显示名 → 相对项目根目录的清单文件路径 | `default = "package.json"` |

- 键名 `default` 有特殊含义：代表“根目录的主包”，CHANGELOG / tag 前缀逻辑会以它为基准。
- 路径相对**项目根目录**（即运行 `rbump` 的目录）。
- 顺序会被保留（与 JS 对象语义一致），批量更新 `all` 时按声明顺序处理。

#### `[git]` —— 版本发布时的 Git 行为

| 字段（camelCase） | 类型 | 默认 | 说明 |
|---|---|---|---|
| `autoCommit` | bool | `true` | 更新后自动 `git commit` |
| `push` | bool | `true` | commit 后自动 `git push` |
| `tag` | bool | `true` | 是否打 tag |
| `tagPrefix` | string | `"v"` | default 包 tag 前缀，如 `v1.2.3` |
| `changelog` | bool | `true` | 是否生成/更新 `CHANGELOG.md` |
| `commitMessage` | string | `"chore: bump version to {{newVersion}}"` | 提交信息模板，`{{newVersion}}` 会被替换 |
| `commitPath` | string | 空 | 生成 commit 链接时拼到仓库 URL 后的路径（如 `/commit/`），一般可省略，rbump 会自动推断 |

#### `[publish]` —— 发布命令

| 字段 | 类型 | 默认 | 说明 |
|---|---|---|---|
| `command` | string | Node: `pnpm publish --access public --no-git-checks`<br>Rust: `cargo publish` | 加 `-P/--publish` 时执行的命令 |

#### `[defaults]` —— 把常用选项写死进配置

| 字段 | 类型 | 默认 | 说明 |
|---|---|---|---|
| `releaseType` | string | `patch` | 不传类型时的默认升级类型 |
| `dryRun` | bool | `false` | 默认开启预览模式 |
| `verbose` | bool | `false` | 默认详细输出 |
| `allowUncommitted` | bool | `false` | 默认容忍脏工作区 |
| `publish` | bool | `false` | 默认发布 |

### 7.3 配置示例

**TOML（推荐）**：

```toml
language = "zh"   # 可选：输出语言，优先级最高

[packagePaths]
default = "package.json"
cli = "packages/cli/package.json"
core = "packages/core/package.json"

[git]
autoCommit = true
push = false            # 本地提交但不推送，CI 里再推
tag = true
tagPrefix = "v"
changelog = true
commitMessage = "chore: bump version to {{newVersion}}"

[publish]
command = "pnpm publish --access public --no-git-checks"

[defaults]
releaseType = "patch"
```

**YAML（等价写法，字段名同样用 camelCase）**：

```yaml
language: zh   # 可选：输出语言，优先级最高
packagePaths:
  default: package.json
  cli: packages/cli/package.json
  core: packages/core/package.json
git:
  autoCommit: true
  push: false
  tag: true
  tagPrefix: v
  changelog: true
  commitMessage: "chore: bump version to {{newVersion}}"
publish:
  command: "pnpm publish --access public --no-git-checks"
defaults:
  releaseType: patch
```

> 想确认实际加载的是哪份配置、各字段最终值是什么？运行 `rbump --show-config` 直接打印合并后的结果。

---

## 8. 快速开始（三种模式 + 交互 + 预览）

下面所有例子都假设**当前终端已在你的项目根目录**（且是 git 仓库）。

### 8.1 单包 Node 项目（零配置）

项目根目录只有 `package.json`，无需任何配置文件：

```bash
rbump patch          # 1.2.3 -> 1.2.4，自动 commit + tag v1.2.4 + 更新 CHANGELOG
rbump minor          # 1.2.3 -> 1.3.0
rbump major          # 1.2.3 -> 2.0.0
```

只写版本、不推送远端（常用，避免误推）：

```bash
rbump patch --no-push
```

### 8.2 单包 Rust 项目

含 `Cargo.toml` 的目录需要加 `-r`（或 `--rust`）显式声明 Rust 模式；rbump 会用 `toml_edit` **保格式写回**版本号（注释、空行、排版都保留）：

```bash
rbump -r patch       # Cargo.toml 0.4.1 -> 0.4.2，tag 为 <包名>@0.4.2
rbump --rust minor
```

> Rust 模式下的 tag 命名不使用 `tagPrefix`，而是 `<package-name>@<version>`（如 `my-crate@0.4.2`），契合 crates.io 惯例。
>
> Rust 模式同样读取 `.rbump.config.*` 中的 `git` / `defaults` / `publish`（配置里的 `packagePaths` 由根 `Cargo.toml` 覆盖），因此 `rbump -r patch --show-config` 可用。

### 8.3 Monorepo（配置驱动）

根目录放好 `.rbump.config.toml`（见 7.3），然后：

```bash
rbump cli patch      # 只更新 cli 这个包
rbump all minor      # 批量把所有包升 minor，按声明顺序提交
rbump all            # 逐包交互式选择各自的升级类型
```

### 8.4 路径模式（直接指目录）

不想写配置文件、只想临时更新某个子项目：

```bash
rbump ./packages/my-pkg patch     # 更新该目录下的 package.json
rbump ./backend -r minor          # 更新该目录下的 Cargo.toml（-r 表 Rust）
```

### 8.5 交互模式

不传任何类型参数时，rbump 会以交互式菜单让你选升级类型（仅 TTY 环境；非交互环境会要求你显式传类型）：

```bash
rbump                 # 交互选择 default 包的版本类型
rbump all             # 逐包交互
```

### 8.6 Dry-run 预览（强烈建议首次 / CI 前先跑）

```bash
rbump all minor --dry-run     # 只打印将要做什么，不落盘、不提交、不推送
rbump -r patch -d             # Rust 模式预览
```

预览会列出每个包的旧版本、新版本、tag 名、是否生成 CHANGELOG，以及 commit/push/publish 开关。

---

## 9. 命令参考（全参数）

位置参数：

```
rbump [PACKAGE|PATH] [TYPE] [选项]
```

| 参数 | 说明 |
|---|---|
| `PACKAGE` | 配置里声明的包名（如 `cli`）、`all`、或项目目录路径（如 `./packages/x`） |
| `TYPE` | 版本升级类型，见第 10 节；也可作为唯一位置参数（如 `rbump patch`） |

选项（短参 / 长参）：

| 选项 | 说明 |
|---|---|
| `-d, --dry-run` | 预览模式，不落盘、不提交、不推送 |
| `-v, --verbose` | 详细输出 |
| `-n, --no-commit` | 禁用自动 git 提交 |
| `-p, --no-push` | 禁用自动推送 |
| `--no-tag` | 不打 tag |
| `--tag-prefix <PREFIX>` | 覆盖 default 包 tag 前缀（默认 `v`） |
| `--no-changelog` | 不生成/更新 CHANGELOG |
| `--custom <VERSION>` | 指定精确版本号（等同于 `as-is`，写死该版本） |
| `-u, --allow-uncommitted` | 容忍脏工作区继续操作 |
| `-P, --publish` | 更新后执行发布命令（见 `[publish].command`） |
| `-c, --show-config` | 打印当前合并后的配置并退出 |
| `-r, --rust` | Rust 项目模式，更新 `Cargo.toml` |
| `-l, -L, --lang <LANG>` | 输出语言 `zh` / `en`（`-l` 为 `-L` 的小写别名），详见第 7.2 节 |
| `-h, --help` | 显示帮助 |
| `--version` | 显示版本号 |

> 配置段里的字段名是 camelCase（如 `tagPrefix`、`autoCommit`），而 CLI 选项是 kebab-case（如 `--tag-prefix`、`--no-push`），二者不要混淆。

---

## 10. 版本升级类型详解（9 种）

预发布标识符统一为 **`beta`**（例如 `1.3.0-beta.0`）。

| 类型 | 规则 | 示例（当前 `1.2.3`） |
|---|---|---|
| `major` | 主版本 +1，低位清零，去预发布 | `2.0.0` |
| `minor` | 次版本 +1，patch 清零，去预发布 | `1.3.0` |
| `patch` | patch +1，去预发布 | `1.2.4` |
| `next` | 等同于 patch 递增 | `1.2.4` |
| `pre-patch` | 当前是预发布则预发布号 +1；否则 patch +1 并加 `-beta.0` | `1.2.3` → `1.2.4-beta.0`；`1.2.3-beta.0` → `1.2.3-beta.1` |
| `pre-minor` | 当前预发布且 minor 未变则预发布号 +1；否则 minor +1 加 `-beta.0` | `1.2.3` → `1.3.0-beta.0`；`1.3.0-beta.0` → `1.3.0-beta.1` |
| `pre-major` | 当前预发布且 major 未变则预发布号 +1；否则 major +1 加 `-beta.0` | `1.2.3` → `2.0.0-beta.0` |
| `as-is` | 保持当前版本（配合 `--custom` 写死指定版本） | 不变 / 写 `--custom 2.0.0` |
| `conventional` | 从上次 tag 以来的 commit subject 推断级别（`feat!`/`BREAKING` → major，`feat` → minor，`fix`/`perf` → patch，无可发布 commit 回退 patch），并生成分组 CHANGELOG | `1.2.3` → `1.3.0`（有 feat 时）；`1.2.3` → `1.2.4`（仅 fix 时） |

> 版本号解析较宽松：允许前导 `v`（`v1.2.3`）、允许缺省 patch 位（`1.2` 视为 `1.2.0`）。

---

## 11. 典型工作流

**A. 本地发版、暂不推远端**

```bash
rbump patch --no-push
# 检查 git log / tag / CHANGELOG 无误后：
git push && git push --tags
```

**B. 发布前先预览（CI / 新人最安全）**

```bash
rbump all minor --dry-run
```

**C. 指定精确版本（如回滚或对齐外部版本）**

```bash
rbump --custom 1.5.0
```

**D. Monorepo 逐包不同版本**

```bash
rbump all            # 交互式为每个包选 major/minor/patch
```

**E. 更新后顺带发布**

```bash
rbump cli patch --publish          # Node：执行 [publish].command
rbump -r patch -P                  # Rust：执行 cargo publish
```

---

## 12. 跨平台分发（可选）

rbump 本身是单一二进制，分发很简单：

- **预编译二进制**：在每台目标平台 `cargo build --release` 后，把 `target/release/rbump(.exe)` 复制过去即可，无需 Rust 工具链。
- **发布到 crates.io / 私有注册表**：`cargo publish`（注意这会发布 rbump 自身，与“用 rbump 发布你的项目”是两回事）。
- **多平台矩阵 + 自动产物**：可接入 [`cargo-dist`](https://github.com/axodotdev/cargo-dist)，一份配置产出 Linux/macOS/Windows × x64/arm64 的安装包与校验和。

---

## 13. 常见问题 / 排错

**Q1：`cargo build` 报 “linker `link.exe` not found”（Windows）**
没装 MSVC 链接器。装 Visual Studio Build Tools 并勾选“使用 C++ 的桌面开发”，或改用 GNU target（见 2.3）。

**Q2：`rbump: command not found`**
没装进 PATH。用 `cargo install --path .` 或检查 `~/.cargo/bin` 是否在 `PATH`；也可直接用绝对路径调用二进制。

**Q3：提示 “Cargo.toml 文件不存在” / “未找到 package.json”**
- Rust 项目忘了加 `-r`；或在非 Rust 项目目录跑了 `-r`。
- 路径模式指向的目录里没有对应清单文件。

**Q4：提示 “检测到未提交的 Git 更改” 并中止**
rbump 默认要求工作区干净（避免提交不一致状态）。两种处理：
- 先 `git add -A && git commit`；
- 或加 `-u / --allow-uncommitted` 显式忽略检查（仅在你确认安全时）；
- 非交互环境（CI / 脚本）若脏且未加 `-u`，会直接报错退出。

**Q5：配置没生效 / 用了默认配置**
- 文件名必须严格是 `.rbump.config.toml / .yaml / .yml`（注意前缀 `.rbump.`）。
- 确认运行 `rbump` 时的**当前目录**就是放配置文件的项目根目录。
- 用 `rbump --show-config` 确认加载到的配置文件与合并值。
- 用环境变量指定：`RBUMP_CONFIG=./path/to/.rbump.config.toml rbump ...`。

**Q6：YAML / TOML 字段名用 snake_case 没生效**
配置字段名采用 camelCase（`autoCommit`、`tagPrefix`、`commitMessage` 等），请按 7.2 / 7.3 的写法。

**Q7：CHANGELOG.md 没进提交（历史版本已知问题）**
早期版本 `git add -u` 会漏掉新生成的未跟踪 `CHANGELOG.md`。该问题已在 `0.1.1` 修复（改为 `git add -A`）。若你用的是更旧二进制，请重新构建。

**Q8：路径越界安全错误**
rbump 会校验清单文件路径不超出项目根目录，防止配置文件被篡改后写坏系统文件。检查 `packagePaths` 里的路径是否为项目内的相对路径。

---

## 14. 卸载

- 若用 `cargo install` 安装：`cargo uninstall rbump`。
- 若手动复制二进制：删除对应 `rbump` / `rbump.exe` 文件即可。
- 源码与编译产物：`rm -rf rbump`（连同 `target/`）。配置 `.rbump.config.*` 在你的项目里，按需保留或删除。

---

## 附：与原 TS 版工具的关键差异（速览）

| 项 | 原 TS 版 | rbump (Rust) |
|---|---|---|
| 运行时 | Node.js ≥ 18 + npm | 无（原生二进制） |
| 配置格式 | TS/JS/JSON/YAML/TOML | 仅 TOML / YAML |
| Cargo.toml 写回 | 正则替换 | `toml_edit`（保留注释与格式） |
| `rbump patch`（单位置类型参数） | 会被误判为包名 | 自动识别为类型，操作 default 包 |
| dry-run 脏工作区 | 阻断 | 仅警告（只读操作不落盘） |
| 发布依赖 | 需 Node 生态 | 仅系统 git + 显式发布命令 |
| 输出语言 | 仅中文 | 中英双语，按配置 / `--lang` / 系统语言自动切换（CHANGELOG 标题同步） |

更完整的行为规格、模块划分、测试与里程碑见 [DEVELOPMENT.md](./DEVELOPMENT.md)。
