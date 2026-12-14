# rbump 重写开发文档

> 目标项目：`D:\WorkspaceProject\cnb\mznjs\rbump`（新建，纯 Rust）
> 对齐基准：`D:\WorkspaceProject\cnb\mznjs\mbump`（@mznjs/mbump v2.3.8，TypeScript）
> 文档状态：待评审 → 确认后进入编码

---

## 1. 背景与目标

原版是版本管理 CLI（版本递增、Git commit/tag/push、CHANGELOG 生成、双生态发布）。本重写目标：

1. **纯 Rust 实现**：不依赖 Node.js 运行时、npm 生态、任何 JS 运行时（无 tsx/node 火焰图依赖）；
2. **配置只支持 TOML / YAML**：`.rbump.config.toml` / `.rbump.config.yaml(.yml)`，由 Rust 原生解析；
3. **功能与原工具对齐**：以原 vitest 测试行为为验收基线；
4. **可移植**：无 Node 的系统上 `cargo build --release` 即可编译运行。

### 1.1 明确跳过项（Non-Goals）

| 跳过项 | 原因 |
|---|---|
| `.ts/.js/.mjsx/.json` 等配置文件 | JS 生态特有，TOML/YAML 覆盖 |
| package.json / .eslintrc.js 等作为 **rbump 自身配置** | 属 JS 特有配置格式，一律不读 |
| tsx / inquirer / ora / consola 等 npm 依赖链 | 纯 Rust 替代 |
| NODE_NO_WARNINGS、npm 生命周期钩子 | Node 专属行为 |

> **注意**：`package.json` 与 `Cargo.toml` 作为**被操作对象**（目标项目的版本文件）仍然读写，这是工具核心功能，不属于"rbump 自身配置格式"。

## 2. 技术选型

| 领域 | crate | 版本策略 | 替代的原依赖 |
|---|---|---|---|
| CLI 参数解析 | `clap`（derive） | 4.x | 手写 parser.ts |
| 交互选择 | `dialoguer` | 0.11 | inquirer |
| JSON 读写 | `serde` + `serde_json` | 1.x | JSON.parse/stringify |
| YAML 解析 | `serde_yaml` | 0.9 | 自写 yaml parser |
| TOML 解析 | `toml` | 0.8 | toml npm 包 |
| **Cargo.toml 格式保留写回** | `toml_edit` | 0.22 | 正则替换（更稳） |
| semver | `semver` | 1.x（自实现 inc 逻辑） | npm semver |
| 错误处理 | `anyhow` + `thiserror` | — | Error throw |
| 日期 | `chrono` | 0.4 | new Date() |

**Git 一律 `std::process::Command` 外调 git CLI**（与原实现一致，不引入 git2，避免 libgit2 跨平台编译负担）。

无任何 JS 运行时依赖；编译产物为单平台原生二进制。

## 3. 架构与模块划分

```
rbump/
├── Cargo.toml
├── README.md                  # 安装/使用/构建说明（中文，默认）
├── README.en.md               # 英文版 README（与中文互链）
├── docs/
│   └── DEVELOPMENT.md         # 本文档
├── src/
│   ├── main.rs                # 入口：模式分发（config / path / rust）
│   ├── i18n/
│   │   ├── mod.rs             # 语言检测链、全局状态、tr! 模板宏
│   │   └── messages.rs        # 中英消息表（宏并排定义，单一数据源）
│   ├── cli/
│   │   ├── mod.rs
│   │   ├── args.rs            # clap 定义 + help 文本（对齐原 showHelp）
│   │   ├── interactive.rs     # dialoguer 版本类型选择（对齐 interactive.ts）
│   │   └── errors.rs          # 友好错误映射（对齐 getFriendlyErrorMessage）
│   ├── config/
│   │   ├── mod.rs             # 查找→解析(toml/yaml)→合并默认值→缓存
│   │   └── schema.rs          # Config 结构 + 默认值 + 校验（对齐 schema.ts）
│   ├── core/
│   │   ├── mod.rs
│   │   ├── version.rs         # VersionManager：预览/更新/发布/提交编排
│   │   ├── git.rs             # GitManager：全部 Command 外调
│   │   ├── changelog.rs       # ChangelogManager：分组/格式检测/插入
│   │   └── provider.rs        # trait VersionProvider + Node/Rust 两实现
│   ├── types.rs               # ReleaseType、PackageInfo、Config 等
│   └── utils/
│       ├── mod.rs
│       ├── semver.rs          # inc/is_prerelease/loose 解析（v 前缀容忍）
│       ├── security.rs        # 路径越界校验 + 发布命令白名单
│       ├── path.rs            # path-like 判定（./ ../ 绝对路径）
│       └── logger.rs          # 分级日志 + 简单 spinner/emoji 输出
└── tests/
    ├── semver_test.rs         # 版本计算全表（对齐 version.test.ts）
    ├── config_test.rs         # toml/yaml 解析与默认值合并
    ├── changelog_test.rs      # 格式检测/分组/插入（对齐原行为）
    └── integration_test.rs    # 临时 git 仓库端到端（对齐 integration/git.test）
```

