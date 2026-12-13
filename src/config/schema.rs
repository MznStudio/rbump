use crate::types::Config;

/// 校验配置（对齐 schema.ts 的 validateConfig）
/// `require_packages=false` 用于路径模式：包路径由 CLI 参数提供，配置只需 defaults / git / publish。
pub fn validate_config_with(config: &Config, require_packages: bool) -> anyhow::Result<()> {
    let mut errors: Vec<String> = vec![];

    if let Some(msg) = &config.git.commit_message {
        if msg.trim().is_empty() {
            errors.push("git.commitMessage 不能为空".to_string());
        }
    }

    if let Some(prefix) = &config.git.tag_prefix {
        if prefix.trim().is_empty() {
            errors.push("git.tagPrefix 不能为空".to_string());
        }
    }

    if require_packages && config.package_paths.is_empty() {
        errors.push("packagePaths 不能为空".to_string());
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(anyhow::anyhow!("配置错误:\n{}", errors.join("\n")))
    }
}

pub fn validate_config(config: &Config) -> anyhow::Result<()> {
    validate_config_with(config, true)
}
