use clap::Parser;

use crate::types::ReleaseType;

/// rbump — 企业级版本管理工具（独立 Rust 实现）
///
/// 支持单包和 monorepo 场景；配置仅支持 .rbump.config.toml / .yaml
#[derive(Debug, Parser)]
#[command(name = "rbump", version, disable_help_flag = false, after_help = HELP_FOOTER)]
pub struct Cli {
    /// 要更新的包名称、\"all\"（更新所有包）或项目目录路径
    #[arg(value_name = "PACKAGE|PATH")]
    pub package: Option<String>,

    /// 版本升级类型
    #[arg(value_enum)]
    pub r#type: Option<ReleaseType>,

    /// 试运行模式，只显示将要执行的操作
    #[arg(short = 'd', long)]
    pub dry_run: bool,

    /// 详细输出模式
    #[arg(short = 'v', long)]
    pub verbose: bool,

    /// 禁用自动 git 提交
    #[arg(short = 'n', long)]
    pub no_commit: bool,

    /// 禁用自动推送到远程仓库
    #[arg(short = 'p', long)]
    pub no_push: bool,

    /// 禁用打 tag
    #[arg(long)]
    pub no_tag: bool,

    /// tag 前缀（默认 v）
    #[arg(long, value_name = "PREFIX")]
    pub tag_prefix: Option<String>,

    /// 跳过 CHANGELOG 生成
    #[arg(long)]
    pub no_changelog: bool,

    /// 指定自定义版本号
    #[arg(long, value_name = "VERSION")]
    pub custom: Option<String>,

    /// 允许在有未提交更改的情况下继续操作
    #[arg(short = 'u', long)]
    pub allow_uncommitted: bool,

    /// 启用包发布功能（默认不发布）
    #[arg(short = 'P', long)]
    pub publish: bool,

    /// 显示当前加载的完整配置信息
    #[arg(short = 'c', long)]
    pub show_config: bool,

    /// 启用 Rust 项目模式，更新 Cargo.toml 中的版本号
    #[arg(short = 'r', long)]
    pub rust: bool,
}

impl Cli {
    /// 合并 CLI 与配置默认值后的有效选项
    pub fn effective_auto_commit(&self, config: &crate::types::Config) -> bool {
        !self.no_commit && config.git.auto_commit()
    }

    pub fn effective_push(&self, config: &crate::types::Config) -> bool {
        !self.no_push && config.git.push()
    }

    pub fn effective_tag(&self, config: &crate::types::Config) -> bool {
        !self.no_tag && config.git.tag()
    }

    pub fn effective_changelog(&self, config: &crate::types::Config) -> bool {
        !self.no_changelog && config.git.changelog()
    }

    pub fn effective_tag_prefix(&self, config: &crate::types::Config) -> String {
        self.tag_prefix
            .clone()
            .unwrap_or_else(|| config.git.tag_prefix().to_string())
    }
}

/// `--help` 末尾的用法示例，挂到 clap 的 after_help
pub const HELP_FOOTER: &str = r#"
示例:
  rbump components patch        # 将 components 包升级一个补丁版本
  rbump all minor               # 将所有包升级一个小版本
  rbump plugins major --dry-run # 试运行升级 plugins 包主版本
  rbump core patch --no-push    # 更新版本并提交到本地，但不推送
  rbump components patch --publish  # 更新版本并发布

  # 路径模式（直接指定项目目录）
  rbump ./packages/my-pkg       # 更新 ./packages/my-pkg 目录下的 package.json
  rbump ../other-project minor  # 更新上级目录的项目

  # Rust 项目模式（更新 Cargo.toml）
  rbump --rust patch            # 更新当前目录 Rust 项目的补丁版本
  rbump ./backend -r -d         # 试运行模式更新指定目录下的 Rust 项目

配置: 仅支持 .rbump.config.toml / .rbump.config.yaml（可用 RBUMP_CONFIG 显式指定）
"#;

pub fn print_help_footer() {
    crate::utils::logger::plain(HELP_FOOTER);
}

