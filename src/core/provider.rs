use std::path::Path;

use anyhow::{anyhow, Result};

use crate::types::{PackageInfo, ProjectType};

/// 版本文件访问抽象（对齐原 IVersionProvider）
pub trait VersionProvider {
    fn project_type(&self) -> ProjectType;

    fn get_package_info(&self, file_path: &Path) -> Result<PackageInfo>;

    fn update_version(&self, file_path: &Path, new_version: &str) -> Result<()>;

    /// tag 命名规则
    fn default_tag_format(&self, package_name: &str, version: &str, is_default_package: bool) -> String;
}

/// Node 项目：package.json
pub struct NodeVersionProvider;

impl VersionProvider for NodeVersionProvider {
    fn project_type(&self) -> ProjectType {
        ProjectType::Node
    }

    fn get_package_info(&self, file_path: &Path) -> Result<PackageInfo> {
        let content = std::fs::read_to_string(file_path)
            .map_err(|e| anyhow!("读取文件失败 {}: {}", file_path.display(), e))?;
        let parsed: serde_json::Value = serde_json::from_str(&content)
            .map_err(|e| anyhow!("package.json 解析失败 {}: {}", file_path.display(), e))?;
        Ok(PackageInfo {
            name: parsed
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string(),
            version: parsed
                .get("version")
                .and_then(|v| v.as_str())
                .unwrap_or("0.0.0")
                .to_string(),
        })
    }

    fn update_version(&self, file_path: &Path, new_version: &str) -> Result<()> {
        let content = std::fs::read_to_string(file_path)
            .map_err(|e| anyhow!("读取文件失败 {}: {}", file_path.display(), e))?;
        let mut parsed: serde_json::Value = serde_json::from_str(&content)
            .map_err(|e| anyhow!("package.json 解析失败 {}: {}", file_path.display(), e))?;
        if !parsed.is_object() {
            return Err(anyhow!("package.json 顶层必须是对象: {}", file_path.display()));
        }
        parsed["version"] = serde_json::Value::String(new_version.to_string());
        // 与原实现一致：JSON.stringify(parsed, null, 2)，无末尾换行
        std::fs::write(file_path, serde_json::to_string_pretty(&parsed)?)
            .map_err(|e| anyhow!("写入文件失败 {}: {}", file_path.display(), e))?;
        Ok(())
    }

    fn default_tag_format(&self, package_name: &str, version: &str, is_default_package: bool) -> String {
        if is_default_package {
            format!("v{}", version)
        } else {
            format!("{}@{}", package_name, version)
        }
    }
}

/// Rust 项目：Cargo.toml（toml_edit 保格式写回）
pub struct RustVersionProvider;

impl VersionProvider for RustVersionProvider {
    fn project_type(&self) -> ProjectType {
        ProjectType::Rust
    }

    fn get_package_info(&self, file_path: &Path) -> Result<PackageInfo> {
        let content = std::fs::read_to_string(file_path)
            .map_err(|e| anyhow!("读取文件失败 {}: {}", file_path.display(), e))?;
        let doc = content
            .parse::<toml_edit::DocumentMut>()
            .map_err(|e| anyhow!("Cargo.toml 解析失败 {}: {}", file_path.display(), e))?;

        let name = doc
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let version = doc
            .get("package")
            .and_then(|p| p.get("version"))
            .and_then(|v| v.as_str())
            .unwrap_or("0.0.0")
            .to_string();

        Ok(PackageInfo { name, version })
    }

    fn update_version(&self, file_path: &Path, new_version: &str) -> Result<()> {
        let content = std::fs::read_to_string(file_path)
            .map_err(|e| anyhow!("读取文件失败 {}: {}", file_path.display(), e))?;
        let mut doc = content
            .parse::<toml_edit::DocumentMut>()
            .map_err(|e| anyhow!("Cargo.toml 解析失败 {}: {}", file_path.display(), e))?;

        let version = doc
            .get_mut("package")
            .ok_or_else(|| anyhow!("Cargo.toml 中未找到 [package] 部分: {}", file_path.display()))?
            .get_mut("version")
            .ok_or_else(|| anyhow!("Cargo.toml 中未找到 [package] version 字段: {}", file_path.display()))?;

        *version = toml_edit::value(new_version);

        std::fs::write(file_path, doc.to_string())
            .map_err(|e| anyhow!("写入文件失败 {}: {}", file_path.display(), e))?;
        Ok(())
    }

    fn default_tag_format(&self, package_name: &str, version: &str, _is_default_package: bool) -> String {
        format!("{}@{}", package_name, version)
    }
}

/// 按项目类型构造 provider
pub fn provider_for(project_type: ProjectType) -> Box<dyn VersionProvider> {
    match project_type {
        ProjectType::Node => Box::new(NodeVersionProvider),
        ProjectType::Rust => Box::new(RustVersionProvider),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("rbump-provider-{}-{}", tag, std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn test_node_provider_roundtrip() {
        let dir = temp_dir("node");
        let path = dir.join("package.json");
        fs::write(&path, r#"{
  "name": "demo",
  "version": "1.0.0",
  "scripts": { "build": "tsc" }
}"#)
        .unwrap();

        let provider = NodeVersionProvider;
        let info = provider.get_package_info(&path).unwrap();
        assert_eq!(info.name, "demo");
        assert_eq!(info.version, "1.0.0");

        provider.update_version(&path, "1.1.0").unwrap();
        let content = fs::read_to_string(&path).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&content).unwrap();
        assert_eq!(parsed["version"], "1.1.0");
        assert_eq!(parsed["scripts"]["build"], "tsc");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_rust_provider_preserves_format() {
        let dir = temp_dir("rust");
        let path = dir.join("Cargo.toml");
        let original = "[package]\nname = \"qsltd-bin\"\nversion = \"0.0.22-beta.0\"\nedition = \"2024\"\n\n# test change\n[dependencies]\n";
        fs::write(&path, original).unwrap();

        let provider = RustVersionProvider;
        let info = provider.get_package_info(&path).unwrap();
        assert_eq!(info.name, "qsltd-bin");
        assert_eq!(info.version, "0.0.22-beta.0");

        provider.update_version(&path, "0.0.23").unwrap();
        let updated = fs::read_to_string(&path).unwrap();
        // 格式保留：注释与空行仍在
        assert!(updated.contains("# test change"));
        assert!(updated.contains("edition = \"2024\""));
        assert!(updated.contains("version = \"0.0.23\""));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_tag_format() {
        let node = NodeVersionProvider;
        assert_eq!(node.default_tag_format("cli", "1.0.0", true), "v1.0.0");
        assert_eq!(node.default_tag_format("cli", "1.0.0", false), "cli@1.0.0");
        let rust = RustVersionProvider;
        assert_eq!(rust.default_tag_format("qsltd-bin", "0.1.0", true), "qsltd-bin@0.1.0");
    }
}
