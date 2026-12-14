use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;

use rbump::cli::args::Cli;
use rbump::cli::errors::{batch_exit_code, display_error};
use rbump::cli::interactive::{confirm_continue, select_version_interactive};
use rbump::core::git::GitManager;
use rbump::core::provider::{VersionProvider, NodeVersionProvider, RustVersionProvider};
use rbump::core::version::VersionManager;
use rbump::types::*;
use rbump::{config, utils};

fn main() -> ExitCode {
    // console 在 Windows 当前版本不检查 NO_COLOR / CLICOLOR=0，这里显式兜底
    if std::env::var_os("NO_COLOR").is_some()
        || std::env::var("CLICOLOR").ok().as_deref() == Some("0")
    {
        console::set_colors_enabled(false);
        console::set_colors_enabled_stderr(false);
    }

    let cli = Cli::parse();
    utils::logger::set_verbose(cli.verbose);

    match run(cli) {
        Ok(code) => code,
        Err(e) => {
            display_error(&e);
            ExitCode::from(1)
        }
    }
}

fn run(mut cli: Cli) -> anyhow::Result<ExitCode> {
    let cwd = std::env::current_dir()?;

    // 智能解析：单个位置参数是版本类型时（如 `rbump patch`），视为类型而非包名
    if cli.r#type.is_none() {
        if let Some(p) = &cli.package {
            if !utils::path::is_path_like(p) {
                if let Ok(t) = p.parse::<ReleaseType>() {
                    cli.r#type = Some(t);
                    cli.package = None;
                }
            }
        }
    }

    // ── Rust 模式（--rust）────────────────────────────────────────────
    if cli.rust {
        return run_rust_mode(cli, &cwd);
    }

    // ── 路径模式（首个参数是路径）─────────────────────────────────────
    let path_mode = cli
        .package
        .as_deref()
        .map(|a| !a.is_empty() && utils::path::is_path_like(a))
        .unwrap_or(false);
    if path_mode {
        let arg = cli.package.clone().unwrap_or_default();
        return run_path_mode(cli, &cwd, &arg);
    }

    // ── 配置模式（默认）───────────────────────────────────────────────
    run_config_mode(cli, &cwd)
}

/// 脏工作区检查：确认或中止
fn ensure_clean_or_confirm(cli: &Cli, root_dir: &Path) -> anyhow::Result<()> {
    let git_manager = GitManager::new(root_dir);
    if !git_manager.has_uncommitted_changes() {
        return Ok(());
    }

    if cli.allow_uncommitted {
        utils::logger::warn("警告: 存在未提交的 Git 更改，您选择了忽略此检查。请注意这可能导致不一致的版本状态。");
        return Ok(());
    }

    // dry-run 不落盘，仅提示不阻断
    if cli.dry_run {
        utils::logger::warn("警告: 检测到未提交的 Git 更改（dry-run 模式不会实际写入，继续预览）");
        return Ok(());
    }

    utils::logger::warn("警告: 检测到未提交的 Git 更改");

    // 非交互环境（stdin 非 TTY）：默认中止
    if !std::io::stdin().is_terminal() {
        anyhow::bail!(
            "存在未提交的 Git 更改。使用 --allow-uncommitted/-u 忽略检查，或先提交/暂存更改"
        );
    }

    if !confirm_continue(cli.dry_run)? {
        utils::logger::info("操作已取消");
        std::process::exit(0);
    }

    Ok(())
}

fn build_update_options(cli: &Cli, config: &Config) -> UpdateOptions {
    UpdateOptions {
        dry_run: cli.dry_run || config.defaults.dry_run.unwrap_or(false),
        verbose: cli.verbose || config.defaults.verbose.unwrap_or(false),
        custom_version: cli.custom.clone(),
        auto_commit: Some(cli.effective_auto_commit(config)),
        push: Some(cli.effective_push(config)),
        publish: cli.publish || config.defaults.publish.unwrap_or(false),
        tag: Some(cli.effective_tag(config)),
        tag_prefix: Some(cli.effective_tag_prefix(config)),
        changelog: Some(cli.effective_changelog(config)),
        is_batch_mode: false,
        package_version_selections: None,
    }
}

