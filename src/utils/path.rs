use std::path::{Path, PathBuf};

/// 判定参数是否是路径形式（对齐原 utils/path.ts 的 isPathLike）
pub fn is_path_like(arg: &str) -> bool {
    if arg.starts_with("./") || arg.starts_with("../") {
        return true;
    }
    if arg.starts_with('/') || arg.starts_with('\\') {
        return true;
    }
    // Windows 盘符路径 C:\ 或 C:/
    let bytes = arg.as_bytes();
    if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
    {
        return true;
    }
    // 已存在的目录也视为路径
    Path::new(arg).is_dir()
}

/// 解析相对路径到 root（root 为 cwd）
pub fn resolve(root: &Path, rel: &str) -> PathBuf {
    let p = Path::new(rel);
    if p.is_absolute() {
        clean_path(p)
    } else {
        clean_path(&root.join(p))
    }
}

/// 规范化路径（消除 . 与 ..，不做文件系统访问）
pub fn clean_path(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in p.components() {
        match comp {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_path_like() {
        assert!(is_path_like("./packages/x"));
        assert!(is_path_like("../other"));
        assert!(!is_path_like("default"));
        assert!(!is_path_like("all"));
        assert!(!is_path_like("major"));
    }
}
