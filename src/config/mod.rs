pub mod schema;

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::i18n::{self, tr};
use crate::types::Config;

/// 支持的配置文件候选名（按优先级）。仅 TOML / YAML，明确不支持 JS 生态配置格式。
pub const CONFIG_CANDIDATES: &[&str] = &[
    ".rbump.config.toml",
    ".rbump.config.yaml",
    ".rbump.config.yml",
];

/// 轻量预读配置文件的 `language` 字段，供 CLI 入口在渲染 help 前确定语言。
///
/// 与 `load_config` 共用同一套文件查找规则（`RBUMP_CONFIG` > 候选文件），
/// 但只反序列化 language 字段、不校验其他配置、任何错误都静默返回 `None`
/// ——这样配置文件即使有其他问题，也不影响 help 正常显示。
pub fn peek_language(root_dir: &Path) -> Option<crate::i18n::Lang> {
    #[derive(serde::Deserialize, Default)]
    #[serde(rename_all = "camelCase", default)]
    struct LangOnly {
        language: Option<String>,
    }

    let path = peek_config_path(root_dir)?;
    let content = fs::read_to_string(&path).ok()?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();
    let parsed: LangOnly = match ext {
        "toml" => toml::from_str(&content).ok()?,
        "yaml" | "yml" => serde_yaml::from_str(&content).ok()?,
        _ => return None,
    };
    parsed.language.and_then(|s| crate::i18n::Lang::parse(&s))
}

/// 按查找规则返回配置文件路径（不读内容、不校验）。
fn peek_config_path(root_dir: &Path) -> Option<PathBuf> {
    if let Ok(env_path) = std::env::var("RBUMP_CONFIG") {
        let p = PathBuf::from(&env_path);
        return Some(if p.is_absolute() { p } else { root_dir.join(p) });
    }
    CONFIG_CANDIDATES
        .iter()
        .map(|name| root_dir.join(name))
        .find(|p| p.is_file())
}

/// 加载配置：
/// 1. 若设置了 `RBUMP_CONFIG` 环境变量，优先加载该文件；
/// 2. 否则按 CONFIG_CANDIDATES 顺序在 root_dir 下查找；
/// 3. 均不存在时返回默认配置。
pub fn load_config(root_dir: &Path) -> Result<Config> {
    load_config_impl(root_dir, true)
}

/// 路径模式专用：包路径由 CLI 参数给出，配置中允许不写 packagePaths。
pub fn load_config_for_path_mode(root_dir: &Path) -> Result<Config> {
    load_config_impl(root_dir, false)
}

fn load_config_impl(root_dir: &Path, require_packages: bool) -> Result<Config> {
    // 1) 环境变量显式指定
    if let Ok(env_path) = std::env::var("RBUMP_CONFIG") {
        let p = PathBuf::from(&env_path);
        if !p.is_absolute() {
            return load_config_file(&root_dir.join(p), require_packages);
        }
        return load_config_file(&p, require_packages);
    }

    // 2) 按候选顺序查找
    for name in CONFIG_CANDIDATES {
        let p = root_dir.join(name);
        if p.is_file() {
            return load_config_file(&p, require_packages);
        }
    }

    // 3) 默认配置
    Ok(Config::base())
}