/// 渲染预览（对齐 renderPreview）
fn render_preview(preview: &PreviewResult) {
    use comfy_table::{presets::UTF8_FULL_CONDENSED, Table};

    utils::logger::heading("rbump · dry-run");
    utils::logger::muted("以下操作将被执行（未实际写入）\n");

    for pkg in &preview.packages {
        let changelog = if pkg.changelog_enabled {
            "是"
        } else if pkg.is_default_package {
            "否（配置禁用）"
        } else {
            "跳过（子包）"
        };

        let mut table = Table::new();
        table.load_preset(UTF8_FULL_CONDENSED);
        table.set_header(vec!["项目", "值"]);
        table.add_row(vec!["包", &pkg.name]);
        table.add_row(vec!["当前版本", &pkg.old_version]);
        table.add_row(vec!["新版本", &pkg.new_version]);
        table.add_row(vec!["Tag", &pkg.tag_name]);
        table.add_row(vec!["CHANGELOG", changelog]);
        println!("{table}\n");
    }

    let yes_no = |value: bool| if value { "是" } else { "否" };
    let mut summary = Table::new();
    summary.load_preset(UTF8_FULL_CONDENSED);
    summary.set_header(vec!["选项", "值"]);
    summary.add_row(vec!["Git commit", yes_no(preview.auto_commit)]);
    summary.add_row(vec!["Git push", yes_no(preview.push)]);
    summary.add_row(vec!["Publish", yes_no(preview.publish)]);
    println!("{summary}\n");

    utils::logger::success("以上为预览，未执行任何实际操作");
}

/// 执行更新（dry-run 走预览，否则执行并汇报）
fn execute_update(
    cli: &Cli,
    manager: &mut VersionManager,
    package: &str,
    release_type: ReleaseType,
    options: UpdateOptions,
) -> anyhow::Result<ExitCode> {
    if cli.dry_run {
        let preview = manager.preview_update(package, release_type, &options)?;
        render_preview(&preview);
        return Ok(ExitCode::SUCCESS);
    }

    let result = manager.update_version(package, release_type, &options);

    if !result.success {
        if let Some(err) = &result.error {
            display_error(&anyhow::anyhow!(err.clone()));
            return Ok(ExitCode::from(1));
        }
    }

    if !result.published_packages.is_empty() {
        utils::logger::success(&format!("已发布: {}", result.published_packages.join(", ")));
    }
    utils::logger::success("版本更新完成");
    Ok(ExitCode::SUCCESS)
}

/// Rust 项目模式
fn run_rust_mode(mut cli: Cli, cwd: &Path) -> anyhow::Result<ExitCode> {
    let root_dir: PathBuf = match &cli.package {
        Some(p) if utils::path::is_path_like(p) && !p.is_empty() => {
            let resolved = utils::path::resolve(cwd, p);
            if !resolved.is_dir() {
                anyhow::bail!("路径 \"{}\" 不存在", p);
            }
            utils::logger::info(&format!("切换到项目路径: {}", resolved.display()));
            resolved
        }
        _ => cwd.to_path_buf(),
    };

    let cargo_toml = root_dir.join("Cargo.toml");
    if !cargo_toml.is_file() {
        anyhow::bail!("Cargo.toml 文件不存在于路径 \"{}\"\n💡 请确保指定的路径是 Rust 项目根目录", root_dir.display());
    }

    let provider = RustVersionProvider;
    let info = provider.get_package_info(&cargo_toml)?;
    let package_name = if info.name.is_empty() { "rust".to_string() } else { info.name };

    // rust 模式同样读取目标目录的配置；packagePaths 由 Cargo.toml 覆盖为单包，
    // 其余 defaults / git / publish 配置继续生效。
    let mut project_config = config::load_config_for_path_mode(&root_dir)?;
    project_config.package_paths.clear();
    project_config
        .package_paths
        .insert(package_name.clone(), cargo_toml.to_string_lossy().to_string());
    project_config.git.auto_commit = Some(cli.effective_auto_commit(&project_config));
    project_config.git.push = Some(cli.effective_push(&project_config));
    project_config.git.tag = Some(cli.effective_tag(&project_config));
    project_config.git.changelog = Some(cli.effective_changelog(&project_config));
    project_config.defaults.release_type = Some(ReleaseType::Patch);

    if !cli.dry_run && project_config.defaults.dry_run == Some(true) {
        cli.dry_run = true;
    }
    if !cli.publish && project_config.defaults.publish == Some(true) {
        cli.publish = true;
    }

    // 展示覆盖后的实际配置，且先于脏工作区检查返回（与路径模式一致）。
    if cli.show_config {
        show_config(&project_config);
        return Ok(ExitCode::SUCCESS);
    }

    ensure_clean_or_confirm(&cli, &root_dir)?;

    let mut manager = VersionManager::new(project_config.clone(), &root_dir)?;

    let current_version = manager
        .get_package_version(&package_name)
        .ok_or_else(|| anyhow::anyhow!("Cargo.toml 文件中未找到 [package] 部分的 version 字段"))?;

    let (release_type, custom) = resolve_selection(&cli, &project_config, &manager, &package_name, &current_version)?;

    let mut options = build_update_options(&cli, &project_config);
    options.custom_version = custom.or(options.custom_version);

    execute_update(&cli, &mut manager, &package_name, release_type, options)
}

