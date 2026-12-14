//! 国际化（i18n）支持：中文 / 英文。
//!
//! CLI 语言优先级（高 → 低）：
//! 1. 配置文件顶层 `language = "zh" | "en"`（项目级显式设置，优先级最高）
//! 2. `--lang <zh|en>` 命令行参数（CLI 入口解析参数后调用 `set_lang`）
//! 3. `RBUMP_LANG` 环境变量
//! 4. 自动检测：POSIX locale 变量（`LC_ALL` / `LC_MESSAGES` / `LANG`）、系统区域语言
//!    （`sys-locale`）与 Linux `/etc/locale.conf` **都算中文信号**，
//!    任一含 `zh` → 中文，否则英文。`C` / `POSIX` / 空值视为未指定并跳过。
//! 5. 无任何信号时回落英文
//!
//! 自动检测同时看系统级来源，是因为 shell 的 `LANG`/`LC_ALL` 常不可靠
//! （Windows 上被 Git Bash 伪造成 `en_US`，Linux 上可能与系统配置不一致）。
//! 可靠来源：Windows/macOS 为系统首选语言，Linux 为 `/etc/locale.conf`。
//! 库层 `lang()` 在未显式初始化时恒返回中文、不读环境变量，保持直接调用的向后兼容；
//! 语言决策统一在 CLI 入口完成。

mod messages;

use std::sync::atomic::{AtomicU8, Ordering};

pub use messages::Messages;
// `tr!` 通过 #[macro_export] 导出到 crate 根，这里再导出一次便于 `use ...::i18n::tr`。
pub use crate::tr;

/// 语言。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

impl Lang {
    /// 解析语言标识：接受 zh / zh-CN / zh_CN / en / en-US / en_US 等（大小写不敏感）。
    pub fn parse(s: &str) -> Option<Lang> {
        let lower = s.trim().to_ascii_lowercase();
        if lower == "zh" || lower.starts_with("zh-") || lower.starts_with("zh_") {
            Some(Lang::Zh)
        } else if lower == "en" || lower.starts_with("en-") || lower.starts_with("en_") {
            Some(Lang::En)
        } else {
            None
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Lang::Zh => "zh",
            Lang::En => "en",
        }
    }
}

// 0 = 未初始化（库默认中文），1 = Zh，2 = En
static LANG: AtomicU8 = AtomicU8::new(0);

/// 解析 `/etc/locale.conf`（systemd KEY=VALUE 格式），抽出与语言相关的 locale 值。
///
/// 支持：`LANG` / `LC_ALL` / `LC_MESSAGES` / `LANGUAGE`；忽略注释与无关键；
/// 值去掉成对引号；`LANGUAGE` 的冒号分隔多值逐个拆开。
/// 纯函数、不碰文件系统，便于在所有平台测试。
#[cfg(any(target_os = "linux", test))]
fn parse_locale_conf(content: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if !matches!(key, "LANG" | "LC_ALL" | "LC_MESSAGES" | "LANGUAGE") {
            continue;
        }
        let value = value.trim();
        // 去掉成对引号（"..." 或 '...'）
        let value = value
            .strip_prefix(['"', '\''])
            .and_then(|v| v.strip_suffix(['"', '\'']))
            .unwrap_or(value);
        // LANGUAGE 可能是 "zh_CN:en_US" 这样的优先级列表
        for part in value.split(':') {
            let part = part.trim();
            if !part.is_empty() {
                out.push(part.to_string());
            }
        }
    }
    out
}

