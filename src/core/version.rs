use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

use anyhow::{anyhow, Result};

use crate::core::changelog::{infer_release_type, ChangelogManager};
use crate::core::git::GitManager;
use crate::core::provider::{project_type_for_path, provider_for_path, tag_name_for};
use crate::i18n::{self, tr};
use crate::types::*;
use crate::utils::logger;
use crate::utils::security;
use crate::utils::semver as sv;

/// 版本管理器（对齐原 VersionManager.ts）
pub struct VersionManager {
    pub config: Config,
    pub root_dir: std::path::PathBuf,
    pub package_paths: indexmap::IndexMap<String, String>,
    package_cache: HashMap<String, PackageInfo>,
    git_manager: GitManager,
    changelog_manager: ChangelogManager,
}

impl VersionManager {
    pub fn new(config: Config, root_dir: &Path) -> Result<Self> {
        let package_paths = config.package_paths.clone();
        if package_paths.is_empty() {
            return Err(anyhow!("{}", i18n::t().err_no_valid_packages));
        }
        Ok(VersionManager {
            config,
            root_dir: root_dir.to_path_buf(),
            package_paths,
            package_cache: HashMap::new(),
            git_manager: GitManager::new(root_dir),
            changelog_manager: ChangelogManager::new(root_dir),
        })
    }

