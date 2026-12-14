use crate::i18n::{self, tr};
use crate::utils::logger;

/// 友好错误提示（对齐原 getFriendlyErrorMessage 的关键映射）。
/// `message` / `solution` 已按当前语言本地化。
pub struct FriendlyError {
    pub message: String,
    pub solution: Option<String>,
}

/// 错误类别：判定只看「错误语义关键字」，中英文错误文本都能命中，
/// 这样底层 locale 化后 friendly 映射不会失效。
#[derive(Debug, Clone, Copy)]
enum Kind {
    VersionExists,
    GitConflict,
    Auth,
    Permission,
    Network,
    UnsafePath,
    InvalidPackage,
    UnsupportedType,
    InvalidCustom,
    Cargo,
    PackageJsonMissing,
    Config,
    FileOp,
}

fn classify(msg: &str) -> Option<Kind> {
    // 用小写副本做英文匹配，中文原文做中文匹配
    let lower = msg.to_ascii_lowercase();
    let zh = msg;

    if zh.contains("已存在") || lower.contains("already exists") {
        Some(Kind::VersionExists)
    } else if lower.contains("conflict") || zh.contains("冲突") {
        Some(Kind::GitConflict)
    } else if lower.contains("e401") || lower.contains("authentication") {
        Some(Kind::Auth)
    } else if lower.contains("e403") || lower.contains("cannot publish") {
        Some(Kind::Permission)
    } else if lower.contains("network")
        || lower.contains("enotfound")
        || lower.contains("econnrefused")
    {
        Some(Kind::Network)
    } else if zh.contains("不安全的文件路径") || lower.contains("unsafe file path") {
        Some(Kind::UnsafePath)
    } else if zh.contains("无效的包名") || lower.contains("invalid package name") {
        Some(Kind::InvalidPackage)
    } else if zh.contains("不支持的版本类型") || lower.contains("unsupported version type")
    {
        Some(Kind::UnsupportedType)
    } else if zh.contains("无效的自定义版本号") || lower.contains("invalid custom version")
    {
        Some(Kind::InvalidCustom)
    } else if lower.contains("cargo.toml") {
        Some(Kind::Cargo)
    } else if lower.contains("package.json")
        && (zh.contains("不存在") || lower.contains("not found"))
    {
        Some(Kind::PackageJsonMissing)
    } else if zh.contains("配置错误") || lower.contains("configuration error") {
        Some(Kind::Config)
    } else if zh.contains("读取文件失败")
        || zh.contains("写入文件失败")
        || lower.contains("failed to read file")
        || lower.contains("failed to write file")
    {
        Some(Kind::FileOp)
    } else {
        None
    }
}

pub fn friendly(error: &anyhow::Error) -> FriendlyError {
    let msg = error.to_string();
    let m = i18n::t();

    let Some(kind) = classify(&msg) else {
        return FriendlyError {
            message: msg,
            solution: Some(m.friendly_generic_hint.to_string()),
        };
    };

    let (message, solution) = match kind {
        Kind::VersionExists => (
            tr!(m.friendly_version_exists, "version" => extract_version(&msg)),
            m.friendly_version_exists_hint.to_string(),
        ),
        Kind::GitConflict => (
            m.friendly_git_conflict.to_string(),
            m.friendly_git_conflict_hint.to_string(),
        ),
        Kind::Auth => (
            m.friendly_auth.to_string(),
            m.friendly_auth_hint.to_string(),
        ),
        Kind::Permission => (
            m.friendly_permission.to_string(),
            m.friendly_permission_hint.to_string(),
        ),
        Kind::Network => (
            m.friendly_network.to_string(),
            m.friendly_network_hint.to_string(),
        ),
        Kind::UnsafePath => (
            m.friendly_unsafe_path.to_string(),
            m.friendly_unsafe_path_hint.to_string(),
        ),
        Kind::InvalidPackage => (
            m.friendly_invalid_package.to_string(),
            m.friendly_invalid_package_hint.to_string(),
        ),
        Kind::UnsupportedType => (
            m.friendly_unsupported_type.to_string(),
            m.friendly_unsupported_type_hint.to_string(),
        ),
        Kind::InvalidCustom => (
            m.friendly_invalid_custom.to_string(),
            m.friendly_invalid_custom_hint.to_string(),
        ),
        Kind::Cargo => (
            m.friendly_cargo.to_string(),
            m.friendly_cargo_hint.to_string(),
        ),
        Kind::PackageJsonMissing => (
            m.friendly_pkgjson_missing.to_string(),
            m.friendly_pkgjson_missing_hint.to_string(),
        ),
        Kind::Config => (
            m.friendly_config.to_string(),
            m.friendly_config_hint.to_string(),
        ),
        Kind::FileOp => (
            m.friendly_file_op.to_string(),
            m.friendly_file_op_hint.to_string(),
        ),
    };

    FriendlyError {
        message,
        solution: Some(solution),
    }
}