fn load_config_file(path: &Path, require_packages: bool) -> Result<Config> {
    let content = fs::read_to_string(path).with_context(
        || tr!(i18n::t().err_read_failed_short, "path" => path.display().to_string()),
    )?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();

    let mut config: Config = match ext {
        "toml" => toml::from_str(&content).with_context(
            || tr!(i18n::t().err_config_toml, "path" => path.display().to_string()),
        )?,
        "yaml" | "yml" => serde_yaml::from_str(&content).with_context(
            || tr!(i18n::t().err_config_yaml, "path" => path.display().to_string()),
        )?,
        other => {
            return Err(anyhow::anyhow!(
                "{}",
                tr!(i18n::t().err_config_format, "ext" => other)
            ))
        }
    };

    config.used_config_path = Some(path.to_path_buf());
    schema::validate_config_with(&config, require_packages)?;
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_toml() {
        let dir = std::env::temp_dir().join(format!("rbump-cfg-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join(".rbump.config.toml"),
            r#"
[packagePaths]
default = "package.json"
cli = "packages/cli/package.json"

[git]
tagPrefix = "v"
push = false
"#,
        )
        .unwrap();

        let config = load_config(&dir).unwrap();
        assert_eq!(config.package_paths.len(), 2);
        assert_eq!(
            config.package_paths.get("cli").unwrap(),
            "packages/cli/package.json"
        );
        assert!(!config.git.push());
        assert_eq!(config.git.tag_prefix(), "v");
        assert!(config.used_config_path.is_some());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_load_yaml() {
        let dir = std::env::temp_dir().join(format!("rbump-cfg-yaml-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join(".rbump.config.yaml"),
            "packagePaths:\n  default: package.json\ngit:\n  autoCommit: false\n",
        )
        .unwrap();

        let config = load_config(&dir).unwrap();
        assert_eq!(config.package_paths.len(), 1);
        assert!(!config.git.auto_commit());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_peek_language() {
        use crate::i18n::Lang;
        let dir = std::env::temp_dir().join(format!("rbump-cfg-lang-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();

        // TOML：language = "zh"，且带其他字段（应被忽略）
        fs::write(
            dir.join(".rbump.config.toml"),
            "language = \"zh\"\n[git]\npush = false\n",
        )
        .unwrap();
        assert_eq!(peek_language(&dir), Some(Lang::Zh));

        // 无效 language 值 → None
        fs::write(dir.join(".rbump.config.toml"), "language = \"fr\"\n").unwrap();
        assert_eq!(peek_language(&dir), None);

        // YAML 同样支持
        fs::remove_file(dir.join(".rbump.config.toml")).unwrap();
        fs::write(
            dir.join(".rbump.config.yaml"),
            "language: en\npackagePaths: {}\n",
        )
        .unwrap();
        assert_eq!(peek_language(&dir), Some(Lang::En));

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_peek_language_no_config_file() {
        // 完全无配置文件：预读应安全返回 None，不报错、不误判为某种语言。
        let dir = std::env::temp_dir().join(format!("rbump-cfg-absent-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(peek_language(&dir), None);
        // 默认配置的 language 也是 None（回落自动检测）
        assert!(load_config(&dir).unwrap().language.is_none());

        // 目录本身不存在时同样安全返回 None
        let missing = dir.join("no-such-dir");
        assert_eq!(peek_language(&missing), None);

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_default_config() {
        let dir = std::env::temp_dir().join(format!("rbump-cfg-none-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let config = load_config(&dir).unwrap();
        assert_eq!(config.package_paths.get("default").unwrap(), "package.json");
        assert!(config.used_config_path.is_none());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_load_defaults_only_for_path_mode() {
        let dir = std::env::temp_dir().join(format!("rbump-cfg-path-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join(".rbump.config.toml"),
            "[defaults]\ndryRun = true\n\n[git]\npush = false\n",
        )
        .unwrap();

        // 常规配置模式仍拒绝空 packagePaths
        assert!(load_config(&dir).is_err());
        // 路径模式允许
        let config = load_config_for_path_mode(&dir).unwrap();
        assert!(config.package_paths.is_empty());
        assert_eq!(config.defaults.dry_run, Some(true));
        assert!(!config.git.push());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_reject_js_config() {
        // JS 生态配置格式不被识别为有效配置来源
        let dir = std::env::temp_dir().join(format!("rbump-cfg-js-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(".rbump.config.ts"), "export default {}").unwrap();
        let config = load_config(&dir).unwrap();
        // .ts 不在候选列表 → 返回默认配置
        assert!(config.used_config_path.is_none());
        fs::remove_dir_all(&dir).ok();
    }
}
