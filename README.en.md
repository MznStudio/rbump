# rbump

[中文](README.md) | English

An enterprise-grade version bump tool for single-package and monorepo projects, covering both **Node (`package.json`)** and **Rust (`Cargo.toml`)** ecosystems.

**Pure Rust, zero Node dependency**: it does not rely on Node.js / npm / any JS runtime; configuration accepts only TOML / YAML; Git operations call the system `git` directly. The result is a single native binary that runs on Linux / macOS / Windows.

---

## Table of Contents

- [Features](#features)
- [Multilingual](#multilingual)
- [Installation](#installation)
- [Quick Start](#quick-start)
- [CLI Reference](#cli-reference)
- [Release Types](#release-types)
- [Configuration](#configuration)
- [Operation Modes](#operation-modes)
- [Git and CHANGELOG](#git-and-changelog)
- [Publishing](#publishing)
- [Typical Workflows](#typical-workflows)
- [FAQ](#faq)
- [Related Documents](#related-documents)

---

## ✨ Features

- **9 release types**: `major / minor / patch / next / pre-patch / pre-minor / pre-major / as-is / conventional`, with prerelease rules aligned to npm `semver` (including "prerelease graduation")
- **Dual ecosystems**: Node projects publish via pnpm/npm; Rust projects write back to `Cargo.toml` with `toml_edit` preserving format (comments and layout), with `cargo publish` support
- **Mixed monorepos**: when Node and Rust packages coexist in one repository, the ecosystem is auto-detected from each package's file path — no manual switching
- **Monorepo orchestration**: multi-package configuration, `all` batch updates, interactive per-package selection
- **Git integration**: automatic commit / tag / push, with duplicate tag detection (aborts before writing any file on conflict)
- **CHANGELOG generation**: parses conventional commits, groups with emoji, auto-detects existing keepachangelog / conventional formats and appends to them; commit links adapt automatically to GitHub / GitLab / Bitbucket / Gitee / Coding
- **Dry-run**: full preview of each package's version change, tag, CHANGELOG and Git/publish switches — nothing is written to disk
- **Terminal-friendly**: colored output and table previews on TTY; automatically degrades to plain text in CI / redirected output; `NO_COLOR` forces colors off
- **Multilingual**: Chinese / English bilingual — CLI arguments, `--help`, logs, error messages and CHANGELOG group titles all follow the selected language

---

## 🌐 Multilingual

rbump supports **Chinese (`zh`)** and **English (`en`)** output. The language is determined by the following priority (high → low):

| Priority | Method | Example |
|---|---|---|
| 1 | Top-level `language` in config file (highest) | Put `language = "zh"` in `.rbump.config.toml`; overrides all methods below (including `--help`) |
| 2 | CLI argument `--lang` / `-L` / `-l` | `rbump --lang en patch`, `rbump -l zh patch` (also supports `--lang=en`) |
| 3 | Environment variable `RBUMP_LANG` | `RBUMP_LANG=zh rbump patch` |
| 4 | Auto-detect: locale variables + system region | POSIX variables (`LC_ALL` / `LC_MESSAGES` / `LANG`) and system region — **any containing `zh` means Chinese**, otherwise English |
| 5 | Default | **English** when none of the above signals are present |

Notes:

- **Config-file `language` has the highest priority**: once specified in a project, neither `--lang` nor environment variables can override it — not even `--help`. Useful for pinning a language in environments where detection is unreliable (HarmonyOS, CI without locale variables); to change the language temporarily, edit the config file or comment out the field.
- The rule is "**non-Chinese means English**": during auto-detection, any Chinese signal selects Chinese, otherwise English.
- **Auto-detection also checks system-level language signals** (each platform has a reliable source):
  - Windows: `GetUserPreferredUILanguages` (system preferred languages)
  - macOS: `CFLocaleCopyPreferredLanguages` (system preferred languages)
  - Linux: `/etc/locale.conf` (systemd system configuration, independent of shell environment variables; reads `LANG` / `LC_ALL` / `LC_MESSAGES` / `LANGUAGE`)
  This matters because on Windows `LANG`/`LC_ALL` are often faked as `en_US` by Git Bash, and on Linux shell variables may differ from system configuration — so the program additionally reads system-level sources; a Chinese system displays Chinese even if the locale says English. To force a switch, use `--lang` or `RBUMP_LANG`.
- `C` / `POSIX` / empty values in locale variables are treated as "unspecified" and skipped, never misread as Chinese.
- `--lang` only affects output text, **not version numbers, tags, commit messages or other business content**.
- When used as a library (`VersionManager` etc.), the default is Chinese and environment variables are not read — language is decided centrally at the CLI entry point to avoid affecting upstream programs.
- Language also applies to `--help` examples, preview tables, logs, error messages and **CHANGELOG group titles** (e.g. `新增功能` ↔ `Features`). Historical content already written to CHANGELOG is never rewritten.

```bash
# Chinese output and help
rbump --lang zh --help

# Temporarily switch to Chinese via environment variable
RBUMP_LANG=zh rbump patch

# Auto-select by system locale (Chinese locale → Chinese, everything else → English)
rbump patch
```

---

## 📦 Installation

### Install from crates.io (easiest)

```bash
cargo install rbump
# Installs to ~/.cargo/bin (on Windows: %USERPROFILE%\.cargo\bin); ensure that directory is on PATH
```

> Requires the Rust toolchain, but no source checkout. To update to the latest version, use `cargo install rbump --force`.

### Build from source

Dependencies: Rust toolchain (stable, 1.75+ recommended, [rustup](https://rustup.rs)) and system `git`. **Node.js is not required, nor is a C/C++ compiler**.

```bash
git clone https://cnb.cool/mznjs/rust/rbump.git
cd rbump
cargo build --release
# Binary: target/release/rbump (rbump.exe on Windows)
```

### Add to PATH

```bash
cargo install --path .
# Afterwards `rbump` can be used from any directory
```

You can also copy `target/release/rbump(.exe)` directly to any directory already on `PATH`; running the binary itself does not require the Rust toolchain.

### Verify installation

```bash
rbump --version
rbump --help
```

> For platform-specific installation steps on a fresh machine (no Rust toolchain), see [docs/GETTING-STARTED.md](docs/GETTING-STARTED.md).

---

## 🚀 Quick Start

All commands below assume your terminal is at the project root, and that directory is a git repository.

### 1. Single-package Node project (zero config)

```bash
rbump patch              # 1.2.3 → 1.2.4, auto commit + tag v1.2.4 + update CHANGELOG
rbump minor              # 1.2.3 → 1.3.0
rbump major              # 1.2.3 → 2.0.0
rbump patch --no-push    # commit locally only, do not push to remote
```

With zero config, the default target is `package.json` in the current directory.

### 2. Single-package Rust project

For projects with a `Cargo.toml`, add `-r` (or `--rust`); the version is written back with format preserved via `toml_edit`:

```bash
rbump -r patch           # 0.4.1 → 0.4.2, tag is my-crate@0.4.2
rbump --rust minor
```

Rust mode also reads the `git` / `defaults` / `publish` settings from `.rbump.config.*` (`packagePaths` is overridden by the root `Cargo.toml`); `--show-config` works too.

### 3. Monorepo (config-driven)

Create `.rbump.config.toml` at the project root:

```toml
[packagePaths]
default = "package.json"
cli = "packages/cli/package.json"
core = "packages/core/package.json"

[git]
push = false             # commit locally, push later in CI
tagPrefix = "v"
```

```bash
rbump cli patch          # update only the cli package
rbump all minor          # batch-update all packages
rbump all                # interactively choose the bump type per package
rbump --show-config      # view the effective configuration
```

### 4. Path mode (no config, point directly to a directory)

```bash
rbump ./packages/my-pkg patch     # update package.json in that directory
rbump ./backend -r minor          # update Cargo.toml in that directory
```

### 5. Preview before applying

```bash
rbump all minor --dry-run
```

---

## 📖 CLI Reference

```
rbump [PACKAGE|PATH] [TYPE] [OPTIONS]
```

### Positional arguments

| Argument | Description |
|---|---|
| `PACKAGE` | A package name declared in `[packagePaths]`, `all` (all packages), or a project directory path |
| `TYPE` | Release type, see [Release Types](#release-types). When only a type is given (e.g. `rbump patch`), the `default` package is targeted |

### Options

| Option | Description |
|---|---|
| `-d, --dry-run` | Preview mode: show what would be done, without writing, committing or pushing |
| `-v, --verbose` | Verbose output |
| `-n, --no-commit` | Disable automatic git commit |
| `-p, --no-push` | Disable automatic push |
| `--no-tag` | Do not create a tag |
| `--tag-prefix <PREFIX>` | Override the tag prefix, default `v` |
| `--no-changelog` | Do not generate / update CHANGELOG |
| `--custom <VERSION>` | Write an exact version (ignores the release type) |
| `-u, --allow-uncommitted` | Allow proceeding with uncommitted changes |
| `-P, --publish` | Run the publish command after updating |
| `-c, --show-config` | Print the effective configuration and exit |
| `-r, --rust` | Rust project mode, operates on `Cargo.toml` |
| `-l, -L, --lang <LANG>` | Output language: `zh` (Chinese) / `en` (English), see [Multilingual](#multilingual) |
| `-h, --help` | Show help |
| `--version` | Show the version number |

> Configuration fields use **camelCase** (e.g. `tagPrefix`, `autoCommit`), while CLI options use **kebab-case** (e.g. `--tag-prefix`, `--no-push`) — mind the distinction.

---

## 🔢 Release Types

The prerelease identifier is uniformly **`beta`**. The "current version" column below uses `1.2.3` (a stable release) as an example:

| Type | Rule | Result |
|---|---|---|
| `major` | +1 to major, minor/patch zeroed, prerelease removed | `2.0.0` |
| `minor` | +1 to minor, patch zeroed, prerelease removed | `1.3.0` |
| `patch` | +1 to patch, prerelease removed | `1.2.4` |
| `next` | Same as `patch` | `1.2.4` |
| `pre-patch` | +1 to patch and append `-beta.0` | `1.2.4-beta.0` |
| `pre-minor` | +1 to minor, patch zeroed, append `-beta.0` | `1.3.0-beta.0` |
| `pre-major` | +1 to major, lower parts zeroed, append `-beta.0` | `2.0.0-beta.0` |
| `as-is` | Keep the current version unchanged (usually paired with `--custom`) | `1.2.3` |
| `conventional` | Infer the level from commit subjects since the last tag: `feat!` / `BREAKING` → major, `feat` → minor, `fix` / `perf` → patch, no releasable commit → patch fallback; also generates a grouped CHANGELOG | `1.3.0` (when a feat is present) |

### Prerelease "graduation" behavior

When the current version is already a prerelease, stable increments follow npm `semver` rules — **first "graduate" to the stable version with the same numbers, rather than blindly incrementing**:

| Current version | `patch` | `minor` | `major` |
|---|---|---|---|
| `1.0.0-beta.1` | `1.0.0` | `1.0.0` | `1.0.0` |
| `1.2.0-beta.1` | `1.2.0` | `1.2.0` | `2.0.0` |
| `1.2.3-beta.1` | `1.2.3` | `1.3.0` | `2.0.0` |

When already a prerelease: `pre-patch` increments the last numeric component (and resets the prerelease identifier to `beta.0` if it is not `beta`); `pre-minor` and `pre-major` advance directly to the next minor / major `beta.0`.

| Current version | `pre-patch` | `pre-minor` | `pre-major` |
|---|---|---|---|
| `1.2.3-beta.0` | `1.2.3-beta.1` | `1.3.0-beta.0` | `2.0.0-beta.0` |
| `1.3.0-beta.0` | `1.3.0-beta.1` | `1.4.0-beta.0` | `2.0.0-beta.0` |
| `1.0.0-rc.0` | `1.0.0-beta.0` | `1.1.0-beta.0` | `2.0.0-beta.0` |

> Version parsing is lenient: it tolerates a leading `v` (`v1.2.3`) and `=` (`=1.2.3`), and fills in a missing patch component (`1.2` is treated as `1.2.0`).

---

## ⚙️ Configuration

### Config file discovery

rbump recognizes exactly three filenames, taking the first one found by priority:

| Filename | Format |
|---|---|
| `.rbump.config.toml` | TOML (recommended) |
| `.rbump.config.yaml` | YAML |
| `.rbump.config.yml` | YAML |

1. If environment variable `RBUMP_CONFIG` is set, the file it points to is loaded first (relative paths resolve from the current directory);
2. Otherwise, the current working directory is searched in the order above;
3. If none is found, the built-in default configuration is used (only the `default` package `package.json`).

> JS-ecosystem config formats such as `.rbump.config.js / .ts / .json` are explicitly **not supported**. The `package.json` / `Cargo.toml` written in the config file are the **targets of operations**, not rbump's own configuration format.

### Configuration fields

The configuration consists of the top-level field `language` and four sections `[packagePaths]`, `[defaults]`, `[git]`, `[publish]`, all optional.

#### Top-level `language` — output language

| Field | Type | Default | Description |
|---|---|---|---|
| `language` | string | auto-detect | `"zh"` Chinese / `"en"` English (also accepts `zh-CN`, `en-US`, `中文`, `英文`, etc.) |

This is the **highest-priority** language setting: once specified in the config file, it overrides `--lang`, `RBUMP_LANG` and system locale auto-detection — including the language of `--help`. Useful for pinning a language in environments where detection is unreliable (e.g. HarmonyOS, CI without locale variables). Invalid values are ignored and fall back to the next setting. See [Multilingual](#multilingual).

#### `[packagePaths]` — declare the packages to manage

| Key | Meaning |
|---|---|
| `<package name>` | Package name → path to its manifest file, relative to the project root |

- The key `default` has special meaning: it represents the root main package.
- Paths must be relative and inside the project; rbump validates that they do not escape the project root.
- Declaration order is preserved, and `all` batch updates process packages in that order.
- `package.json` and `Cargo.toml` can be mixed in the same file; rbump determines the ecosystem from each package's path.

#### `[git]`

| Field | Type | Default | Description |
|---|---|---|---|
| `autoCommit` | bool | `true` | Automatically `git commit` after updating |
| `push` | bool | `true` | Automatically `git push` after committing |
| `tag` | bool | `true` | Whether to create a tag |
| `tagPrefix` | string | `"v"` | Tag prefix (see [Tag naming rules](#tag-naming-rules)) |
| `changelog` | bool | `true` | Whether to generate / update CHANGELOG |
| `commitMessage` | string | `"chore: bump version to {{newVersion}}"` | Commit message template; `{{newVersion}}` is substituted |
| `commitPath` | string | empty | Path appended to the repository URL when generating commit links; usually omit (auto-inferred) |

#### `[defaults]` — put common options in the config

| Field | Type | Default | Description |
|---|---|---|---|
| `releaseType` | string | `patch` | Default release type when none is given |
| `dryRun` | bool | `false` | Enable preview mode by default |
| `verbose` | bool | `false` | Verbose output by default |
| `allowUncommitted` | bool | `false` | Tolerate a dirty working tree by default |
| `publish` | bool | `false` | Publish by default |

#### `[publish]`

| Field | Type | Default | Description |
|---|---|---|---|
| `command` | string | Node: `pnpm publish --access public --no-git-checks`<br>Rust: `cargo publish` | Command executed when `-P/--publish` is passed |

### Configuration examples

**TOML:**

```toml
language = "zh"   # optional: output language, highest priority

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

**YAML (equivalent):**

```yaml
language: zh   # optional: output language, highest priority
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

> `rbump --show-config` prints the actually loaded config file path and all merged values — useful for checking whether your configuration took effect.

---

## 🧭 Operation Modes

| Mode | Trigger | Config source | `--show-config` |
|---|---|---|---|
| Config mode | `rbump cli patch`, `rbump all minor`, `rbump patch` | `.rbump.config.*` or `RBUMP_CONFIG` | ✅ effective |
| Node path mode | `rbump ./packages/x patch` | Loads git/defaults/publish from config; `packagePaths` overridden by the path argument | ✅ effective |
| Rust single-package mode | `rbump -r patch` | Loads git/defaults/publish from config; `packagePaths` overridden by root `Cargo.toml` | ✅ effective |
| Interactive batch | `rbump all` (no type, TTY environment) | Config mode + per-package type selection | — |

Notes:

- **Config mode** mainly targets Node monorepos, orchestrating multiple packages via `[packagePaths]`.
- **Rust single-package mode** reads `git` / `defaults` / `publish` from the config file; CLI arguments (`--no-commit` / `--no-push` / `--tag-prefix` etc.) take precedence; `packagePaths` is always determined by the root `Cargo.toml`.
- For **mixed repositories**, config mode is recommended: list both `package.json` and `Cargo.toml` in `[packagePaths]`, and rbump determines the ecosystem per package by path.
- In **non-interactive environments** (CI / scripts), `rbump all` must be given an explicit release type, otherwise it errors because interactive selection is required.

---

## 🔀 Git and CHANGELOG

### Tag naming rules

| Scenario | Tag format | Example |
|---|---|---|
| Node main package (`default`), default prefix `v` | `v{version}` | `v1.2.4` |
| Node subpackage | `{package name}@{version}` | `cli@1.2.4` |
| Rust package (including main package) | `{package name}@{version}` | `my-crate@0.4.2` |
| Custom prefix (`--tag-prefix` / `tagPrefix` ≠ `v`, Node packages only) | `{prefix}{version}` (Rust packages unaffected, still `{package name}@{version}`) | `rel1.2.4` |

Before tagging, rbump checks whether the tag already exists; on conflict it aborts before writing any file, avoiding the inconsistent state of "version changed but tag not created".

### Dirty working tree

- By default a clean working tree is required, to avoid committing in an inconsistent state.
- `--dry-run` only warns and does not block (read-only operations write nothing).
- In interactive environments it asks whether to continue; in non-interactive environments (CI / scripts) it errors and exits.
- When it is safe, add `-u, --allow-uncommitted` to skip the check.

### CHANGELOG

- When enabled (default), `CHANGELOG.md` is generated / appended automatically.
- Conventional commits (`feat:` / `fix:` etc.) are parsed and grouped by type with emoji.
- Existing formats (keepachangelog / conventional) are auto-detected and appended at the right position.
- Commit links are inferred from `git remote`, supporting GitHub, GitLab, Bitbucket, Gitee and Coding.

---

## 📤 Publishing

When `-P, --publish` is passed, rbump runs `[publish].command` per package after the version update (when not configured, the ecosystem default is used: Node `pnpm publish --access public --no-git-checks`, Rust `cargo publish`).

```bash
rbump cli patch --publish       # publish a Node package
rbump -r patch -P               # publish a Rust package
```

- Publish commands go through a security allowlist; invalid commands are rejected before any file is written.
- Preview with `--dry-run` before publishing to confirm the version and tag are correct.
- Publishing to crates.io requires `CARGO_REGISTRY_TOKEN` to be configured locally or a prior `cargo login`.

---

## 💡 Typical Workflows

**A. Release locally, do not push yet**

```bash
rbump patch --no-push
# After checking git log / tag / CHANGELOG are correct:
git push && git push --tags
```

**B. Preview before releasing (safest for CI / newcomers)**

```bash
rbump all minor --dry-run
```

**C. Specify an exact version**

```bash
rbump --custom 1.5.0
```

**D. Different versions per package in a monorepo**

```bash
rbump all            # interactively choose major / minor / patch for each package
```

**E. Update and publish**

```bash
rbump cli patch --publish
```

**F. Check whether configuration took effect**

```bash
rbump --show-config
```

---

## ❓ FAQ

**Q: Error "Cargo.toml does not exist" / "package.json not found"**
You forgot `-r` for a Rust project, or the directory pointed to by path mode has no corresponding manifest file.

**Q: Error "uncommitted Git changes detected" and abort**
Commit the existing changes first; add `-u / --allow-uncommitted` when it is safe. Under dry-run it only warns.

**Q: Config not taking effect / default config used**
The filename must be exactly `.rbump.config.toml / .yaml / .yml`, located in the directory where you run `rbump`. Check the actually loaded result with `rbump --show-config`; you can also specify it explicitly with `RBUMP_CONFIG=./path/to/config.toml rbump ...`. Rust single-package mode (`-r`) reads the config file too.

**Q: YAML / TOML field names not taking effect**
Config fields uniformly use camelCase (`autoCommit`, `tagPrefix`, `commitMessage`), CLI options use kebab-case (`--no-push`, `--tag-prefix`).

**Q: `rbump all` errors with "no release type specified" in CI**
Non-interactive environments must pass an explicit type, e.g. `rbump all patch`.

**Q: Path traversal safety error**
Paths in `[packagePaths]` must be relative and inside the project; rbump validates that manifest files do not escape the project root.

**Q: `--show-config` has no effect in Rust mode**
Rust single-package mode supports `rbump -r patch --show-config`: it prints the merged configuration and exits without updating versions. If there is still no output, confirm the running directory matches the config file location.

---

## 📚 Related Documents

- [docs/GETTING-STARTED.md](docs/GETTING-STARTED.md) — install from scratch on a fresh environment, full field reference and troubleshooting
- [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) — project structure, behavior specification and development notes

---

## License

[MIT](LICENSE)