/// 从错误信息中提取版本号（兼容中文「版本 X 已存在」与英文「Version X ... already exists」）。
fn extract_version(msg: &str) -> String {
    // 优先形如 x.y.z[-pre][+build] 的 semver 片段
    let bytes = msg.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() && (i == 0 || !bytes[i - 1].is_ascii_alphabetic()) {
            let start = i;
            let mut dots = 0;
            while i < bytes.len() {
                let c = bytes[i];
                if c.is_ascii_digit() {
                    i += 1;
                } else if c == b'.' {
                    dots += 1;
                    i += 1;
                } else if c == b'-' || c == b'+' || c.is_ascii_alphanumeric() {
                    i += 1;
                } else {
                    break;
                }
            }
            if dots >= 2 {
                return msg[start..i].trim_end_matches(['-', '+']).to_string();
            }
        } else {
            i += 1;
        }
    }
    // 兜底：中文旧格式 "版本 X 已存在"
    if let Some(start) = msg.find("版本 ") {
        let rest = &msg[start + "版本 ".len()..];
        if let Some(end) = rest.find(" 已存在") {
            return rest[..end].to_string();
        }
    }
    String::new()
}

pub fn display_error(error: &anyhow::Error) {
    let friendly = friendly(error);
    logger::error(&friendly.message);
    if let Some(solution) = &friendly.solution {
        logger::hint(solution);
    }
}

/// 批量更新结束后的退出码（0 = 全部成功，1 = 有包更新失败）。
/// 抽成纯函数以便脱离 TTY 交互分支测试：任何一个包失败都必须让 CLI 返回非零。
pub fn batch_exit_code(failed_count: usize) -> u8 {
    if failed_count > 0 {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 部分包失败时批量更新必须返回非零退出码（P2-3）。
    #[test]
    fn test_batch_partial_failure_returns_nonzero() {
        assert_eq!(batch_exit_code(0), 0, "全部成功应返回 0");
        assert_eq!(batch_exit_code(1), 1, "有 1 个包失败应返回非零");
        assert_eq!(batch_exit_code(3), 1, "有 3 个包失败应返回非零");
    }

    #[test]
    fn test_classify_bilingual() {
        assert!(matches!(
            classify("包 demo 的版本 1.0.1 已存在（tag v1.0.1）"),
            Some(Kind::VersionExists)
        ));
        assert!(matches!(
            classify("Version 1.0.1 of package demo already exists"),
            Some(Kind::VersionExists)
        ));
        assert!(matches!(classify("git conflict"), Some(Kind::GitConflict)));
        assert!(matches!(
            classify("读取文件失败 x: err"),
            Some(Kind::FileOp)
        ));
        assert!(matches!(
            classify("Failed to read file x: err"),
            Some(Kind::FileOp)
        ));
        assert!(matches!(
            classify("不支持的版本类型: x"),
            Some(Kind::UnsupportedType)
        ));
        assert!(matches!(
            classify("Unsupported version type: x"),
            Some(Kind::UnsupportedType)
        ));
    }

    #[test]
    fn test_extract_version_bilingual() {
        assert_eq!(
            extract_version("包 demo 的版本 1.0.1 已存在（tag v1.0.1）"),
            "1.0.1"
        );
        assert_eq!(
            extract_version("Version 2.3.4-beta.1 of package demo already exists"),
            "2.3.4-beta.1"
        );
    }
}