### 3.1 关键设计决策

1. **`trait VersionProvider`**：`type/get_package_info/update_version/default_tag_format` 四方法，Node 与 Rust 两实现——与原 `IVersionProvider` 一一对应，未来扩展 Go.mod 等只加实现不改核心。
2. **Cargo.toml 用 `toml_edit` 写回**：保留注释/空行/格式（原实现为正则替换，Rust 版借机加固，行为兼容：只改 `[package] version`）。
3. **package.json 写回用 `serde_json::to_string_pretty`（2 空格）**：与原 `JSON.stringify(parsed, null, 2)` 一致。
4. **日志前缀 `[rbump]` 风格 + emoji**，`--verbose` 开 debug 级；用户可见文案全部走 i18n 消息表，中英双语随语言切换。
5. **同步实现**：全流程串行，无需 tokio/async——减少依赖与复杂度。
6. **语言在 CLI 入口统一决策**：库层不读环境变量、默认中文，直接调用 `VersionManager` 等的上游行为保持向后兼容；`--lang` / 配置文件 `language` / `RBUMP_LANG` / 系统检测只在 `parse_cli()` 汇合后注入全局状态。

## 4. 配置文件规范

### 4.1 查找顺序（`load_config(root_dir)`）

1. `.rbump.config.toml`
2. `.rbump.config.yaml`
3. `.rbump.config.yml`
4. 均不存在 → 使用默认配置（`packagePaths.default = "package.json"`）

**不再查找** `.ts/.js/.mjsx/.json/.zbump*`（原版 JSON 配置、.zbump 配置 等一律忽略）。

### 4.2 Schema（字段与默认值，对齐 schema.ts）

| 字段 | 类型 | 默认值 | 说明 |
|---|---|---|---|
| `language` | string? | 自动检测 | 顶层字段：`zh` 中文 / `en` 英文，优先级最高（含 `--help`）；非法值忽略 |
| `packagePaths` | `map<string,string>` | `{default:"package.json"}` | 包名 → 版本文件路径 |
| `defaults.releaseType` | enum | `patch` | 默认升级类型 |
| `defaults.dryRun` | bool | false | |
| `defaults.verbose` | bool | false | |
| `defaults.allowUncommitted` | bool | false | |
| `defaults.publish` | bool | false | |
| `git.commitMessage` | string | `chore: bump version to {{newVersion}}` | 支持 `{{newVersion}}` 占位 |
| `git.autoCommit` | bool | true | |
| `git.push` | bool | true | |
| `git.tag` | bool | true | |
| `git.tagPrefix` | string | `v` | |
| `git.changelog` | bool | true | |
| `git.commitPath` | string? | 无（自动按 host 推断） | commit 链接路径前缀 |
| `publish.command` | string | `cargo publish`（rust 项目）/ `pnpm publish --access public --no-git-checks` | |

### 4.3 示例

`.rbump.config.toml`：