/// 读取 Linux 系统级 locale 配置 `/etc/locale.conf` 中的语言值。
/// 非 Linux 平台或文件不存在/不可读时返回空列表。
fn linux_locale_conf_locales() -> Vec<String> {
    #[cfg(target_os = "linux")]
    {
        match std::fs::read_to_string("/etc/locale.conf") {
            Ok(content) => parse_locale_conf(&content),
            Err(_) => Vec::new(),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        Vec::new()
    }
}

/// 按检测链解析语言（优先级高 → 低）：
/// 配置文件 `language` > `--lang` > `RBUMP_LANG` > 系统 locale + 系统区域 > 默认英文。
///
/// `config_lang` 由 CLI 入口轻量预读配置文件得到，优先级最高（显式项目设置）。
/// 自动检测阶段：POSIX locale 变量、系统区域语言、Linux `/etc/locale.conf` 都算中文信号，
/// 任一含 `zh` 即中文，否则英文。`C` / `POSIX` / 空值视为未指定并跳过。
///
/// 只在 CLI 入口调用；库层不读环境变量，保持确定性默认（中文），
/// 从而不破坏直接调用 `VersionManager` / `ChangelogManager` 的上游行为。
pub fn detect(config_lang: Option<Lang>, override_lang: Option<Lang>) -> Lang {
    // 系统区域语言（Windows 上为 GetUserPreferredUILanguages，macOS 为系统首选语言，
    // Linux 上为环境变量）。再合并 Linux 的 /etc/locale.conf（独立于 shell 环境变量）。
    let mut system_locales: Vec<String> = sys_locale::get_locales().collect();
    system_locales.extend(linux_locale_conf_locales());
    detect_with(
        config_lang,
        override_lang,
        |key| std::env::var(key).ok(),
        &system_locales,
    )
}

/// `detect` 的可注入版本。
/// - `config_lang`：配置文件 `language`（最高优先级）
/// - `override_lang`：命令行 `--lang`
/// - `getenv`：返回给定环境变量的值
/// - `system_locales`：系统区域语言列表（BCP 47，如 `["zh-CN"]`）
///
/// 抽出它是为了让测试驱动真实逻辑，而不是复制一份实现。
fn detect_with<F>(
    config_lang: Option<Lang>,
    override_lang: Option<Lang>,
    getenv: F,
    system_locales: &[String],
) -> Lang
where
    F: Fn(&str) -> Option<String>,
{
    // 配置文件优先级最高
    if let Some(lang) = config_lang {
        return lang;
    }
    if let Some(lang) = override_lang {
        return lang;
    }
    if let Some(v) = getenv("RBUMP_LANG") {
        if let Some(lang) = Lang::parse(&v) {
            return lang;
        }
    }

    // 信号 1：POSIX locale 变量（跳过 C / POSIX / 空值）
    let posix_has_zh = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().any(|key| {
        getenv(key).is_some_and(|v| {
            let lower = v.to_ascii_lowercase();
            !lower.is_empty()
                && lower != "c"
                && lower != "posix"
                && !lower.starts_with("c.")
                && lower.contains("zh")
        })
    });
    if posix_has_zh {
        return Lang::Zh;
    }

    // 信号 2：系统区域语言（Windows 上 LANG/LC_ALL 可能是 Git Bash 伪造的 en_US，
    // 这里用真实系统区域兜底，避免中文用户被误判为英文）
    if system_locales
        .iter()
        .any(|v| v.to_ascii_lowercase().contains("zh"))
    {
        return Lang::Zh;
    }

    // 无任何中文信号：按「非中文即英文」回落到英文
    Lang::En
}

/// 取当前语言。库中未显式初始化时返回默认中文（确定性，便于测试与调用）。
pub fn lang() -> Lang {
    match LANG.load(Ordering::Relaxed) {
        2 => Lang::En,
        _ => Lang::Zh,
    }
}

/// 显式设置语言（CLI 入口在解析参数后调用）。
pub fn set_lang(lang: Lang) {
    LANG.store(if lang == Lang::Zh { 1 } else { 2 }, Ordering::Relaxed);
}

/// 当前语言的消息表。
pub fn t() -> &'static Messages {
    match lang() {
        Lang::Zh => &messages::ZH,
        Lang::En => &messages::EN,
    }
}

/// 拿到指定语言的消息表（供测试/预览使用，不改变全局语言）。
pub fn messages(lang: Lang) -> &'static Messages {
    match lang {
        Lang::Zh => &messages::ZH,
        Lang::En => &messages::EN,
    }
}

/// 用命名占位符替换模板：`{name}` → 实参。
pub fn render(template: &'static str, pairs: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (key, value) in pairs {
        out = out.replace(&format!("{{{}}}", key), value);
    }
    out
}

