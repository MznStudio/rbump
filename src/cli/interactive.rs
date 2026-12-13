use console::{style, Style};
use dialoguer::theme::ColorfulTheme;
use dialoguer::{Confirm, Input, Select};

use crate::types::{Config, ReleaseType, VersionSelection};
use crate::utils::semver as sv;

/// 统一的交互主题（颜色由 main 中的全局 console 开关按 TTY / NO_COLOR 降级）
fn theme() -> ColorfulTheme {
    ColorfulTheme {
        prompt_prefix: style("rbump".to_string()).for_stderr().cyan().bold(),
        prompt_suffix: style("›".to_string()).for_stderr().dim(),
        active_item_prefix: style("›".to_string()).for_stderr().green().bold(),
        active_item_style: Style::new().for_stderr().cyan().bold(),
        values_style: Style::new().for_stderr().green(),
        ..ColorfulTheme::default()
    }
}

/// 展示用的候选版本（对齐 interactive.ts 的 choices 文案）
fn preview_of(current: &str, t: ReleaseType) -> String {
    // pre-minor / pre-major 的展示基于去掉预发布段的基线（对齐 semver.coerce 行为）
    let base = || -> String {
        sv::parse_version(current)
            .map(|mut v| {
                v.pre = semver::Prerelease::EMPTY;
                v.build = semver::BuildMetadata::EMPTY;
                v.to_string()
            })
            .unwrap_or_else(|_| current.to_string())
    };

    match t {
        ReleaseType::Major => sv::inc_major(current).unwrap_or_else(|_| current.to_string()),
        ReleaseType::Minor => sv::inc_minor(current).unwrap_or_else(|_| current.to_string()),
        ReleaseType::Patch => sv::inc_patch(current).unwrap_or_else(|_| current.to_string()),
        ReleaseType::Next => sv::inc_patch(current).unwrap_or_else(|_| current.to_string()),
        ReleaseType::Conventional => sv::inc_patch(current).unwrap_or_else(|_| current.to_string()),
        ReleaseType::PrePatch => {
            if sv::is_prerelease(current) {
                sv::inc_prerelease(current, "beta").unwrap_or_else(|_| current.to_string())
            } else {
                sv::inc_prepatch(current, "beta").unwrap_or_else(|_| current.to_string())
            }
        }
        ReleaseType::PreMinor => sv::inc_preminor(&base(), "beta").unwrap_or_else(|_| current.to_string()),
        ReleaseType::PreMajor => sv::inc_premajor(&base(), "beta").unwrap_or_else(|_| current.to_string()),
        ReleaseType::AsIs => current.to_string(),
    }
}

/// 交互式选择版本类型（对齐 selectVersionInteractive）
pub fn select_version_interactive(
    config: &Config,
    display_name: &str,
    current_version: &str,
) -> anyhow::Result<VersionSelection> {
    let types = [
        ReleaseType::Major,
        ReleaseType::Minor,
        ReleaseType::Patch,
        ReleaseType::Next,
        ReleaseType::Conventional,
        ReleaseType::PrePatch,
        ReleaseType::PreMinor,
        ReleaseType::PreMajor,
        ReleaseType::AsIs,
    ];

    let items: Vec<String> = types
        .iter()
        .map(|t| format!("{} {}", t.as_str(), preview_of(current_version, *t)))
        .chain(std::iter::once("custom ...".to_string()))
        .collect();

    let default_index = config
        .defaults
        .release_type
        .map(|rt| types.iter().position(|t| *t == rt).unwrap_or(2))
        .unwrap_or(2);

    let theme = theme();
    let selection = Select::with_theme(&theme)
        .with_prompt(format!(
            "[{}] Current version {}",
            display_name, current_version
        ))
        .items(&items)
        .default(default_index)
        .interact()?;

    if selection == types.len() {
        // custom
        let custom: String = Input::with_theme(&theme)
            .with_prompt("Enter custom version")
            .validate_with(|input: &String| {
                if sv::is_valid_version(input) {
                    Ok(())
                } else {
                    Err("Please enter a valid semver version".to_string())
                }
            })
            .interact_text()?;
        Ok(VersionSelection {
            r#type: ReleaseType::AsIs, // custom 版本由 custom_version 字段驱动
            custom_version: Some(custom),
        })
    } else {
        Ok(VersionSelection {
            r#type: types[selection],
            custom_version: None,
        })
    }
}

/// 脏工作区确认（对齐原 inquirer confirm 流程）
pub fn confirm_continue(dry_run: bool) -> anyhow::Result<bool> {
    let message = if dry_run {
        "是否继续（dry-run 模式不会实际提交更改）?"
    } else {
        "是否提交这些更改并继续?"
    };
    let theme = theme();
    Confirm::with_theme(&theme)
        .with_prompt(message)
        .default(true)
        .interact()
        .map_err(|e| anyhow::anyhow!("交互确认失败: {}", e))
}