    /// 统一的版本计算（对齐 calculateNewVersion）
    pub fn calculate_new_version(
        &self,
        current_version: &str,
        release_type: ReleaseType,
    ) -> Result<String> {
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
            ReleaseType::Conventional => self.conventional_version(current_version)?,
        };
        Ok(new_version)
    }

    /// conventional 类型的实际版本：读自上次 tag 以来的 commit 推断级别，无可发布 commit 时回退 patch。
    /// 预览菜单与正式版本计算共用此方法，避免两条路径结果不一致。
    pub fn conventional_version(&self, current_version: &str) -> Result<String> {
        let commits = self.git_manager.get_commits_since_last_tag();
        let messages: Vec<String> = commits.iter().map(|c| c.message.clone()).collect();
        let release_type = infer_release_type(&messages).unwrap_or(ReleaseType::Patch);
        self.calculate_new_version(current_version, release_type)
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
        let is_node_root =
            pkg_path.ends_with("package.json") && resolved_pkg_dir == resolved_root_dir;
        // 与 Node 主包判定保持一致：只有位于仓库根目录的 Cargo.toml 才算默认包，
        // 否则 workspace 子包（crates/*/Cargo.toml）会被误判为默认包并错误触发生成 CHANGELOG。
        let is_rust_root =
            pkg_path.ends_with("Cargo.toml") && resolved_pkg_dir == resolved_root_dir;

        let is_single_package_mode = self.config.package_paths.len() == 1;
        let is_path_mode_root = is_single_package_mode && is_node_root;

        is_default_key || (is_node_root && !is_path_mode_root) || is_rust_root
    }

    pub fn get_package_info(&mut self, pkg_path: &str) -> Result<PackageInfo> {
        if let Some(cached) = self.package_cache.get(pkg_path) {
            return Ok(cached.clone());
        }
        let full_path = crate::utils::path::resolve(&self.root_dir, pkg_path);
        let pkg = provider_for_path(pkg_path)
            .get_package_info(&full_path)
            .map_err(|e| {
                anyhow!(
                    "{}",
                    tr!(i18n::t().err_read_failed,
                "path" => pkg_path, "detail" => e.to_string())
                )
            })?;
        self.package_cache.insert(pkg_path.to_string(), pkg.clone());
        Ok(pkg)
    }

    fn save_package_info(&mut self, pkg_path: &str, pkg: &PackageInfo) -> Result<()> {
        if !security::validate_path(pkg_path, &self.root_dir) {
            return Err(anyhow!(
                "{}",
                tr!(i18n::t().err_unsafe_path,
                "path" => pkg_path)
            ));
        }
        let full_path = crate::utils::path::resolve(&self.root_dir, pkg_path);
        provider_for_path(pkg_path)
            .update_version(&full_path, &pkg.version)
            .map_err(|e| {
                anyhow!(
                    "{}",
                    tr!(i18n::t().err_write_failed,
                "path" => pkg_path, "detail" => e.to_string())
                )
            })?;
        self.package_cache.insert(pkg_path.to_string(), pkg.clone());
        Ok(())
    }

    pub fn get_package_version(&mut self, pkg_name: &str) -> Option<String> {
        let pkg_path = self.package_paths.get(pkg_name)?.clone();
        self.get_package_info(&pkg_path).ok().map(|p| p.version)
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
            .ok_or_else(|| {
                anyhow!(
                    "{}",
                    tr!(i18n::t().err_invalid_package, "name" => package_name)
                )
            })?
            .clone();
        let pkg = self.get_package_info(&pkg_path)?;

        let new_version = match custom_version {
            Some(custom) => {
                if !sv::is_valid_version(custom) {
                    return Err(anyhow!(
                        "{}",
                        tr!(i18n::t().err_invalid_custom, "version" => custom)
                    ));
                }
                custom.to_string()
            }
            None => self
                .calculate_new_version(&pkg.version, release_type)
                .map_err(|e| {
                    anyhow!(
                        "{}",
                        tr!(i18n::t().err_version_calc, "detail" => e.to_string())
                    )
                })?,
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
        let auto_commit = options
            .auto_commit
            .unwrap_or_else(|| self.config.git.auto_commit());
        let push = options.push.unwrap_or_else(|| self.config.git.push());
        let changelog = options
            .changelog
            .unwrap_or_else(|| self.config.git.changelog());
        let tag_prefix = options
            .tag_prefix
            .clone()
            .unwrap_or_else(|| self.config.git.tag_prefix().to_string());

        let mut packages: Vec<PreviewPackage> = vec![];

        let targets: Vec<(String, ReleaseType, Option<String>)> = if pkg_name == "all" {
            if let Some(selections) = &options.package_version_selections {
                // 按配置声明顺序处理（与 JS 对象语义一致）
                self.package_paths
                    .keys()
                    .filter_map(|name| {
                        selections
                            .get(name)
                            .map(|sel| (name.clone(), sel.r#type, sel.custom_version.clone()))
                    })
                    .collect()
            } else {
                self.package_paths
                    .keys()
                    .map(|name| (name.clone(), release_type, options.custom_version.clone()))
                    .collect()
            }
        } else {
            vec![(
                pkg_name.to_string(),
                release_type,
                options.custom_version.clone(),
            )]
        };

        for (name, rtype, custom) in targets {
            let (pkg, new_version) = self.resolve_new_version(&name, rtype, custom.as_deref())?;
            let is_default_package = self.is_default_package(&name);
            let pkg_path = self
                .package_paths
                .get(&name)
                .ok_or_else(|| anyhow!("{}", tr!(i18n::t().err_invalid_package, "name" => name)))?;
            let tag_name = tag_name_for(
                project_type_for_path(pkg_path),
                &pkg.name,
                &new_version,
                is_default_package,
                &tag_prefix,
            );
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
        let auto_commit = options
            .auto_commit
            .unwrap_or_else(|| self.config.git.auto_commit());
        let tag = options.tag.unwrap_or_else(|| self.config.git.tag());
        let tag_prefix = options
            .tag_prefix
            .clone()
            .unwrap_or_else(|| self.config.git.tag_prefix().to_string());

        let mut result = UpdateResult::default();

        let target = if pkg_name == "all" {
            i18n::t().target_all.to_string()
        } else {
            tr!(i18n::t().target_package, "name" => pkg_name)
        };
        logger::info(&tr!(i18n::t().info_updating, "target" => target));

        let outcome = self.update_version_inner(pkg_name, release_type, options, &mut result);

        if let Err(e) = outcome {
            logger::error(&tr!(i18n::t().err_update_failed, "detail" => e.to_string()));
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

            let first_pkg_path = self
                .package_paths
                .get(&first.pkg_key)
                .map(String::as_str)
                .unwrap_or("");
            let tag_name = tag_name_for(
                project_type_for_path(first_pkg_path),
                &first_name,
                &new_version,
                is_default_package,
                &tag_prefix,
            );

            if is_default_package {
                if let Err(e) = self.git_manager.commit_and_push(
                    &commit_message,
                    options.push.unwrap_or_else(|| self.config.git.push()),
                    tag,
                    Some(&new_version),
                    &tag_prefix,
                    Some(&tag_name),
                ) {
                    let detail = tr!(i18n::t().warn_git_op_failed, "detail" => e.to_string());
                    logger::warn(&detail);
                    result.error = Some(detail);
                }
            } else {
                // commit 失败属于关键步骤失败：必须写入 error，让调用方得到非零退出码。
                // 此时版本文件已经落盘，但不应再继续打 tag / push。
                match self
                    .git_manager
                    .add_files(&["-A"])
                    .and_then(|_| self.git_manager.commit(&commit_message))
                {
                    Ok(()) => {
                        if let Err(e) =
                            self.git_manager
                                .create_tag(&new_version, &tag_prefix, Some(&tag_name))
                        {
                            logger::warn(
                                &tr!(i18n::t().warn_tag_create_failed, "tag" => tag_name, "detail" => e.to_string()),
                            );
                        }

                        if options.push.unwrap_or_else(|| self.config.git.push()) {
                            if let Err(e) = self.git_manager.push(true) {
                                logger::warn(
                                    &tr!(i18n::t().warn_git_push_failed, "detail" => e.to_string()),
                                );
                            }
                        }
                    }
                    Err(e) => {
                        let detail = tr!(i18n::t().warn_git_op_failed, "detail" => e.to_string());
                        logger::warn(&detail);
                        result.error =
                            Some(tr!(i18n::t().err_git_commit_failed, "detail" => e.to_string()));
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
        let changelog = options
            .changelog
            .unwrap_or_else(|| self.config.git.changelog());

        // 计算目标集合
        let targets: Vec<(String, ReleaseType, Option<String>)> = if pkg_name == "all" {
            if let Some(selections) = &options.package_version_selections {
                // 按配置声明顺序处理（与 JS 对象语义一致）
                self.package_paths
                    .keys()
                    .filter_map(|name| {
                        selections
                            .get(name)
                            .map(|sel| (name.clone(), sel.r#type, sel.custom_version.clone()))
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
                return Err(anyhow!(
                    "{}",
                    tr!(i18n::t().err_invalid_package, "name" => pkg_name)
                ));
            }
            vec![(
                pkg_name.to_string(),
                release_type,
                options.custom_version.clone(),
            )]
        };

        if targets.is_empty() {
            return Err(anyhow!(
                "{}",
                tr!(i18n::t().err_invalid_package, "name" => pkg_name)
            ));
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

        // 发布命令必须在任何写入之前校验：非法命令应导致操作整体失败，
        // 而不是先把版本文件与 CHANGELOG 改掉再报错。
        if !dry_run && options.publish {
            for (name, _, _) in &targets {
                let pkg_path = self
                    .package_paths
                    .get(name)
                    .map(String::as_str)
                    .unwrap_or("");
                let publish_command = self
                    .config
                    .publish
                    .command(project_type_for_path(pkg_path))
                    .to_string();
                if !security::validate_command(&publish_command) {
                    return Err(anyhow!("Unsafe publish command: {}", publish_command));
                }
            }
        }

        // 第一遍：解析所有包的新版本并校验 tag 冲突。任何冲突都在写入前中止，
        // 避免批量更新中途失败导致"部分包版本已改、tag 却没打"的不一致状态。
        let mut resolved: Vec<(String, PackageInfo, String)> = Vec::new();
        for (name, rtype, custom) in &targets {
            let (pkg, new_version) = self.resolve_new_version(name, *rtype, custom.as_deref())?;

            if final_version.is_none() {
                final_version = Some(new_version.clone());
            }
            if !dry_run {
                let pkg_path = self
                    .package_paths
                    .get(name)
                    .map(String::as_str)
                    .unwrap_or("");
                let tag_name = tag_name_for(
                    project_type_for_path(pkg_path),
                    &pkg.name,
                    &new_version,
                    self.is_default_package(name),
                    &tag_prefix,
                );
                if self.git_manager.tag_exists(&tag_name) {
                    return Err(anyhow!(
                        "{}",
                        tr!(i18n::t().err_version_exists,
                        "name" => pkg.name, "version" => new_version, "tag" => tag_name)
                    ));
                }
            }
            resolved.push((name.clone(), pkg, new_version));
        }

        // 第二遍：全部校验通过后再写入文件
        for (name, pkg, new_version) in &resolved {
            if dry_run {
                logger::info(&tr!(i18n::t().info_dryrun_update,
                    "name" => pkg.name, "old" => pkg.version, "new" => new_version));
            } else {
                let updated_pkg = PackageInfo {
                    name: pkg.name.clone(),
                    version: new_version.clone(),
                };
                let path = self
                    .package_paths
                    .get(name)
                    .ok_or_else(|| {
                        anyhow!("{}", tr!(i18n::t().err_invalid_package, "name" => name))
                    })?
                    .clone();
                self.save_package_info(&path, &updated_pkg)?;
                logger::info(
                    &tr!(i18n::t().info_updated, "name" => pkg.name, "version" => new_version),
                );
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
                    logger::info(&tr!(i18n::t().info_skip_changelog, "name" => pkg_name));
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
                        let link = self
                            .git_manager
                            .get_commit_relative_path(&c.hash, custom_commit_path.as_deref());
                        url_fn_commits.push((c.hash.clone(), link));
                    }
                    let url_map: HashMap<String, Option<String>> =
                        url_fn_commits.into_iter().collect();
                    let lookup =
                        |hash: &str| -> Option<String> { url_map.get(hash).cloned().flatten() };

                    if let Err(e) = self.changelog_manager.update_changelog(
                        final_version,
                        &commits,
                        package_name.as_deref(),
                        Some(&lookup),
                    ) {
                        logger::warn(
                            &tr!(i18n::t().warn_changelog_failed, "detail" => e.to_string()),
                        );
                    }
                }
            }
        }

        // 发布（命令已在写入前统一校验；此处按包路径选对应生态的默认命令）
        if !dry_run && options.publish {
            for name in targets
                .iter()
                .map(|(name, _, _)| name.clone())
                .collect::<Vec<_>>()
            {
                let pkg_path = self
                    .package_paths
                    .get(&name)
                    .ok_or_else(|| {
                        anyhow!("{}", tr!(i18n::t().err_invalid_package, "name" => name))
                    })?
                    .clone();
                let publish_command = self
                    .config
                    .publish
                    .command(project_type_for_path(&pkg_path))
                    .to_string();
                let pkg = self.get_package_info(&pkg_path)?;
                let pkg_dir = crate::utils::path::resolve(&self.root_dir, &pkg_path)
                    .parent()
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| self.root_dir.clone());

                let progress =
                    logger::spinner(tr!(i18n::t().spinner_publishing, "name" => pkg.name));
                logger::debug(
                    &tr!(i18n::t().debug_exec, "cmd" => publish_command, "dir" => pkg_dir.display().to_string()),
                );

                let program = publish_command
                    .split_whitespace()
                    .next()
                    .unwrap_or(&publish_command)
                    .to_string();
                let status_result = Command::new(&program)
                    .args(publish_command.split_whitespace().skip(1))
                    .current_dir(&pkg_dir)
                    .status();
                if let Some(progress) = &progress {
                    progress.finish_and_clear();
                }
                let status = status_result.map_err(|e| {
                    anyhow!(
                        "{}",
                        tr!(i18n::t().err_start_publish, "detail" => e.to_string())
                    )
                })?;

                if !status.success() {
                    return Err(anyhow!(
                        "{}",
                        tr!(i18n::t().err_publish_failed, "name" => pkg.name, "code" => format!("{:?}", status.code()))
                    ));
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
            let first_version = updated
                .first()
                .map(|p| p.new_version.as_str())
                .unwrap_or("");
            configured.replace("{{newVersion}}", first_version)
        } else if pkg_name == "all" {
            let version_info = updated
                .iter()
                .map(|p| format!("{}@{}", p.name, p.new_version))
                .collect::<Vec<_>>()
                .join(", ");
            format!("chore: bump version for all packages\n\n{}", version_info)
        } else {
            let first_version = updated
                .first()
                .map(|p| p.new_version.as_str())
                .unwrap_or("");
            format!("chore: bump version for {} to v{}", pkg_name, first_version)
        }
    }

    /// 多包批量提交（对齐 gitCommitAndPush）
    pub fn git_commit_and_push(
        &mut self,
        push: bool,
        updated_packages: Option<&[UpdatedPackage]>,
        tag: bool,
        tag_prefix: &str,
    ) {
        let commit_message = "chore: bump versions for multiple packages";

        let Some(packages_slice) = updated_packages else {
            return;
        };
        if tag && !packages_slice.is_empty() {
            let packages = packages_slice.to_vec();
            if let Err(e) = self
                .git_manager
                .add_files(&["-A"])
                .and_then(|_| self.git_manager.commit(commit_message))
            {
                logger::warn(&tr!(i18n::t().warn_git_op_failed, "detail" => e.to_string()));
                return;
            }

            for pkg in &packages {
                // 与冲突检测、单包更新共用同一 tag 命名规则（含自定义前缀与 Rust 主包）
                let pkg_path = self
                    .package_paths
                    .get(&pkg.pkg_key)
                    .map(String::as_str)
                    .unwrap_or("");
                let tag_name = tag_name_for(
                    project_type_for_path(pkg_path),
                    &pkg.name,
                    &pkg.new_version,
                    self.is_default_package(&pkg.pkg_key),
                    tag_prefix,
                );
                // create_tag 内部已打印成功日志，此处仅处理失败分支，避免重复输出
                if let Err(e) =
                    self.git_manager
                        .create_tag(&pkg.new_version, tag_prefix, Some(&tag_name))
                {
                    logger::warn(
                        &tr!(i18n::t().warn_tag_create_pkg_failed, "name" => pkg.name, "detail" => e.to_string()),
                    );
                }
            }

            if push {
                if let Err(e) = self.git_manager.push(true) {
                    logger::warn(&tr!(i18n::t().warn_git_push_failed, "detail" => e.to_string()));
                }
            }
        } else if let Err(e) =
            self.git_manager
                .commit_and_push(commit_message, push, false, None, "v", None)
        {
            logger::warn(&tr!(i18n::t().warn_git_op_failed, "detail" => e.to_string()));
        }
    }
}