```toml
language = "zh"   # 可选：输出语言，优先级最高

[packagePaths]
default = "package.json"
components = "packages/components/package.json"
cli = "packages/cli/package.json"

[defaults]
releaseType = "patch"
dryRun = false

[git]
commitMessage = "chore: bump version to {{newVersion}}"
autoCommit = true
push = true
tag = true
tagPrefix = "v"
changelog = true

[publish]
command = "pnpm publish --access public --no-git-checks"
```

`.rbump.config.yaml`（等价）：

```yaml
language: zh   # 可选：输出语言，优先级最高
packagePaths:
  default: package.json
  components: packages/components/package.json
defaults:
  releaseType: patch
git:
  autoCommit: true
  push: true
  tagPrefix: v
publish:
  command: pnpm publish --access public --no-git-checks
```

## 5. CLI 规范（对齐原 showHelp / parseArgs）

```
rbump [package|path] [type] [options]
```

| 选项 | 短参 | 说明 |
|---|---|---|
| `--dry-run` | `-d` | 预览不落盘 |
| `--verbose` | `-v` | debug 日志 |
| `--no-commit` | `-n` | 禁用自动提交 |
| `--no-push` | `-p` | 禁用推送 |
| `--no-tag` | — | 禁用打 tag |
| `--tag-prefix <s>` | — | tag 前缀（默认 `v`） |
| `--allow-uncommitted` | `-u` | 容忍脏工作区 |
| `--publish` / `-P` | — | 更新后发布 |
| `--no-changelog` | — | 跳过 CHANGELOG |
| `--custom <ver>` | — | 指定版本号 |
| `--show-config` / `-c` | — | 打印当前合并后配置 |
| `--rust` / `-r` | — | Rust 项目模式（操作 Cargo.toml） |
| `--lang <LANG>` / `-l` / `-L` | `-l`、`-L` | 输出语言 `zh` / `en`（`-l` 为 `-L` 的可见别名） |
| `--version` / `-V`、`--help` / `-h` | — | 版本 / 帮助 |

语言按以下优先级确定（高 → 低）：配置文件顶层 `language` > `--lang` > `RBUMP_LANG` > 系统信号（POSIX locale 变量 + 系统区域 + Linux `/etc/locale.conf`，任一含 `zh` 即中文）> 默认英文。细节见 `src/i18n/mod.rs` 的 `detect_with()`。

`type` 枚举：`major, minor, patch, pre-patch, pre-minor, pre-major, next, as-is, conventional`。

### 5.1 三种运行模式（与原 main() 流程一致）

1. **rust 模式**（`--rust` 或目标路径下有 `Cargo.toml` 且 `-r`）：按目标目录加载 `.rbump.config.*` 的 git/defaults/publish，`packagePaths` 由 `<root>/Cargo.toml` 覆盖为单包后走 RustVersionProvider；无 type 时交互选择；发布命令固定 `cargo publish`；`--show-config` 在脏检查前打印合并配置并退出。
2. **path 模式**（首个位置参数是路径）：`resolve(cwd, path)` 下找 `package.json`（或配合 `-r` 找 `Cargo.toml`），以包名构造单包配置。
3. **config 模式**（默认）：加载 `.rbump.config.*`；未指定包名时——有 `default` 用 `default`，仅一个包用该包，多包报错列出可选名；`all` 或无 type 时进入交互/批量流程（逐包选择、进度条）。

### 5.2 脏工作区处理

有未提交更改且未 `-u`：交互确认（dry-run 提示"不会实际提交"，默认继续=是）；非交互场景（stdin 非 TTY）默认中止，退出码 1。

## 6. 核心逻辑规格

### 6.1 版本计算（对齐 calculateNewVersion，Rust 自实现 inc）