/// 路径模式
fn run_path_mode(mut cli: Cli, cwd: &Path, path_arg: &str) -> anyhow::Result<ExitCode> {
    let resolved = utils::path::resolve(cwd, path_arg);
    if !resolved.is_dir() {
        anyhow::bail!("路径 \"{}\" 不存在", path_arg);
    }
    utils::logger::info(&format!("切换到项目路径: {}", resolved.display()));

    if cli.rust {
        // 带 -r 的路径模式等价于 rust 模式
        return run_rust_mode(cli, cwd);
    }

    let pkg_json = resolved.join("package.json");
    if !pkg_json.is_file() {
        anyhow::bail!(
            "路径 \"{}\" 中不存在 package.json\n💡 请确保指定的路径是一个有效的 Node.js 项目目录（Rust 项目请加 -r）",
            path_arg
        );
    }

    let provider = NodeVersionProvider;
    let info = provider.get_package_info(&pkg_json)?;
    let package_name = if info.name.is_empty() { "default".to_string() } else { info.name };

    // 加载目标目录的配置，然后覆盖 packagePaths 为单包
    // 路径模式允许配置只写 defaults / git / publish，不强制 packagePaths
    let mut project_config = config::load_config_for_path_mode(&resolved)?;
    if !cli.dry_run && project_config.defaults.dry_run == Some(true) {
        cli.dry_run = true;
    }
    if !cli.publish && project_config.defaults.publish == Some(true) {
        cli.publish = true;
    }
    project_config.package_paths.clear();
    project_config
        .package_paths
        .insert(package_name.clone(), pkg_json.to_string_lossy().to_string());

    // show-config 在 Node 路径模式下同样生效：展示覆盖后的实际配置，
    // 且先于脏工作区检查返回，避免与版本更新流程耦合。
    if cli.show_config {
        show_config(&project_config);
        return Ok(ExitCode::SUCCESS);
    }

    ensure_clean_or_confirm(&cli, &resolved)?;

    let mut manager = VersionManager::new(project_config.clone(), &resolved)?;

    let current_version = manager
        .get_package_version(&package_name)
        .ok_or_else(|| anyhow::anyhow!("package.json 中未找到 version 字段"))?;

    let (release_type, custom) = resolve_selection(&cli, &project_config, &manager, &package_name, &current_version)?;

    let mut options = build_update_options(&cli, &project_config);
    options.custom_version = custom.or(options.custom_version);

    execute_update(&cli, &mut manager, &package_name, release_type, options)
}

/// 配置模式（默认入口）
fn run_config_mode(cli: Cli, cwd: &Path) -> anyhow::Result<ExitCode> {
    let config = config::load_config(cwd)?;

    if cli.show_config {
        show_config(&config);
        return Ok(ExitCode::SUCCESS);
    }

    // 合并 defaults
    let mut cli = cli;
    if !cli.dry_run && config.defaults.dry_run == Some(true) {
        cli.dry_run = true;
    }
    if !cli.publish && config.defaults.publish == Some(true) {
        cli.publish = true;
    }

    let package_names: Vec<String> = config.package_paths.keys().cloned().collect();

    // 确定目标包
    let package = match cli.package.clone().as_deref() {
        Some("all") => "all".to_string(),
        Some(p) => {
            if package_names.contains(&p.to_string()) {
                p.to_string()
            } else {
                // 可能是目录（含 package.json 但未走路径模式判定，如相对名目录）
                let resolved = utils::path::resolve(cwd, p);
                let pkg_json = resolved.join("package.json");
                if resolved.is_dir() && pkg_json.is_file() {
                    return run_path_mode(cli, cwd, p);
                }
                anyhow::bail!(
                    "无效的包名: {}\n可用的包名: {} 或使用 \"all\" 更新所有包",
                    p,
                    package_names.join(", ")
                );
            }
        }
        None => {
            if package_names.contains(&"default".to_string()) {
                "default".to_string()
            } else if package_names.len() == 1 {
                package_names[0].clone()
            } else {
                anyhow::bail!(
                    "未指定包名\n可用的包名: {} 或使用 \"all\" 更新所有包",
                    package_names.join(", ")
                );
            }
        }
    };

    ensure_clean_or_confirm(&cli, cwd)?;

    // 生态类型按每个包路径判定（见 provider::project_type_for_path），不再全局推断
    let mut manager = VersionManager::new(config.clone(), cwd)?;

    let default_release_type = config.defaults.release_type.unwrap_or(ReleaseType::Patch);

    if package == "all" {
        return run_batch_all(&cli, &mut manager, &config, default_release_type);
    }

    let current_version = manager
        .get_package_version(&package)
        .ok_or_else(|| anyhow::anyhow!("读取文件失败 {}", package))?;

    let (release_type, custom) = resolve_selection(&cli, &config, &manager, &package, &current_version)?;

    let mut options = build_update_options(&cli, &config);
    options.custom_version = custom.or(options.custom_version);

    execute_update(&cli, &mut manager, &package, release_type, options)
}

