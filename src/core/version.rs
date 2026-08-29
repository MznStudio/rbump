use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

use anyhow::{anyhow, Result};

use crate::config;
use crate::core::changelog::ChangelogManager;
use crate::core::git::GitManager;
use crate::core::provider::{provider_for, VersionProvider};
use crate::types::*;
use crate::utils::logger;
use crate::utils::semver as sv;
use crate::utils::security;

/// 版本管理器（对齐原 VersionManager.ts）
pub struct VersionManager {
    pub config: Config,
    pub root_dir: std::path::PathBuf,
    pub package_paths: indexmap::IndexMap<String, String>,
    pub project_type: ProjectType,
    package_cache: HashMap<String, PackageInfo>,
    git_manager: GitManager,
    changelog_manager: ChangelogManager,
    version_provider: Box<dyn VersionProvider>,
}

impl VersionManager {
    pub fn new(config: Config, root_dir: &Path, project_type: ProjectType) -> Result<Self> {
        let package_paths = config.package_paths.clone();
        if package_paths.is_empty() {
            return Err(anyhow!("Invalid config: no valid package paths"));
        }
        let version_provider = provider_for(project_type);
        Ok(VersionManager {
            config,
            root_dir: root_dir.to_path_buf(),
            package_paths,
            project_type,
            package_cache: HashMap::new(),
            git_manager: GitManager::new(root_dir),
            changelog_manager: ChangelogManager::new(root_dir),
            version_provider,
        })
    }

    /// 统一的版本计算（对齐 calculateNewVersion）
    pub fn calculate_new_version(&self, current_version: &str, release_type: ReleaseType) -> Result<String> {
        let new_version = match release_type {
            ReleaseType::Major => sv::inc_major(current_version)?,
            ReleaseType::Minor => sv::inc_minor(current_version)?,
            ReleaseType::Patch => sv::inc_patch(current_version)?,
            ReleaseType::Next => sv::inc_patch(current_version)?,
            ReleaseType::PrePatch => {
                if sv::is_prerelease(current_version) {
                    sv::inc_prerelease(current_version, "beta")?
                } else {
                    sv::inc_prepatch(current_version, "beta")?
                }
            }
            ReleaseType::PreMinor => {
                if sv::is_prerelease(current_version) {
                    let current_minor = sv::get_minor(current_version).unwrap_or(0);
                    let potential = sv::inc_preminor(current_version, "beta")?;
                    if sv::get_minor(&potential).unwrap_or(0) > current_minor {
                        potential
                    } else {
                        sv::inc_prerelease(current_version, "beta")?
                    }
                } else {
                    sv::inc_preminor(current_version, "beta")?
                }
            }
            ReleaseType::PreMajor => {
                if sv::is_prerelease(current_version) {
                    let current_major = sv::get_major(current_version).unwrap_or(0);
                    let potential = sv::inc_premajor(current_version, "beta")?;
                    if sv::get_major(&potential).unwrap_or(0) > current_major {
                        potential
                    } else {
                        sv::inc_prerelease(current_version, "beta")?
                    }
                } else {
                    sv::inc_premajor(current_version, "beta")?
                }
            }
            ReleaseType::AsIs => current_version.to_string(),
            ReleaseType::Conventional => sv::inc_patch(current_version)?,
        };
        Ok(new_version)
    }

    /// 是否为默认包（对齐 _isDefaultPackage）
    fn is_default_package(&self, pkg_key: &str) -> bool {
        let Some(pkg_path) = self.config.package_paths.get(pkg_key) else {
            return false;
        };
        let is_default_key = pkg_key == "default";
        let resolved_pkg_path = crate::utils::path::resolve(&self.root_dir, pkg_path);
        let resolved_pkg_dir = resolved_pkg_path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| resolved_pkg_path.clone());
        let resolved_root_dir = crate::utils::path::clean_path(&self.root_dir);
        let is_node_root = pkg_path.ends_with("package.json") && resolved_pkg_dir == resolved_root_dir;
        let is_rust_root = pkg_path.contains("Cargo.toml");

        let is_single_package_mode = self.config.package_paths.len() == 1;
        let is_path_mode_root = is_single_package_mode && is_node_root;