| type | 规则 |
|---|---|
| major/minor/patch | 对应位 +1，低位清零，清除 prerelease/build |
| next | 等价 patch |
| pre-patch | 已是预发布 → `prerelease` 自增（ident `beta`）；否则 → `prepatch beta`（patch+1, pre=[beta,0]） |
| pre-minor | 已是预发布 → 先算 `preminor beta`，若 minor 位确实变大则取之，否则 `prerelease` 自增；否则 → `preminor beta` |
| pre-major | 同上，major 位 |
| as-is | 原样返回 |
| conventional | 读 `get_commits_since_last_tag()` 的 subject → `infer_release_type`：`!:` / `BREAKING` 开头 → major，`feat` → minor，`fix` / `perf` → patch，其余忽略；无命中回退 patch。菜单预览与正式计算共用 `conventional_version()` |

**与 npm semver 的兼容细节**：
- 宽松解析：容忍前导 `v`、`=`、` x`（`1.2` 视为 `1.2.0`）——解析失败才报"无效版本";
- `prerelease` 自增规则：pre 段最后一个标识符是数字则 +1，否则追加 `.0`（如 `beta` → `beta.0`）；
- 比较遵循 semver 规范，`semver` crate 原生满足。

### 6.2 更新流水线（对齐 updateVersion）

```
解析目标包 → 读当前版本 → 算新版本（或 --custom 校验）
→ checkVersionExists（git rev-parse --verify tag）重复则报 "版本 X 已存在"
→ dry-run ? 打印预览 : 写入版本文件
→ changelog（仅 default 包或非批量模式）：getCommitsSinceLastTag → updateChangelog
→ publish（--publish）：cwd=包目录执行白名单命令
→ autoCommit：git add -u → commit（占位符替换）→ tag -a → push --tags
   （default 包走 commitAndPush；子包 tag 失败仅 warn，push 失败仅 warn）
```

**tag 命名**：default 包 `v{ver}`（或自定义前缀）；子包 `{name}@{ver}`；rust 项目恒 `{name}@{ver}`。

### 6.3 GitManager（全部 Command 外调，对齐 GitManager.ts）

`status --porcelain`、`describe --tags --abbrev=0`、`rev-parse --abbrev-ref HEAD`、`config branch.<b>.remote` → 回退 `remote`（优先 origin）、`remote get-url` → git@/https/git:// 归一化为 https 并去 `.git`、commit 链接 host 推断（github `/commit/`、gitlab `/-/commit/`、bitbucket `/commits/`、gitee `/commit/`、coding `/commit/`、其余 `/-/commit/`）、`log <tag>..HEAD --format=COMMIT_START%n%H%n%s --name-only`（无 tag 取最近 50 条）、`add/commit/tag -a/push [--tags]`、`config --local core.autocrlf false`。

### 6.4 ChangelogManager（对齐 ChangelogManager.ts）

- 格式检测：`## [x.y.z]` → keepachangelog；`# Changelog` 或 `## x.y` → conventional；否则 unknown（新建时写 `# Changelog` 头）；
- commit 解析：`^(\w+)(\(...\))?` → type/scope；scope 为空时按文件首级目录推断（src/lib→core, dist→build, docs→docs, test/tests/__tests__→tests, examples→examples, .github→ci, scripts→scripts，否则目录名）；
- emoji/type 映射：feat🚀 fix🩹 perf🔥 refactor♻️ docs📝 style💄 chore🔧 build📦 ci👷 test✅ revert⏪ breaking💥；短标签与分组标题走 i18n 消息表（中文：新增/修复/…、新增功能/修复 Bug/…；英文：Added/Fixed/…、Features/Bug Fixes/…），**写入 CHANGELOG 的标题跟随当前语言**；组排序按 TYPE_ORDER；
- 行格式：`- [short7](url) 本地化标签(scope): message-without-type (files…)`；
- 标题：keepachangelog `## [ver] - YYYY-MM-DD`；conventional `## {name} v{ver} (date)`；插入位置：优先第一个版本条目标题（`^## \[ver\]` 或 `^## ver`）之前；无版本条目但有主标题（`^# `）时插到主标题首行之后；都没有则追加末尾（保留 `# Changelog` 主标题在文件开头）。

### 6.5 安全（对齐 security.ts）