/// 批量更新所有包
fn run_batch_all(
    cli: &Cli,
    manager: &mut VersionManager,
    config: &Config,
    default_release_type: ReleaseType,
) -> anyhow::Result<ExitCode> {
    let package_names: Vec<String> = manager.package_paths.keys().cloned().collect();

    // 交互式逐包选择（未指定类型）：对齐原版 selectAllVersionsInteractive +
    // 逐包 updateVersion(autoCommit=false) + gitCommitAndPush 每包独立 tag。
    if cli.r#type.is_none() && cli.custom.is_none() {
        // 非交互环境（stdin 非 TTY）：逐包 dialoguer 无法工作，显式报错而非抛底层 IO 错误
        if !std::io::stdin().is_terminal() {
            anyhow::bail!(
                "批量更新未指定版本类型。非交互环境请显式传入类型（如 rbump all patch）或使用 --custom <版本>"
            );
        }

        let mut selections: std::collections::HashMap<String, VersionSelection> =
            std::collections::HashMap::new();
        for name in &package_names {
            if let Some(version) = manager.get_package_version(name) {
                let conventional_version = manager.conventional_version(&version)?;
                let selection =
                    select_version_interactive(config, name, &version, Some(&conventional_version))?;
                selections.insert(name.clone(), selection);
            }
        }

        // dry-run：沿用一次性预览展示所有包的变更
        if cli.dry_run {
            let mut options = build_update_options(cli, config);
            options.is_batch_mode = true;
            options.package_version_selections = Some(selections);
            let preview = manager.preview_update("all", default_release_type, &options)?;
            render_preview(&preview);
            return Ok(ExitCode::SUCCESS);
        }

        // 逐包更新（不自动提交），收集每个包的更新结果
        let mut base_options = build_update_options(cli, config);
        base_options.is_batch_mode = true;
        base_options.auto_commit = Some(false);
        base_options.push = Some(false);

        let mut updated_packages: Vec<UpdatedPackage> = Vec::new();
        let mut errors = 0usize;
        let total = package_names.len();
        let progress = utils::logger::spinner("批量更新中...".to_string());
        for (index, name) in package_names.iter().enumerate() {
            let Some(selection) = selections.get(name) else {
                continue;
            };
            if let Some(progress) = &progress {
                progress.set_message(format!("更新 {}/{}: {}", index + 1, total, name));
            }
            let mut opts = base_options.clone();
            opts.custom_version = selection.custom_version.clone();
            let result = manager.update_version(name, selection.r#type, &opts);
            if result.success {
                updated_packages.extend(result.updated_packages);
            } else {
                errors += 1;
                if let Some(err) = &result.error {
                    display_error(&anyhow::anyhow!(err.clone()));
                }
            }
        }
        if let Some(progress) = &progress {
            progress.finish_and_clear();
        }

        if errors > 0 {
            utils::logger::warn(&format!("批量更新完成，但有 {} 个包更新失败", errors));
        }

        // 统一提交，并为每个更新包独立打 tag（主包 v<ver>，子包 name@ver）
        if cli.effective_auto_commit(config) && !updated_packages.is_empty() {
            manager.git_commit_and_push(
                cli.effective_push(config),
                Some(&updated_packages),
                cli.effective_tag(config),
                &cli.effective_tag_prefix(config),
            );
        }

        // 部分包失败时返回非零退出码，让 CI 能识别批量更新的失败（P2-3）。
        // 成功的包已正常提交，此处只影响进程退出状态与收尾文案。
        if errors == 0 {
            utils::logger::success("所有包版本更新完成");
        }
        return Ok(ExitCode::from(batch_exit_code(errors)));
    }

    // 显式类型（如 rbump all patch）：保持一次性批量更新，与原版单 tag 行为一致
    let mut options = build_update_options(cli, config);
    options.is_batch_mode = true;

    if cli.dry_run {
        let preview = manager.preview_update("all", default_release_type, &options)?;
        render_preview(&preview);
        return Ok(ExitCode::SUCCESS);
    }

    let progress = utils::logger::spinner("批量更新中...".to_string());
    let result = manager.update_version("all", default_release_type, &options);
    if let Some(progress) = &progress {
        progress.finish_and_clear();
    }

    if !result.success {
        if let Some(err) = &result.error {
            display_error(&anyhow::anyhow!(err.clone()));
            return Ok(ExitCode::from(1));
        }
    }

    if !result.published_packages.is_empty() {
        utils::logger::success(&format!("已发布: {}", result.published_packages.join(", ")));
    }
    utils::logger::success("所有包版本更新完成");
    Ok(ExitCode::SUCCESS)
}