        is_default_key || (is_node_root && !is_path_mode_root) || is_rust_root
    }

    pub fn get_package_info(&mut self, pkg_path: &str) -> Result<PackageInfo> {
        if let Some(cached) = self.package_cache.get(pkg_path) {
            return Ok(cached.clone());
        }
        let full_path = crate::utils::path::resolve(&self.root_dir, pkg_path);
        let pkg = self
            .version_provider
            .get_package_info(&full_path)
            .map_err(|e| anyhow!("读取文件失败 {}: {}", pkg_path, e))?;
        self.package_cache.insert(pkg_path.to_string(), pkg.clone());
        Ok(pkg)
    }

    fn save_package_info(&mut self, pkg_path: &str, pkg: &PackageInfo) -> Result<()> {
        if !security::validate_path(pkg_path, &self.root_dir) {
            return Err(anyhow!("不安全的文件路径: {}", pkg_path));
        }
        let full_path = crate::utils::path::resolve(&self.root_dir, pkg_path);
        self.version_provider
            .update_version(&full_path, &pkg.version)
            .map_err(|e| anyhow!("写入文件失败 {}: {}", pkg_path, e))?;
        self.package_cache.insert(pkg_path.to_string(), pkg.clone());
        Ok(())
    }

    pub fn get_package_version(&mut self, pkg_name: &str) -> Option<String> {
        let pkg_path = self.package_paths.get(pkg_name)?.clone();
        self.get_package_info(&pkg_path).ok().map(|p| p.version)
    }

    pub fn is_valid_version(&self, version: &str) -> bool {
        sv::is_valid_version(version)
    }

    pub fn get_version_diff(&self, old_version: &str, new_version: &str) -> Option<String> {
        if !sv::is_valid_version(old_version) || !sv::is_valid_version(new_version) {
            return None;
        }
        if sv::get_major(new_version).unwrap_or(0) > sv::get_major(old_version).unwrap_or(0) {
            return Some("major".to_string());
        }
        if sv::get_minor(new_version).unwrap_or(0) > sv::get_minor(old_version).unwrap_or(0) {
            return Some("minor".to_string());
        }
        if sv::get_patch(new_version).unwrap_or(0) > sv::get_patch(old_version).unwrap_or(0) {
            return Some("patch".to_string());
        }
        None
    }

    /// 计算单包新版本（供预览与交互选择复用）
    pub fn resolve_new_version(
        &mut self,
        package_name: &str,
        release_type: ReleaseType,
        custom_version: Option<&str>,
    ) -> Result<(PackageInfo, String)> {
        let pkg_path = self
            .package_paths
            .get(package_name)
            .ok_or_else(|| anyhow!("无效的包名: {}", package_name))?
            .clone();
        let pkg = self.get_package_info(&pkg_path)?;

        let new_version = match custom_version {
            Some(custom) => {
                if !sv::is_valid_version(custom) {
                    return Err(anyhow!("无效的自定义版本号: {}", custom));
                }
                custom.to_string()
            }
            None => self
                .calculate_new_version(&pkg.version, release_type)
                .map_err(|e| anyhow!("Version calculation failed: {}", e))?,
        };

        Ok((pkg, new_version))
    }

    /// 预览更新（对齐 previewUpdate）
    pub fn preview_update(
        &mut self,
        pkg_name: &str,
        release_type: ReleaseType,
        options: &UpdateOptions,
    ) -> Result<PreviewResult> {
        let auto_commit = options.auto_commit.unwrap_or_else(|| self.config.git.auto_commit());
        let push = options.push.unwrap_or_else(|| self.config.git.push());
        let changelog = options.changelog.unwrap_or_else(|| self.config.git.changelog());

        let mut packages: Vec<PreviewPackage> = vec![];

        let targets: Vec<(String, ReleaseType, Option<String>)> = if pkg_name == "all" {
            if let Some(selections) = &options.package_version_selections {
                // 按配置声明顺序处理（与 JS 对象语义一致）
                self.package_paths
                    .keys()
                    .filter_map(|name| {
                        selections.get(name).map(|sel| (name.clone(), sel.r#type, sel.custom_version.clone()))
                    })
                    .collect()
            } else {
                self.package_paths
                    .keys()
                    .map(|name| (name.clone(), release_type, options.custom_version.clone()))
                    .collect()
            }
        } else {
            vec![(pkg_name.to_string(), release_type, options.custom_version.clone())]
        };

        for (name, rtype, custom) in targets {
            let (pkg, new_version) = self.resolve_new_version(&name, rtype, custom.as_deref())?;
            let is_default_package = self.is_default_package(&name);
            let tag_name = self
                .version_provider
                .default_tag_format(&pkg.name, &new_version, is_default_package);
            packages.push(PreviewPackage {
                name: pkg.name.clone(),
                old_version: pkg.version.clone(),
                new_version,
                tag_name,
                changelog_enabled: changelog && is_default_package,
                is_default_package,
            });
        }

        Ok(PreviewResult {
            packages,
            auto_commit,
            push,
            publish: options.publish,
        })
    }

    /// 执行版本更新（对齐 updateVersion）
    pub fn update_version(
        &mut self,
        pkg_name: &str,
        release_type: ReleaseType,
        options: &UpdateOptions,
    ) -> UpdateResult {
        let dry_run = options.dry_run;
        let auto_commit = options.auto_commit.unwrap_or_else(|| self.config.git.auto_commit());
        let tag = options.tag.unwrap_or_else(|| self.config.git.tag());
        let tag_prefix = options
            .tag_prefix
            .clone()
            .unwrap_or_else(|| self.config.git.tag_prefix().to_string());

        let mut result = UpdateResult::default();

        logger::info(&format!(
            "正在更新 {}...",
            if pkg_name == "all" { "所有包".to_string() } else { format!("包 {}", pkg_name) }
        ));

        let outcome = self.update_version_inner(pkg_name, release_type, options, &mut result);

        if let Err(e) = outcome {
            logger::error(&format!("版本更新失败: {}", e));
            result.success = false;
            result.error = Some(e.to_string());
            return result;
        }

        if result.updated_packages.is_empty() {
            result.success = result.error.is_none();
        }

        // Git commit 和 tag
        if !dry_run && auto_commit && !result.updated_packages.is_empty() {
            let is_default_package = if pkg_name == "all" {
                self.package_paths
                    .keys()
                    .next()
                    .map(|k| self.is_default_package(k))
                    .unwrap_or(false)
            } else {
                self.is_default_package(pkg_name)
            };

            let commit_message = self.build_commit_message(pkg_name, &result.updated_packages);
            let first = &result.updated_packages[0];
            let new_version = first.new_version.clone();
            let first_name = first.name.clone();

            let tag_name = if tag_prefix != "v" {
                format!("{}{}", tag_prefix, new_version)
            } else {
                self.version_provider
                    .default_tag_format(&first_name, &new_version, is_default_package)
            };

            if is_default_package {
                if let Err(e) = self.git_manager.commit_and_push(
                    &commit_message,
                    options.push.unwrap_or_else(|| self.config.git.push()),
                    tag,
                    Some(&new_version),
                    &tag_prefix,
                    Some(&tag_name),
                ) {
                    logger::warn(&format!("Git 操作失败: {}", e));
                }
            } else {
                if let Err(e) = self.git_manager.add_files(&["-u"]).and_then(|_| self.git_manager.commit(&commit_message)) {
                    logger::warn(&format!("Git 操作失败: {}", e));
                    result.success = true;
                    return result;
                }

                if let Err(e) = self.git_manager.create_tag(&new_version, &tag_prefix, Some(&tag_name)) {
                    logger::warn(&format!("创建 tag {} 失败: {}", tag_name, e));
                }

                if options.push.unwrap_or_else(|| self.config.git.push()) {
                    if let Err(e) = self.git_manager.push(true) {
                        logger::warn(&format!("Git push 失败: {}", e));
                    }
                }
            }
        }

        result.success = result.error.is_none();
        result
    }

    fn update_version_inner(
        &mut self,
        pkg_name: &str,
        release_type: ReleaseType,
        options: &UpdateOptions,
        result: &mut UpdateResult,
    ) -> Result<()> {
        let dry_run = options.dry_run;
        let tag_prefix = options
            .tag_prefix
            .clone()
            .unwrap_or_else(|| self.config.git.tag_prefix().to_string());
        let changelog = options.changelog.unwrap_or_else(|| self.config.git.changelog());

        // 计算目标集合
        let targets: Vec<(String, ReleaseType, Option<String>)> = if pkg_name == "all" {
            if let Some(selections) = &options.package_version_selections {
                // 按配置声明顺序处理（与 JS 对象语义一致）
                self.package_paths
                    .keys()
                    .filter_map(|name| {
                        selections.get(name).map(|sel| (name.clone(), sel.r#type, sel.custom_version.clone()))
                    })
                    .collect()
            } else {
                self.package_paths
                    .keys()
                    .map(|name| (name.clone(), release_type, options.custom_version.clone()))
                    .collect()
            }
        } else {
            if !self.package_paths.contains_key(pkg_name) {
                return Err(anyhow!("无效的包名: {}", pkg_name));
            }
            vec![(pkg_name.to_string(), release_type, options.custom_version.clone())]
        };

        if targets.is_empty() {
            return Err(anyhow!("无效的包名: {}", pkg_name));
        }

        let mut final_version: Option<String> = None;
        let is_default_package = if pkg_name == "all" {
            self.package_paths
                .keys()
                .next()
                .map(|k| self.is_default_package(k))
                .unwrap_or(false)
        } else {
            self.is_default_package(pkg_name)
        };

        for (name, rtype, custom) in &targets {
            let (pkg, new_version) = self.resolve_new_version(name, *rtype, custom.as_deref())?;

            if final_version.is_none() {
                final_version = Some(new_version.clone());
                if !dry_run {
                    let check_name = if self.is_default_package(name) { None } else { Some(pkg.name.as_str()) };
                    if self.git_manager.check_version_exists(&new_version, &tag_prefix, check_name) {
                        return Err(anyhow!("版本 {} 已存在", new_version));
                    }
                }
            }

            if dry_run {
                logger::info(&format!(
                    "[dry-run] 将更新 {} 从 v{} 到 v{}",
                    pkg.name, pkg.version, new_version
                ));
            } else {
                let updated_pkg = PackageInfo {
                    name: pkg.name.clone(),
                    version: new_version.clone(),
                };
                let path = self
                    .package_paths
                    .get(name)
                    .ok_or_else(|| anyhow!("无效的包名: {}", name))?
                    .clone();
                self.save_package_info(&path, &updated_pkg)?;
                logger::info(&format!("已更新 {} 到 v{}", pkg.name, new_version));
            }

            result.updated_packages.push(UpdatedPackage {
                name: pkg.name.clone(),
                old_version: pkg.version.clone(),
                new_version: new_version.clone(),
                pkg_key: name.clone(),
            });
        }

        // 生成 CHANGELOG（仅 default 包或非批量模式）
        if !dry_run && changelog {
            if let Some(final_version) = &final_version {
                if options.is_batch_mode && !is_default_package {
                    logger::info(&format!("子包 {} 跳过 CHANGELOG 生成", pkg_name));
                } else {
                    let commits = self.git_manager.get_commits_since_last_tag();
                    let package_name = if is_default_package {
                        None
                    } else {
                        result.updated_packages.first().map(|p| p.name.clone())
                    };
                    let custom_commit_path = self.config.git.commit_path.clone();
                    // 需要 &mut git_manager 获取链接；先收集 commits（已做），再逐条生成链接
                    let mut url_fn_commits: Vec<(String, Option<String>)> = vec![];
                    for c in &commits {
                        let link = self.git_manager.get_commit_relative_path(&c.hash, custom_commit_path.as_deref());
                        url_fn_commits.push((c.hash.clone(), link));
                    }
                    let url_map: HashMap<String, Option<String>> = url_fn_commits.into_iter().collect();
                    let lookup = |hash: &str| -> Option<String> { url_map.get(hash).cloned().flatten() };

                    if let Err(e) = self.changelog_manager.update_changelog(
                        final_version,
                        &commits,
                        package_name.as_deref(),
                        Some(&lookup),
                    ) {
                        logger::warn(&format!("CHANGELOG 生成失败: {}", e));
                    }
                }
            }
        }

        // 发布
        if !dry_run && options.publish {
            let publish_command = self.config.publish.command(self.project_type).to_string();
            if !security::validate_command(&publish_command) {
                return Err(anyhow!("Unsafe publish command: {}", publish_command));
            }
            for name in targets.iter().map(|(name, _, _)| name.clone()).collect::<Vec<_>>() {
                let pkg_path = self
                    .package_paths
                    .get(&name)
                    .ok_or_else(|| anyhow!("无效的包名: {}", name))?
                    .clone();
                let pkg = self.get_package_info(&pkg_path)?;
                let pkg_dir = crate::utils::path::resolve(&self.root_dir, &pkg_path)
                    .parent()
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| self.root_dir.clone());

                logger::info(&format!("\n正在发布 {}...", pkg.name));
                logger::debug(&format!("执行: {} (目录: {})", publish_command, pkg_dir.display()));

                let program = publish_command.split_whitespace().next().unwrap_or(&publish_command).to_string();
                let status = Command::new(&program)
                    .args(publish_command.split_whitespace().skip(1))
                    .current_dir(&pkg_dir)
                    .status()
                    .map_err(|e| anyhow!("无法启动发布命令: {}", e))?;

                if !status.success() {
                    return Err(anyhow!("发布失败 {}: 退出码 {:?}", pkg.name, status.code()));
                }
                result.published_packages.push(pkg.name.clone());
            }
        }

        Ok(())
    }

    /// 构造 commit message（对齐原占位符/批量逻辑）
    fn build_commit_message(&self, pkg_name: &str, updated: &[UpdatedPackage]) -> String {
        let configured = self.config.git.commit_message();
        if configured != "chore: bump version to {{newVersion}}" {
            let first_version = updated.first().map(|p| p.new_version.as_str()).unwrap_or("");
            configured.replace("{{newVersion}}", first_version)
        } else if pkg_name == "all" {
            let version_info = updated
                .iter()
                .map(|p| format!("{}@{}", p.name, p.new_version))
                .collect::<Vec<_>>()
                .join(", ");
            format!("chore: bump version for all packages\n\n{}", version_info)
        } else {
            let first_version = updated.first().map(|p| p.new_version.as_str()).unwrap_or("");
            format!("chore: bump version for {} to v{}", pkg_name, first_version)
        }
    }

    /// 多包批量提交（对齐 gitCommitAndPush）
    pub fn git_commit_and_push(
        &mut self,
        push: bool,
        updated_packages: Option<&[UpdatedPackage]>,
        tag: bool,
    ) {
        let commit_message = "chore: bump versions for multiple packages";

        let Some(packages_slice) = updated_packages else {
            return;
        };
        if tag && !packages_slice.is_empty() {
            let packages = packages_slice.to_vec();
            if let Err(e) = self.git_manager.add_files(&["-u"]).and_then(|_| self.git_manager.commit(commit_message)) {
                logger::warn(&format!("Git 操作失败: {}", e));
                return;
            }

            for pkg in &packages {
                let is_main_package = pkg.pkg_key == "default";
                let tag_name = if is_main_package {
                    format!("{}{}", self.config.git.tag_prefix(), pkg.new_version)
                } else {
                    format!("{}@{}", pkg.name, pkg.new_version)
                };
                if let Err(e) = self.git_manager.create_tag(&pkg.new_version, self.config.git.tag_prefix(), Some(&tag_name)) {
                    logger::warn(&format!("为 {} 创建 tag 失败: {}", pkg.name, e));
                } else {
                    logger::success(&format!("已创建 tag: {}", tag_name));
                }
            }

            if push {
                if let Err(e) = self.git_manager.push(true) {
                    logger::warn(&format!("Git push 失败: {}", e));
                }
            }
        } else if let Err(e) = self.git_manager.commit_and_push(commit_message, push, false, None, "v", None) {
            logger::warn(&format!("Git 操作失败: {}", e));
        }
    }

    /// 重新加载配置（配置文件变更后）
    pub fn reload_config(&mut self) -> Result<()> {
        self.config = config::load_config(&self.root_dir)?;
        self.package_paths = self.config.package_paths.clone();
        self.package_cache.clear();
        Ok(())
    }
}