- `validate_path`：配置中的包路径 resolve 后必须位于 root_dir 内，否则报"不安全的文件路径"；
- `validate_command`：发布命令仅允许 `pnpm publish / npm publish / cargo publish` 开头的白名单模式，拒绝管道/分号/反引号等注入字符。

## 7. 错误处理与退出码

| 场景 | 退出码 |
|---|---|
| 成功（含 dry-run） | 0 |
| 用户取消（交互确认选择否） | 0 |
| 参数/配置错误、路径不存在、版本已存在、git 失败等 | 1 |
| 批量更新部分包失败（交互批量；已成功的包仍会统一提交） | 1 |

复用原"友好错误提示"映射表（版本已存在→建议 `git tag -d`、E401→`npm login`、冲突→解决后重试…），message/solution 走 i18n 消息表中英双语输出。错误分类不再依赖展示文案的子串匹配，而是 `classify()` 对中英文关键字双向识别（Kind enum），`extract_version()` 用 semver 数字扫描兼容中英文错误文本。

## 8. 测试计划

| 测试 | 对齐原测试 | 内容 |
|---|---|---|
| `semver_test` | version.test.ts | 全 type 计算表、预发布边界（`0.0.22-beta.0` → pre-patch → `0.0.22-beta.1`）、loose 解析 |
| `config_test` | — | toml/yaml 解析、缺省合并、非法配置报错 |
| `changelog_test` | — | 三种格式检测、分组排序、插入位置 |
| `integration_test` | git/integration.test.ts | tempdir 建真实 git 仓库：init → commits → bump → 断言文件内容/commit/tag/CHANGELOG |
| `security_test` | security.test.ts | 路径越界、命令注入拒绝 |

验收标准：原 5 组 vitest 行为在 Rust 测试中有等价断言。

## 9. 构建与发布

```bash
# 依赖：仅 Rust 工具链（rustup, edition 2021）+ 系统 git
cargo build --release          # 产物 target/release/rbump(.exe)
cargo test                     # 单元 + 集成测试
cargo clippy -- -D warnings
```

- 无 Node/npm 步骤；CI（CNB）改为 `rust:cargoverse` 镜像或安装 rustup 后直接 `cargo build --release`；
- 跨平台发布（后续可选）：cargo-dist 或 GitHub Actions matrix（x86_64/aarch64 × linux/mac/windows）出二进制附件。

## 10. 开发里程碑

| 阶段 | 内容 | 验收 |
|---|---|---|
| M1 | 骨架 + types + semver utils + config(toml/yaml) + 单测 | cargo test 绿 |
| M2 | git.rs + provider.rs + version.rs + CLI 三模式 | 集成测试绿，单包/monorepo 可用 |
| M3 | changelog.rs + interactive + 发布 + 友好错误 | dry-run/交互/批量全流程可用 |
| M4 | 测试补齐 + README + 跨平台构建 | 与原工具行为对照清单全通过 |

## 11. 决策点确认记录（2026-08-29）

1. **二进制名**：✅ 已确认 `rbump`（crate 名 `rbump`，避免与现有 npm 版工具重名）；
2. **RBUMP_CONFIG 环境变量**：✅ 已实现，显式指定配置路径优先于候选查找；
3. **rust 模式发布命令**：维持原行为，固定 `cargo publish`。

### 实现中的行为修正（优于原 TS 版）

- **智能位置参数解析**：`rbump patch`（单位置参数为合法版本类型且未指定包名）自动识别为类型、操作 default 包——原 TS 版会误判为包名报错（与 README 承诺不符）；
- **dry-run 脏工作区**：dry-run 只读不落盘，脏工作区仅警告不阻断——原版会阻断；
- **packagePaths 顺序**：使用 `IndexMap` 保留配置声明顺序（对齐 JS 对象语义），保证 `all` 批量更新时 default 包先处理；
- **git 失败可见化**：原 TS 版 `spawnSync` 非零退出被静默吞掉，Rust 版对 add/commit/tag/push 检查退出码：失败写入 `result.error`、CLI 退出码为 1（"nothing to commit" 仍视为成功）；子包 commit 失败不再误报成功，也不会继续打 tag/push。
