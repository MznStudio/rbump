use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use rbump::config::load_config;
use rbump::core::version::VersionManager;
use rbump::types::*;

fn temp_project(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rbump-it-{}-{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "test")
        .env("GIT_AUTHOR_EMAIL", "test@test.com")
        .env("GIT_COMMITTER_NAME", "test")
        .env("GIT_COMMITTER_EMAIL", "test@test.com")
        .output()
        .expect("git not available");
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
}

fn git_init(dir: &Path) {
    git(dir, &["init"]);
    git(dir, &["config", "user.email", "test@test.com"]);
    git(dir, &["config", "user.name", "test"]);
}

/// 单包 Node 项目：patch 升级 + commit + tag + changelog
#[test]
fn test_node_single_package_flow() {
    let dir = temp_project("node");
    fs::write(
        dir.join("package.json"),
        r#"{
  "name": "demo-pkg",
  "version": "1.2.3"
}"#,
    )
    .unwrap();
    git_init(&dir);
    fs::write(dir.join("README.md"), "# demo\n").unwrap();
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-m", "feat: initial commit"]);

    let config = load_config(&dir).unwrap();
    assert!(config.used_config_path.is_none());

    let mut manager =
        VersionManager::new(config, &dir, ProjectType::Node).unwrap();

    let options = UpdateOptions {
        dry_run: false,
        verbose: false,
        custom_version: None,
        auto_commit: Some(true),
        push: Some(false),
        publish: false,
        tag: Some(true),
        tag_prefix: Some("v".to_string()),
        changelog: Some(true),
        is_batch_mode: false,
        package_version_selections: None,
    };

    let result = manager.update_version("default", ReleaseType::Patch, &options);
    assert!(result.success, "update failed: {:?}", result.error);
    assert_eq!(result.updated_packages.len(), 1);
    assert_eq!(result.updated_packages[0].name, "demo-pkg");
    assert_eq!(result.updated_packages[0].new_version, "1.2.4");

    // package.json 已更新
    let pkg: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("package.json")).unwrap()).unwrap();
    assert_eq!(pkg["version"], "1.2.4");

    // 已创建 tag v1.2.4
    let tag_out = Command::new("git")
        .args(["tag"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let tags = String::from_utf8_lossy(&tag_out.stdout);
    assert!(tags.contains("v1.2.4"), "tags: {}", tags);

    // CHANGELOG 已生成
    let changelog = fs::read_to_string(dir.join("CHANGELOG.md")).unwrap();
    assert!(changelog.contains("## [1.2.4]"), "changelog: {}", changelog);
    assert!(changelog.contains("🚀 新增功能"), "changelog: {}", changelog);
    assert!(changelog.contains("feat: initial commit") || changelog.contains("initial commit"));

    fs::remove_dir_all(&dir).ok();
}

/// 重复版本检测：已存在的 tag 应报"版本已存在"
#[test]
fn test_duplicate_version_rejected() {
    let dir = temp_project("dup");
    fs::write(
        dir.join("package.json"),
        r#"{ "name": "demo", "version": "1.0.0" }"#,
    )
    .unwrap();
    git_init(&dir);
    fs::write(dir.join("f.txt"), "x").unwrap();
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-m", "chore: init"]);
    git(&dir, &["tag", "-a", "v1.0.1", "-m", "release"]);

    let config = load_config(&dir).unwrap();
    let mut manager = VersionManager::new(config, &dir, ProjectType::Node).unwrap();

    let options = UpdateOptions {
        dry_run: false,
        auto_commit: Some(false),
        push: Some(false),
        changelog: Some(false),
        ..Default::default()
    };

    let result = manager.update_version("default", ReleaseType::Patch, &options);
    assert!(!result.success);
    let err = result.error.unwrap_or_default();
    assert!(err.contains("已存在"), "error: {}", err);

    fs::remove_dir_all(&dir).ok();
}

/// Monorepo：多包配置 + all 批量更新（default 包生成 changelog）
#[test]
fn test_monorepo_all_flow() {
    let dir = temp_project("mono");
    fs::create_dir_all(dir.join("packages/cli")).unwrap();
    fs::write(
        dir.join("package.json"),
        r#"{ "name": "mono-root", "version": "2.0.0" }"#,
    )
    .unwrap();
    fs::write(
        dir.join("packages/cli/package.json"),
        r#"{ "name": "@mono/cli", "version": "2.0.0" }"#,
    )
    .unwrap();
    fs::write(
        dir.join(".rbump.config.toml"),
        "[packagePaths]\ndefault = \"package.json\"\ncli = \"packages/cli/package.json\"\n\n[git]\npush = false\n",
    )
    .unwrap();
    git_init(&dir);
    fs::write(dir.join("x.txt"), "x").unwrap();
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-m", "fix(cli): first"]);

    let config = load_config(&dir).unwrap();
    assert!(config.used_config_path.is_some());

    let mut manager = VersionManager::new(config, &dir, ProjectType::Node).unwrap();

    let mut selections = std::collections::HashMap::new();
    selections.insert(
        "default".to_string(),
        VersionSelection { r#type: ReleaseType::Minor, custom_version: None },
    );
    selections.insert(
        "cli".to_string(),
        VersionSelection { r#type: ReleaseType::Patch, custom_version: None },
    );

    let options = UpdateOptions {
        dry_run: false,
        auto_commit: Some(true),
        push: Some(false),
        tag: Some(true),
        changelog: Some(true),
        is_batch_mode: true,
        package_version_selections: Some(selections),
        ..Default::default()
    };

    let result = manager.update_version("all", ReleaseType::Patch, &options);
    assert!(result.success, "error: {:?}", result.error);
    assert_eq!(result.updated_packages.len(), 2);

    let root_pkg: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("package.json")).unwrap()).unwrap();
    assert_eq!(root_pkg["version"], "2.1.0");

    let cli_pkg: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(dir.join("packages/cli/package.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(cli_pkg["version"], "2.0.1");

    // tags: default 包（配置中排首位）走 v 前缀（对齐原 updateVersion("all") 行为）
    let tag_out = Command::new("git").args(["tag"]).current_dir(&dir).output().unwrap();
    let tags = String::from_utf8_lossy(&tag_out.stdout);
    assert!(tags.contains("v2.1.0"), "tags: {}", tags);

    fs::remove_dir_all(&dir).ok();
}

/// Rust 项目模式：Cargo.toml 更新 + tag 命名 name@version
#[test]
fn test_rust_project_flow() {
    let dir = temp_project("rust");
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"qsltd-bin\"\nversion = \"0.0.22-beta.0\"\nedition = \"2024\"\n\n[dependencies]\n",
    )
    .unwrap();
    git_init(&dir);
    fs::write(dir.join("lib.rs"), "pub fn f() {}").unwrap();
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-m", "feat: init"]);

    let mut project_config = Config::base();
    project_config.package_paths.clear();
    project_config
        .package_paths
        .insert("qsltd-bin".to_string(), dir.join("Cargo.toml").to_string_lossy().to_string());
    project_config.git.push = Some(false);

    let mut manager =
        VersionManager::new(project_config, &dir, ProjectType::Rust).unwrap();

    // pre-patch on prerelease version → beta.1
    let next = manager
        .calculate_new_version("0.0.22-beta.0", ReleaseType::PrePatch)
        .unwrap();
    assert_eq!(next, "0.0.22-beta.1");

    let options = UpdateOptions {
        dry_run: false,
        auto_commit: Some(true),
        push: Some(false),
        tag: Some(true),
        changelog: Some(true),
        ..Default::default()
    };

    let result = manager.update_version("qsltd-bin", ReleaseType::PrePatch, &options);
    assert!(result.success, "error: {:?}", result.error);

    let cargo = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
    assert!(cargo.contains("version = \"0.0.22-beta.1\""), "cargo: {}", cargo);
    assert!(cargo.contains("edition = \"2024\"")); // 格式保留

    let tag_out = Command::new("git").args(["tag"]).current_dir(&dir).output().unwrap();
    let tags = String::from_utf8_lossy(&tag_out.stdout);
    assert!(tags.contains("qsltd-bin@0.0.22-beta.1"), "tags: {}", tags);

    fs::remove_dir_all(&dir).ok();
}

/// 脏工作区 + allow_uncommitted=false → dry-run 不受影响，但真实更新需确认
#[test]
fn test_calculate_table() {
    let dir = temp_project("calc");
    fs::write(dir.join("package.json"), r#"{ "name": "t", "version": "1.0.0" }"#).unwrap();
    let config = load_config(&dir).unwrap();
    let manager = VersionManager::new(config, &dir, ProjectType::Node).unwrap();

    let cases = [
        (ReleaseType::Major, "2.0.0"),
        (ReleaseType::Minor, "1.1.0"),
        (ReleaseType::Patch, "1.0.1"),
        (ReleaseType::Next, "1.0.1"),
        (ReleaseType::Conventional, "1.0.1"),
        (ReleaseType::PrePatch, "1.0.1-beta.0"),
        (ReleaseType::PreMinor, "1.1.0-beta.0"),
        (ReleaseType::PreMajor, "2.0.0-beta.0"),
        (ReleaseType::AsIs, "1.0.0"),
    ];
    for (t, expected) in cases {
        assert_eq!(manager.calculate_new_version("1.0.0", t).unwrap(), expected, "type: {}", t);
    }
    // 预发布边界
    assert_eq!(manager.calculate_new_version("1.0.0-beta.0", ReleaseType::PrePatch).unwrap(), "1.0.0-beta.1");
    // pre-minor 在预发布版本上：preminor 结果 minor 位增大 → 直接采用（对齐原实现）
    assert_eq!(manager.calculate_new_version("1.0.0-beta.0", ReleaseType::PreMinor).unwrap(), "1.1.0-beta.0");
    assert_eq!(manager.calculate_new_version("1.1.0-beta.0", ReleaseType::PreMinor).unwrap(), "1.2.0-beta.0");
    fs::remove_dir_all(&dir).ok();
}

/// 交互式批量：git_commit_and_push 为每个更新包独立打 tag
/// 主包（pkg_key=default）用 v 前缀，子包用 name@version（对齐原版 gitCommitAndPush）
#[test]
fn test_git_commit_and_push_per_package_tags() {
    let dir = temp_project("perpkg-tag");
    git_init(&dir);
    fs::write(dir.join("package.json"), r#"{ "name": "mono-root", "version": "1.0.0" }"#).unwrap();
    fs::create_dir_all(dir.join("packages/cli")).unwrap();
    fs::write(dir.join("packages/cli/package.json"), r#"{ "name": "@mono/cli", "version": "2.0.0" }"#).unwrap();
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-m", "chore: init"]);

    // 模拟逐包 updateVersion(autoCommit=false) 后的状态：版本号已写入文件但尚未提交
    fs::write(dir.join("package.json"), r#"{ "name": "mono-root", "version": "1.0.1" }"#).unwrap();
    fs::write(dir.join("packages/cli/package.json"), r#"{ "name": "@mono/cli", "version": "2.0.1" }"#).unwrap();

    let mut manager = VersionManager::new(load_config(&dir).unwrap(), &dir, ProjectType::Node).unwrap();
    let updated = vec![
        UpdatedPackage {
            name: "mono-root".to_string(),
            old_version: "1.0.0".to_string(),
            new_version: "1.0.1".to_string(),
            pkg_key: "default".to_string(),
        },
        UpdatedPackage {
            name: "@mono/cli".to_string(),
            old_version: "2.0.0".to_string(),
            new_version: "2.0.1".to_string(),
            pkg_key: "cli".to_string(),
        },
    ];

    manager.git_commit_and_push(false, Some(&updated), true);

    let tag_out = Command::new("git").args(["tag"]).current_dir(&dir).output().unwrap();
    let tags = String::from_utf8_lossy(&tag_out.stdout);
    assert!(tags.lines().any(|t| t == "v1.0.1"), "缺少主包 tag v1.0.1: {}", tags);
    assert!(
        tags.lines().any(|t| t == "@mono/cli@2.0.1"),
        "缺少子包 tag @mono/cli@2.0.1: {}",
        tags
    );

    // 确认两个包文件都被提交（工作区干净）
    let status_out = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&status_out.stdout).trim().is_empty(),
        "工作区应干净"
    );

    fs::remove_dir_all(&dir).ok();
}

/// 批量更新：第 2+ 个包的 tag 已存在时应中止（不能只校验首个包）
#[test]
fn test_batch_duplicate_tag_on_later_package() {
    let dir = temp_project("batch-dup-later");
    fs::write(dir.join("package.json"), r#"{ "name": "root", "version": "1.0.0" }"#).unwrap();
    fs::create_dir_all(dir.join("packages/cli")).unwrap();
    fs::write(dir.join("packages/cli/package.json"), r#"{ "name": "@mono/cli", "version": "2.0.0" }"#).unwrap();
    fs::write(
        dir.join(".rbump.config.toml"),
        "[packagePaths]\ndefault = \"package.json\"\ncli = \"packages/cli/package.json\"\n\n[git]\npush = false\n",
    )
    .unwrap();
    git_init(&dir);
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-m", "chore: init"]);
    // 子包的 patch 目标 tag 已存在；根包的 patch 目标 tag 不存在
    git(&dir, &["tag", "-a", "@mono/cli@2.0.1", "-m", "release"]);

    let mut manager = VersionManager::new(load_config(&dir).unwrap(), &dir, ProjectType::Node).unwrap();
    let options = UpdateOptions {
        dry_run: false,
        auto_commit: Some(false),
        push: Some(false),
        is_batch_mode: true,
        ..Default::default()
    };

    // default 在前、cli 在后：旧实现只校验首个包会漏掉 cli 的 tag 冲突
    let result = manager.update_version("all", ReleaseType::Patch, &options);
    assert!(!result.success, "子包 tag 冲突应导致批量更新失败");
    let err = result.error.unwrap_or_default();
    assert!(err.contains("已存在") && err.contains("@mono/cli"), "错误信息不符: {}", err);

    // 根包版本不应被改动（校验在中止前已遍历，但写入应已中止）
    let root_pkg: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("package.json")).unwrap()).unwrap();
    assert_eq!(root_pkg["version"], "1.0.0", "批量中止后根包版本不应改变");

    fs::remove_dir_all(&dir).ok();
}
