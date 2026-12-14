//! 国际化（i18n）支持：中文 / 英文。
//!
//! CLI 语言优先级（高 → 低）：
//! 1. `--lang <zh|en>` 命令行参数（CLI 入口解析参数后调用 `set_lang`）
//! 2. `RBUMP_LANG` 环境变量
//! 3. 自动检测：POSIX locale 变量（`LC_ALL` / `LC_MESSAGES` / `LANG`）与系统区域语言
//!    （`sys-locale`，Windows 上为 GetUserPreferredUILanguages）**都算中文信号**，
//!    任一含 `zh` → 中文，否则英文。`C` / `POSIX` / 空值视为未指定并跳过。
//! 4. 无任何信号时回落英文
//!
//! 自动检测同时看系统区域，是因为 Windows 上 `LANG`/`LC_ALL` 常由 Git Bash 伪造为
//! `en_US`，无法反映真实用户语言；系统区域（如 zh-CN）才是可靠信号。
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

/// 按检测链解析语言：`override`（--lang）> RBUMP_LANG > 系统 locale + 系统区域 > 默认英文。
///
/// 自动检测阶段：POSIX locale 变量与系统区域语言都算中文信号，任一含 `zh` 即中文，
/// 否则英文。`C` / `POSIX` / 空值视为未指定并跳过。
///
/// 只在 CLI 入口调用；库层不读环境变量，保持确定性默认（中文），
/// 从而不破坏直接调用 `VersionManager` / `ChangelogManager` 的上游行为。
pub fn detect(override_lang: Option<Lang>) -> Lang {
    // 系统区域语言（Windows 上为 GetUserPreferredUILanguages，Unix 上为环境变量/系统配置）。
    // 收集为 Vec 以便传给可注入的 detect_with，保持测试确定性。
    let system_locales: Vec<String> = sys_locale::get_locales().collect();
    detect_with(
        override_lang,
        |key| std::env::var(key).ok(),
        &system_locales,
    )
}

/// `detect` 的可注入版本。
/// - `getenv`：返回给定环境变量的值
/// - `system_locales`：系统区域语言列表（BCP 47，如 `["zh-CN"]`）
///
/// 抽出它是为了让测试驱动真实逻辑，而不是复制一份实现。
fn detect_with<F>(override_lang: Option<Lang>, getenv: F, system_locales: &[String]) -> Lang
where
    F: Fn(&str) -> Option<String>,
{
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
            detect_with_env(None, &[("LC_ALL", "ja_JP.UTF-8")], &[]),
            Lang::En
        );
        assert_eq!(
            detect_with_env(None, &[("LANG", "fr_FR.UTF-8")], &[]),
            Lang::En
        );
        assert_eq!(
            detect_with_env(None, &[("LC_MESSAGES", "de_DE.UTF-8")], &[]),
            Lang::En
        );
        assert_eq!(
            detect_with_env(None, &[("LANG", "en_US.UTF-8")], &[]),
            Lang::En
        );
        // 含 zh 即中文
        assert_eq!(
            detect_with_env(None, &[("LC_ALL", "zh_CN.UTF-8")], &[]),
            Lang::Zh
        );
        // C / POSIX / 空值跳过，继续检查下一个变量
        assert_eq!(
            detect_with_env(None, &[("LC_ALL", "C.UTF-8"), ("LANG", "zh_CN.UTF-8")], &[]),
            Lang::Zh
        );
        // 无任何 locale → 英文
        assert_eq!(detect_with_env(None, &[], &[]), Lang::En);
    }

    #[test]
    fn test_detect_system_locale_as_chinese_signal() {
        // 关键场景：POSIX 变量被 Git Bash 伪造成 en_US，但系统区域是 zh-CN → 中文
        assert_eq!(
            detect_with_env(
                None,
                &[("LC_ALL", "C.UTF-8"), ("LANG", "en_US.UTF-8")],
                &["zh-CN"]
            ),
            Lang::Zh
        );
        // 系统区域在首选列表靠后（如 en-US, zh-CN）也应识别为中文
        assert_eq!(
            detect_with_env(None, &[("LANG", "en_US.UTF-8")], &["en-US", "zh-CN"]),
            Lang::Zh
        );
        // 系统区域非中文 → 英文
        assert_eq!(
            detect_with_env(None, &[("LANG", "en_US.UTF-8")], &["en-US"]),
            Lang::En
        );
        // 显式 --lang 覆盖一切信号
        assert_eq!(detect_with_env(Some(Lang::En), &[], &["zh-CN"]), Lang::En);
    }

    /// 用给定的环境变量集合与系统区域列表驱动真实的 `detect_with`，避免污染进程环境。
    fn detect_with_env(
        override_lang: Option<Lang>,
        env: &[(&str, &str)],
        system_locales: &[&str],
    ) -> Lang {
        let owned: Vec<String> = system_locales.iter().map(|s| (*s).to_string()).collect();
        detect_with(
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