/// 便捷模板替换宏：`tr!(模板, "key" => 值, ...)`。值需实现 `AsRef<str>`。
#[macro_export]
macro_rules! tr {
    ($template:expr $(, $key:literal => $value:expr)* $(,)?) => {{
        $crate::i18n::render(
            $template,
            &[ $( ($key, $value.as_ref()) ),* ],
        )
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_lang() {
        assert_eq!(Lang::parse("zh"), Some(Lang::Zh));
        assert_eq!(Lang::parse("zh-CN"), Some(Lang::Zh));
        assert_eq!(Lang::parse("ZH_cn"), Some(Lang::Zh));
        assert_eq!(Lang::parse("en"), Some(Lang::En));
        assert_eq!(Lang::parse("en-US"), Some(Lang::En));
        assert_eq!(Lang::parse("fr-FR"), None);
        assert_eq!(Lang::parse("  "), None);
    }

    #[test]
    fn test_detect_non_chinese_locale_is_english() {
        // 非中文 locale（ja/fr/de/en）一律英文
        assert_eq!(
            detect_with_env(None, None, &[("LC_ALL", "ja_JP.UTF-8")], &[], &[]),
            Lang::En
        );
        assert_eq!(
            detect_with_env(None, None, &[("LANG", "fr_FR.UTF-8")], &[], &[]),
            Lang::En
        );
        assert_eq!(
            detect_with_env(None, None, &[("LC_MESSAGES", "de_DE.UTF-8")], &[], &[]),
            Lang::En
        );
        assert_eq!(
            detect_with_env(None, None, &[("LANG", "en_US.UTF-8")], &[], &[]),
            Lang::En
        );
        // 含 zh 即中文
        assert_eq!(
            detect_with_env(None, None, &[("LC_ALL", "zh_CN.UTF-8")], &[], &[]),
            Lang::Zh
        );
        // C / POSIX / 空值跳过，继续检查下一个变量
        assert_eq!(
            detect_with_env(
                None,
                None,
                &[("LC_ALL", "C.UTF-8"), ("LANG", "zh_CN.UTF-8")],
                &[],
                &[]
            ),
            Lang::Zh
        );
        // 无任何 locale → 英文
        assert_eq!(detect_with_env(None, None, &[], &[], &[]), Lang::En);
    }

    #[test]
    fn test_detect_system_locale_as_chinese_signal() {
        // 关键场景：POSIX 变量被 Git Bash 伪造成 en_US，但系统区域是 zh-CN → 中文
        assert_eq!(
            detect_with_env(
                None,
                None,
                &[("LC_ALL", "C.UTF-8"), ("LANG", "en_US.UTF-8")],
                &["zh-CN"],
                &[]
            ),
            Lang::Zh
        );
        // 系统区域在首选列表靠后（如 en-US, zh-CN）也应识别为中文
        assert_eq!(
            detect_with_env(
                None,
                None,
                &[("LANG", "en_US.UTF-8")],
                &["en-US", "zh-CN"],
                &[]
            ),
            Lang::Zh
        );
        // 系统区域非中文 → 英文
        assert_eq!(
            detect_with_env(None, None, &[("LANG", "en_US.UTF-8")], &["en-US"], &[]),
            Lang::En
        );
        // 显式 --lang 覆盖一切信号
        assert_eq!(
            detect_with_env(None, Some(Lang::En), &[], &["zh-CN"], &[]),
            Lang::En
        );
    }

    /// 用给定的环境变量集合、系统区域列表驱动真实的 `detect_with`，避免污染进程环境。
    /// `locale_conf_locales` 会先按真实行为合并进系统区域列表（与 `detect()` 一致）。
    fn detect_with_env(
        config_lang: Option<Lang>,
        override_lang: Option<Lang>,
        env: &[(&str, &str)],
        system_locales: &[&str],
        locale_conf_locales: &[String],
    ) -> Lang {
        let mut owned: Vec<String> = system_locales.iter().map(|s| (*s).to_string()).collect();
        owned.extend(locale_conf_locales.iter().cloned());
        detect_with(
            config_lang,
            override_lang,
            |key| {
                env.iter()
                    .find(|(k, _)| *k == key)
                    .map(|(_, v)| (*v).to_string())
            },
            &owned,
        )
    }

    #[test]
    fn test_detect_config_lang_highest_priority() {
        // 配置文件 language 最高：盖过 --lang、RBUMP_LANG、系统信号
        assert_eq!(
            detect_with_env(
                Some(Lang::Zh),
                Some(Lang::En),
                &[("RBUMP_LANG", "en"), ("LANG", "en_US.UTF-8")],
                &["en-US"],
                &[]
            ),
            Lang::Zh
        );
        // 反向：配置 en 盖过系统中文信号
        assert_eq!(
            detect_with_env(Some(Lang::En), None, &[], &["zh-CN"], &[]),
            Lang::En
        );
        // 无配置时 --lang 仍高于 RBUMP_LANG
        assert_eq!(
            detect_with_env(None, Some(Lang::Zh), &[("RBUMP_LANG", "en")], &[], &[]),
            Lang::Zh
        );
    }

    #[test]
    fn test_parse_locale_conf() {
        let content = r#"
# /etc/locale.conf
LANG=en_US.UTF-8
LC_TIME=zh_CN.UTF-8
LANGUAGE="zh_CN:en_US:fr_FR"
LC_MESSAGES='de_DE.UTF-8'
SOME_OTHER_KEY=zh_CN
"#;
        let parsed = parse_locale_conf(content);
        // 只保留语言相关键；LC_TIME 与无关键过滤掉；引号去掉；多值拆开
        assert_eq!(
            parsed,
            vec!["en_US.UTF-8", "zh_CN", "en_US", "fr_FR", "de_DE.UTF-8"]
        );
    }

    #[test]
    fn test_detect_locale_conf_as_chinese_signal() {
        // locale.conf 里的中文信号（如 LANG=zh_CN.UTF-8）应被 detect_with 识别，
        // 即便 POSIX 变量与系统区域都是英文
        let conf = ["LANG=zh_CN.UTF-8"];
        let locales: Vec<String> = conf.iter().flat_map(|l| parse_locale_conf(l)).collect();
        assert_eq!(
            detect_with_env(None, None, &[("LANG", "en_US.UTF-8")], &["en-US"], &locales),
            Lang::Zh
        );
        // LANGUAGE 多值列表里含 zh 也应命中
        let conf2 = ["LANGUAGE=en_US:zh_CN:fr_FR"];
        let locales2: Vec<String> = conf2.iter().flat_map(|l| parse_locale_conf(l)).collect();
        assert_eq!(
            detect_with_env(None, None, &[], &["en-US"], &locales2),
            Lang::Zh
        );
        // locale.conf 全英文 → 英文
        let conf3 = ["LANG=en_US.UTF-8"];
        let locales3: Vec<String> = conf3.iter().flat_map(|l| parse_locale_conf(l)).collect();
        assert_eq!(
            detect_with_env(None, None, &[], &["en-US"], &locales3),
            Lang::En
        );
    }

    #[test]
    fn test_render_named_placeholders() {
        let out = tr!(
            "路径 \"{path}\" 不存在",
            "path" => String::from("../x")
        );
        assert_eq!(out, "路径 \"../x\" 不存在");
    }

    #[test]
    fn test_both_languages_have_distinct_text() {
        let zh = messages(Lang::Zh);
        let en = messages(Lang::En);
        assert_ne!(zh.success_update_done, en.success_update_done);
        assert_ne!(zh.type_feat_title, en.type_feat_title);
        assert_eq!(zh.tbl_changelog, en.tbl_changelog); // 专有名词可相同
                                                        // 占位符集合必须一致，否则切换语言后会残留空占位符
        fn has_placeholder(s: &str) -> bool {
            s.contains("{") || s.contains("}")
        }
        assert_eq!(
            has_placeholder(zh.err_read_failed),
            has_placeholder(en.err_read_failed)
        );
    }
}
