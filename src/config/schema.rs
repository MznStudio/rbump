use crate::types::Config;

/// 校验配置（对齐 schema.ts 的 validateConfig）
pub fn validate_config(config: &Config) -> anyhow::Result<()> {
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

    if config.package_paths.is_empty() {
        errors.push("packagePaths 不能为空".to_string());
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(anyhow::anyhow!("配置错误:\n{}", errors.join("\n")))
    }
}

/// 配置是否可用（对齐 isValidConfig）
pub fn is_valid_config(config: &Config) -> bool {
    !config.package_paths.is_empty()
}
