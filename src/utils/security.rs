use std::path::Path;

/// 校验包路径必须位于 root_dir 内（对齐原 security.ts 的 validatePath）
pub fn validate_path(pkg_path: &str, root_dir: &Path) -> bool {
    let resolved = crate::utils::path::resolve(root_dir, pkg_path);
    let root_abs = crate::utils::path::clean_path(root_dir);
    // resolved 必须以 root_abs 为前缀
    resolved.starts_with(&root_abs)
}

/// 发布命令白名单校验（对齐原 security.ts 的 validateCommand）
pub fn validate_command(cmd: &str) -> bool {
    let trimmed = cmd.trim();
    let allowed_starts = [
        "pnpm publish",
        "npm publish",
        "cargo publish",
        "yarn publish",
        "bun publish",
    ];
    if !allowed_starts.iter().any(|s| trimmed.starts_with(s)) {
        return false;
    }
    // 拒绝命令注入字符
    !trimmed.contains(';')
        && !trimmed.contains('|')
        && !trimmed.contains('`')
        && !trimmed.contains('$')
        && !trimmed.contains('\n')
        && !trimmed.contains("&&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_command() {
        assert!(validate_command("cargo publish"));
        assert!(validate_command("pnpm publish --access public --no-git-checks"));
        assert!(!validate_command("rm -rf /"));
        assert!(!validate_command("cargo publish; rm -rf /"));
        assert!(!validate_command("cargo publish && echo hacked"));
        assert!(!validate_command("cargo publish `evil`"));
    }

    #[test]
    fn test_validate_path() {
        let root = Path::new("/tmp/project");
        assert!(validate_path("package.json", root));
        assert!(validate_path("packages/a/package.json", root));
        assert!(!validate_path("../outside/package.json", root));
        assert!(!validate_path("/etc/passwd", root));
    }
}
