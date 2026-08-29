use indexmap::IndexMap;
use std::collections::HashMap;
use std::fmt;

/// 版本升级类型（对齐原 ReleaseType）
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReleaseType {
    Major,
    Minor,
    Patch,
    Next,
    PrePatch,
    PreMinor,
    PreMajor,
    AsIs,
    Conventional,
}

impl ReleaseType {
    pub const ALL: &'static [ReleaseType] = &[
        ReleaseType::Major,
        ReleaseType::Minor,
        ReleaseType::Patch,
        ReleaseType::Next,
        ReleaseType::PrePatch,
        ReleaseType::PreMinor,
        ReleaseType::PreMajor,
        ReleaseType::AsIs,
        ReleaseType::Conventional,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            ReleaseType::Major => "major",
            ReleaseType::Minor => "minor",
            ReleaseType::Patch => "patch",
            ReleaseType::Next => "next",
            ReleaseType::PrePatch => "pre-patch",
            ReleaseType::PreMinor => "pre-minor",
            ReleaseType::PreMajor => "pre-major",
            ReleaseType::AsIs => "as-is",
            ReleaseType::Conventional => "conventional",
        }
    }
}

impl fmt::Display for ReleaseType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for ReleaseType {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        ReleaseType::ALL
            .iter()
            .find(|t| t.as_str() == s)
            .copied()
            .ok_or_else(|| anyhow::anyhow!("不支持的版本类型: {}（支持: major, minor, patch, pre-patch, pre-minor, pre-major, next, as-is, conventional）", s))
    }
}

/// 目标项目类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectType {
    Node,
    Rust,
}

/// 包信息（从 package.json / Cargo.toml 读取）
#[derive(Debug, Clone, Default)]
pub struct PackageInfo {
    pub name: String,
    pub version: String,
}

/// defaults 配置段
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DefaultsConfig {
    pub release_type: Option<ReleaseType>,
    pub dry_run: Option<bool>,
    pub verbose: Option<bool>,
    pub allow_uncommitted: Option<bool>,
    pub publish: Option<bool>,
}

/// git 配置段
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GitConfig {
    pub commit_message: Option<String>,
    pub auto_commit: Option<bool>,
    pub push: Option<bool>,
    pub tag: Option<bool>,
    pub tag_prefix: Option<String>,
    pub changelog: Option<bool>,
    pub commit_path: Option<String>,
}

impl GitConfig {
    pub fn commit_message(&self) -> &str {
        self.commit_message.as_deref().unwrap_or("chore: bump version to {{newVersion}}")
    }
    pub fn auto_commit(&self) -> bool {
        self.auto_commit.unwrap_or(true)
    }
    pub fn push(&self) -> bool {
        self.push.unwrap_or(true)
    }
    pub fn tag(&self) -> bool {
        self.tag.unwrap_or(true)
    }
    pub fn tag_prefix(&self) -> &str {
        self.tag_prefix.as_deref().unwrap_or("v")
    }
    pub fn changelog(&self) -> bool {
        self.changelog.unwrap_or(true)
    }
}

/// publish 配置段
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PublishConfig {
    pub command: Option<String>,
    pub skip_checks: Option<bool>,
}

impl PublishConfig {
    pub fn command(&self, project_type: ProjectType) -> &str {
        match &self.command {
            Some(c) => c,
            None => match project_type {
                ProjectType::Rust => "cargo publish",
                ProjectType::Node => "pnpm publish --access public --no-git-checks",
            },
        }
    }
    pub fn skip_checks(&self) -> bool {
        self.skip_checks.unwrap_or(true)
    }
}

/// 顶层配置（.rbump.config.toml / .rbump.config.yaml）
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    /// 保持配置文件中的声明顺序（与 JS 对象语义一致）
    pub package_paths: IndexMap<String, String>,
    #[serde(skip_deserializing)]
    pub used_config_path: Option<std::path::PathBuf>,
    pub defaults: DefaultsConfig,
    pub git: GitConfig,
    pub publish: PublishConfig,
}

impl Config {
    pub fn base() -> Self {
        let mut package_paths = IndexMap::new();
        package_paths.insert("default".to_string(), "package.json".to_string());
        Config {
            package_paths,
            used_config_path: None,
            defaults: DefaultsConfig::default(),
            git: GitConfig::default(),
            publish: PublishConfig::default(),
        }
    }
}

/// 单包预览信息
#[derive(Debug, Clone)]
pub struct PreviewPackage {
    pub name: String,
    pub old_version: String,
    pub new_version: String,
    pub tag_name: String,
    pub changelog_enabled: bool,
    pub is_default_package: bool,
}

#[derive(Debug, Clone)]
pub struct PreviewResult {
    pub packages: Vec<PreviewPackage>,
    pub auto_commit: bool,
    pub push: bool,
    pub publish: bool,
}

/// 更新结果
#[derive(Debug, Clone, Default)]
pub struct UpdateResult {
    pub success: bool,
    pub updated_packages: Vec<UpdatedPackage>,
    pub published_packages: Vec<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct UpdatedPackage {
    pub name: String,
    pub old_version: String,
    pub new_version: String,
    pub pkg_key: String,
}

/// 交互式逐包选择结果
#[derive(Debug, Clone)]
pub struct VersionSelection {
    pub r#type: ReleaseType,
    pub custom_version: Option<String>,
}

/// VersionManager / updateVersion 的选项
#[derive(Debug, Clone, Default)]
pub struct UpdateOptions {
    pub dry_run: bool,
    pub verbose: bool,
    pub custom_version: Option<String>,
    pub auto_commit: Option<bool>,
    pub push: Option<bool>,
    pub publish: bool,
    pub tag: Option<bool>,
    pub tag_prefix: Option<String>,
    pub changelog: Option<bool>,
    pub is_batch_mode: bool,
    pub package_version_selections: Option<HashMap<String, VersionSelection>>,
}
