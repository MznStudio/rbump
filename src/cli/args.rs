use clap::{Command, CommandFactory, FromArgMatches, Parser};

use crate::i18n::{self, Lang};
use crate::types::ReleaseType;

/// rbump — 企业级版本管理工具（独立 Rust 实现）
///
/// 支持单包和 monorepo 场景；配置仅支持 .rbump.config.toml / .yaml
#[derive(Debug, Parser)]
#[command(name = "rbump", version)]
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

    /// 输出语言：zh（中文）/ en（English）
    #[arg(short = 'L', long, value_name = "LANG")]
    pub lang: Option<String>,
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

/// 构造带本地化 help 的 clap Command。
///
/// clap derive 的 doc comment 是静态中文，无法满足运行时切换语言，
/// 因此在解析前按当前语言重写 about / after_help / 各参数 help。
pub fn localized_command() -> Command {
    let m = i18n::t();
    let mut cmd = Cli::command();
    cmd = cmd
        .about(m.cli_about)
        .long_about(m.cli_about)
        .after_help(m.cli_after_help);

    for (id, help) in [
        ("package", m.help_package),
        ("type", m.help_type),
        ("dry_run", m.help_dry_run),
        ("verbose", m.help_verbose),
        ("no_commit", m.help_no_commit),
        ("no_push", m.help_no_push),
        ("no_tag", m.help_no_tag),
        ("tag_prefix", m.help_tag_prefix),
        ("no_changelog", m.help_no_changelog),
        ("custom", m.help_custom),
        ("allow_uncommitted", m.help_allow_uncommitted),
        ("publish", m.help_publish),
        ("show_config", m.help_show_config),
        ("rust", m.help_rust),
        ("lang", m.help_lang),
    ] {
        cmd = cmd.mut_arg(id, |a| a.help(help).long_help(None));
    }
    // `--lang` 同时支持 -L（原）与 -l（小写）：derive 属性不支持别名，
    // 用 visible_short_alias 让两个短参数都生效且都显示在 help 中。
    cmd = cmd.mut_arg("lang", |a| a.visible_short_alias('l'));
    cmd
}

/// 从原始命令行中预扫描 `--lang` / `-L` / `-l`，以便在解析（及生成 help）之前确定语言。
fn pre_scan_lang() -> Option<Lang> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if let Some(v) = arg.strip_prefix("--lang=") {
            if let Some(l) = Lang::parse(v) {
                return Some(l);
            }
        } else if arg == "--lang" || arg == "-L" || arg == "-l" {
            if let Some(v) = args.get(i + 1) {
                if let Some(l) = Lang::parse(v) {
                    return Some(l);
                }
            }
        }
        i += 1;
    }
    None
}

/// 解析 CLI：先确定语言，再生成对应语言的 help 并解析。
pub fn parse_cli() -> Cli {
    // 预读配置文件的 language（优先级最高），再预扫描 --lang，
    // 一起交给 detect 统一处理（含 RBUMP_LANG / locale 回退），使 help 也跟随配置语言。
    let config_lang = std::env::current_dir()
        .ok()
        .and_then(|cwd| crate::config::peek_language(&cwd));
    let pre = pre_scan_lang();
    i18n::set_lang(i18n::detect(config_lang, pre));
    let matches = localized_command().get_matches();
    Cli::from_arg_matches(&matches).expect("clap matches should parse into Cli")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_localized_command_has_lang_arg() {
        let cmd = localized_command();
        assert!(cmd.get_arguments().any(|a| a.get_id() == "lang"));
    }

    #[test]
    fn test_lang_short_aliases_both_parse() {
        // -L（原）与 -l（小写别名）都应解析到同一个 lang 参数
        for short in ["-L", "-l"] {
            let matches = localized_command()
                .try_get_matches_from(["rbump", short, "en", "patch"])
                .unwrap_or_else(|e| panic!("{short} should parse: {e}"));
            assert_eq!(matches.get_one::<String>("lang").unwrap(), "en");
            assert_eq!(matches.get_one::<String>("package").unwrap(), "patch");
        }
        // help 中两个短参数都应可见
        let cmd = localized_command();
        let lang = cmd.get_arguments().find(|a| a.get_id() == "lang").unwrap();
        assert!(lang
            .get_visible_short_aliases()
            .is_some_and(|v| v.contains(&'l')));
    }
}
