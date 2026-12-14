use crate::utils::logger;

/// 友好错误提示（对齐原 getFriendlyErrorMessage 的关键映射）
pub struct FriendlyError {
    pub message: String,
    pub solution: Option<String>,
}

pub fn friendly(error: &anyhow::Error) -> FriendlyError {
    let msg = error.to_string();

    let (message, solution) = if msg.contains("已存在") {
        (
            format!("版本 {} 已存在", extract_version(&msg)),
            "请使用其他版本号，或运行 git tag -d <tag> 删除已有标签".to_string(),
        )
    } else if msg.contains("conflict") || msg.contains("冲突") {
        (
            "检测到 Git 冲突".to_string(),
            "请先解决冲突后重试：git add . && git commit -m \"resolve conflicts\"".to_string(),
        )
    } else if msg.contains("E401") || msg.contains("authentication") {
        (
            "发布认证失败".to_string(),
            "请运行 npm login / pnpm login / cargo login 后重试".to_string(),
        )
    } else if msg.contains("E403") || msg.contains("cannot publish") {
        (
            "包已存在或无权限".to_string(),
            "检查包名是否已被占用，或确认是否有发布权限".to_string(),
        )
    } else if msg.contains("network") || msg.contains("ENOTFOUND") || msg.contains("ECONNREFUSED") {
        (
            "网络连接失败".to_string(),
            "请检查网络连接，或配置镜像源".to_string(),
        )
    } else if msg.contains("不安全的文件路径") {
        (
            "检测到不安全的文件路径".to_string(),
            "请确保配置文件中的路径在项目根目录内".to_string(),
        )
    } else if msg.contains("无效的包名") {
        (
            "无效的包名".to_string(),
            "请检查配置文件中的 packagePaths 是否正确设置".to_string(),
        )
    } else if msg.contains("不支持的版本类型") {
        (
            "不支持的版本类型".to_string(),
            "支持的版本类型: major, minor, patch, pre-patch, pre-minor, pre-major, next, as-is, conventional"
                .to_string(),
        )
    } else if msg.contains("无效的自定义版本号") {
        (
            "无效的自定义版本号".to_string(),
            "请使用符合 semver 规范的版本号，如 1.0.0, 1.0.1-beta.1".to_string(),
        )
    } else if msg.contains("Cargo.toml") {
        (
            "Cargo.toml 操作失败".to_string(),
            "请检查 Cargo.toml 文件是否存在、格式是否正确".to_string(),
        )
    } else if msg.contains("package.json") && msg.contains("不存在") {
        (
            "package.json 不存在".to_string(),
            "请确保指定的路径是一个有效的 Node.js 项目目录".to_string(),
        )
    } else if msg.contains("配置错误") {
        (
            "配置错误".to_string(),
            "请检查配置文件是否正确，或使用 --show-config 查看当前配置".to_string(),
        )
    } else if msg.contains("读取文件失败") || msg.contains("写入文件失败") {
        (
            "文件操作失败".to_string(),
            "请检查文件路径是否正确、文件是否存在且有读写权限".to_string(),
        )
    } else {
        (
            msg,
            "请检查错误信息，或使用 --verbose 模式查看更多详情".to_string(),
        )
    };

    FriendlyError { message, solution: Some(solution) }
}

fn extract_version(msg: &str) -> String {
    // 从 "版本 X 已存在" 中提取 X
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
    if failed_count > 0 { 1 } else { 0 }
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
}