/// 从 CLI 参数或交互式选择中确定版本类型与自定义版本
fn resolve_selection(
    cli: &Cli,
    config: &Config,
    manager: &VersionManager,
    package_name: &str,
    current_version: &str,
) -> anyhow::Result<(ReleaseType, Option<String>)> {
    if let Some(custom) = &cli.custom {
        return Ok((ReleaseType::AsIs, Some(custom.clone())));
    }
    if let Some(t) = cli.r#type {
        return Ok((t, None));
    }
    // 交互式选择
    if !std::io::stdin().is_terminal() {
        anyhow::bail!(
            "未指定版本类型。非交互环境请显式传入类型（如 patch）或使用 --custom <版本>"
        );
    }
    let conventional_version = manager.conventional_version(current_version)?;
    let selection = select_version_interactive(
        config,
        package_name,
        current_version,
        Some(&conventional_version),
    )?;
    Ok((selection.r#type, selection.custom_version))
}

/// 打印当前配置（对齐 --show-config）
fn show_config(config: &Config) {
    use comfy_table::{presets::UTF8_FULL_CONDENSED, Table};

    utils::logger::heading("rbump · 当前配置");

    let config_path = match &config.used_config_path {
        Some(p) => p.to_string_lossy().to_string(),
        None => "(默认配置)".to_string(),
    };

    let mut basic = Table::new();
    basic
        .load_preset(UTF8_FULL_CONDENSED)
        .set_header(vec!["项", "值"])
        .add_row(vec!["配置文件", &config_path]);

    for (name, path) in &config.package_paths {
        basic.add_row(vec!["包路径", &format!("{} = {}", name, path)]);
    }

    basic.add_row(vec![
        "releaseType",
        config.defaults.release_type.map(|t| t.as_str()).unwrap_or("patch"),
    ]);
    for (label, value) in [
        ("dryRun", config.defaults.dry_run.unwrap_or(false)),
        ("verbose", config.defaults.verbose.unwrap_or(false)),
        ("allowUncommitted", config.defaults.allow_uncommitted.unwrap_or(false)),
        ("publish", config.defaults.publish.unwrap_or(false)),
        ("commit", config.git.auto_commit()),
        ("push", config.git.push()),
        ("tag", config.git.tag()),
        ("changelog", config.git.changelog()),
    ] {
        basic.add_row(vec![label, if value { "是" } else { "否" }]);
    }
    basic.add_row(vec!["tagPrefix", config.git.tag_prefix()]);
    basic.add_row(vec!["commitMessage", config.git.commit_message()]);
    println!("{basic}\n");

    // 发布命令按每个包实际的项目类型显示；显式 command 为所有包共用
    let mut publish = Table::new();
    publish
        .load_preset(UTF8_FULL_CONDENSED)
        .set_header(vec!["包", "发布命令"]);
    for (name, path) in &config.package_paths {
        let project_type = rbump::core::provider::project_type_for_path(path);
        publish.add_row(vec![name, config.publish.command(project_type)]);
    }
    if config.package_paths.is_empty() {
        publish.add_row(vec!["(无包路径)", config.publish.command(ProjectType::Node)]);
    }
    println!("{publish}");
}
