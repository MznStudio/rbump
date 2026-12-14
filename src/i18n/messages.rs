//! 中英文消息表。
//!
//! 所有面向用户的文案集中在此，通过 `define_messages!` 宏让中英文并排定义，
//! 避免两份文案不同步。带参数的文案使用命名占位符 `{name}`，由 `crate::i18n::tr!`
//! 在运行时替换（Rust 的 `format!` 要求字面量模板，无法直接使用运行时模板）。

macro_rules! define_messages {
    ($( $key:ident => $zh:expr, $en:expr );* $(;)?) => {
        /// 全部用户可见文案。`'static str` 便于直接用于 clap / logger。
        #[allow(dead_code)]
        #[derive(Debug, Clone, Copy)]
        pub struct Messages {
            $( pub $key: &'static str, )*
        }

        pub static ZH: Messages = Messages { $( $key: $zh, )* };
        pub static EN: Messages = Messages { $( $key: $en, )* };
    };
}

define_messages! {
    // ── clap help ────────────────────────────────────────────────────────
    cli_about =>
        "rbump — 企业级版本管理工具（独立 Rust 实现）\n\n支持单包和 monorepo 场景；配置仅支持 .rbump.config.toml / .yaml",
        "rbump — Enterprise version manager (standalone Rust implementation)\n\nSupports single-package and monorepo scenarios; config supports .rbump.config.toml / .yaml only";

    cli_after_help =>
        "\n示例:\n  rbump components patch        # 将 components 包升级一个补丁版本\n  rbump all minor               # 将所有包升级一个小版本\n  rbump plugins major --dry-run # 试运行升级 plugins 包主版本\n  rbump core patch --no-push    # 更新版本并提交到本地，但不推送\n  rbump components patch --publish  # 更新版本并发布\n\n  # 路径模式（直接指定项目目录）\n  rbump ./packages/my-pkg       # 更新 ./packages/my-pkg 目录下的 package.json\n  rbump ../other-project minor  # 更新上级目录的项目\n\n  # Rust 项目模式（更新 Cargo.toml）\n  rbump --rust patch            # 更新当前目录 Rust 项目的补丁版本\n  rbump ./backend -r -d         # 试运行模式更新指定目录下的 Rust 项目\n\n配置: 仅支持 .rbump.config.toml / .rbump.config.yaml（可用 RBUMP_CONFIG 显式指定）\n",
        "\nExamples:\n  rbump components patch        # bump the components package by one patch\n  rbump all minor               # bump all packages by one minor\n  rbump plugins major --dry-run # dry-run a major bump of plugins\n  rbump core patch --no-push    # bump and commit locally without pushing\n  rbump components patch --publish  # bump and publish\n\n  # Path mode (point directly at a project directory)\n  rbump ./packages/my-pkg       # update package.json under ./packages/my-pkg\n  rbump ../other-project minor  # update the project in the parent directory\n\n  # Rust mode (update Cargo.toml)\n  rbump --rust patch            # patch-bump the Rust project in the current directory\n  rbump ./backend -r -d         # dry-run a Rust project in the given directory\n\nConfig: only .rbump.config.toml / .rbump.config.yaml (use RBUMP_CONFIG to override)\n";

    help_package =>
        "要更新的包名称、\"all\"（更新所有包）或项目目录路径",
        "Package name to update, \"all\" (all packages), or a project directory path";
    help_type => "版本升级类型", "Version bump type";
    help_dry_run => "试运行模式，只显示将要执行的操作", "Dry-run: show actions without applying them";
    help_verbose => "详细输出模式", "Verbose output";
    help_no_commit => "禁用自动 git 提交", "Disable automatic git commit";
    help_no_push => "禁用自动推送到远程仓库", "Disable automatic push to remote";
    help_no_tag => "禁用打 tag", "Disable tag creation";
    help_tag_prefix => "tag 前缀（默认 v）", "Tag prefix (default: v)";
    help_no_changelog => "跳过 CHANGELOG 生成", "Skip CHANGELOG generation";
    help_custom => "指定自定义版本号", "Specify a custom version";
    help_allow_uncommitted => "允许在有未提交更改的情况下继续操作", "Continue even with uncommitted changes";
    help_publish => "启用包发布功能（默认不发布）", "Enable package publishing (off by default)";
    help_show_config => "显示当前加载的完整配置信息", "Show the full effective configuration";
    help_rust => "启用 Rust 项目模式，更新 Cargo.toml 中的版本号", "Rust project mode: update the version in Cargo.toml";
    help_lang => "输出语言：zh（中文）/ en（English）", "Output language: zh (Chinese) / en (English)";

    // ── main.rs: 脏工作区 / 预览 / 配置 ───────────────────────────────────
    warn_uncommitted_ignored =>
        "警告: 存在未提交的 Git 更改，您选择了忽略此检查。请注意这可能导致不一致的版本状态。",
        "Warning: uncommitted Git changes detected; you chose to skip this check. This may lead to an inconsistent version state.";
    warn_uncommitted_dryrun =>
        "警告: 检测到未提交的 Git 更改（dry-run 模式不会实际写入，继续预览）",
        "Warning: uncommitted Git changes detected (dry-run will not write anything, continuing preview)";
    warn_uncommitted =>
        "警告: 检测到未提交的 Git 更改",
        "Warning: uncommitted Git changes detected";
    err_uncommitted_bail =>
        "存在未提交的 Git 更改。使用 --allow-uncommitted/-u 忽略检查，或先提交/暂存更改",
        "Uncommitted Git changes detected. Use --allow-uncommitted/-u to skip the check, or commit/stash them first";
    info_cancelled => "操作已取消", "Operation cancelled";
    heading_dryrun => "rbump · dry-run", "rbump · dry-run";
    muted_preview =>
        "以下操作将被执行（未实际写入）\n",
        "The following actions will be performed (nothing is written yet)\n";
    tbl_item => "项目", "Item";
    tbl_value => "值", "Value";
    tbl_package => "包", "Package";
    tbl_current_version => "当前版本", "Current version";
    tbl_new_version => "新版本", "New version";
    tbl_changelog => "CHANGELOG", "CHANGELOG";
    tbl_option => "选项", "Option";
    tbl_yes => "是", "Yes";
    tbl_no => "否", "No";
    tbl_no_disabled => "否（配置禁用）", "No (disabled in config)";
    tbl_skip_sub => "跳过（子包）", "Skipped (sub-package)";
    success_preview_only =>
        "以上为预览，未执行任何实际操作",
        "The above is a preview; no actual changes were made";
    success_published => "已发布: {packages}", "Published: {packages}";
    success_update_done => "版本更新完成", "Version update complete";

    err_path_not_found => "路径 \"{path}\" 不存在", "Path \"{path}\" does not exist";
    info_switch_path => "切换到项目路径: {path}", "Switched to project path: {path}";
    err_cargo_toml_missing =>
        "Cargo.toml 文件不存在于路径 \"{path}\"\n💡 请确保指定的路径是 Rust 项目根目录",
        "Cargo.toml not found at \"{path}\"\n💡 Make sure the path is a Rust project root";
    err_cargo_no_version =>
        "Cargo.toml 文件中未找到 [package] 部分的 version 字段",
        "No version field found in the [package] section of Cargo.toml";
    err_pkgjson_missing =>
        "路径 \"{path}\" 中不存在 package.json\n💡 请确保指定的路径是一个有效的 Node.js 项目目录（Rust 项目请加 -r）",
        "No package.json found at \"{path}\"\n💡 Make sure the path is a valid Node.js project directory (use -r for Rust projects)";
    err_pkgjson_no_version => "package.json 中未找到 version 字段", "No version field found in package.json";
    err_invalid_package_list =>
        "无效的包名: {name}\n可用的包名: {list} 或使用 \"all\" 更新所有包",
        "Invalid package name: {name}\nAvailable packages: {list}, or use \"all\" to update all packages";
    err_no_package_list =>
        "未指定包名\n可用的包名: {list} 或使用 \"all\" 更新所有包",
        "No package specified\nAvailable packages: {list}, or use \"all\" to update all packages";
    err_read_failed_short => "读取文件失败 {path}", "Failed to read file {path}";
    err_batch_no_type =>
        "批量更新未指定版本类型。非交互环境请显式传入类型（如 rbump all patch）或使用 --custom <版本>",
        "No version type specified for batch update. In non-interactive mode, pass a type explicitly (e.g. rbump all patch) or use --custom <version>";
    spinner_batch => "批量更新中...", "Updating packages...";
    spinner_progress => "更新 {current}/{total}: {name}", "Updating {current}/{total}: {name}";
    warn_batch_partial =>
        "批量更新完成，但有 {count} 个包更新失败",
        "Batch update finished, but {count} package(s) failed";
    success_all_done => "所有包版本更新完成", "All package versions updated";
    err_no_type_noninteractive =>
        "未指定版本类型。非交互环境请显式传入类型（如 patch）或使用 --custom <版本>",
        "No version type specified. In non-interactive mode, pass a type explicitly (e.g. patch) or use --custom <version>";
    heading_config => "rbump · 当前配置", "rbump · Current configuration";
    cfg_default => "(默认配置)", "(default configuration)";
    cfg_file => "配置文件", "Config file";
    cfg_language => "输出语言", "Output language";
    cfg_language_auto => "自动检测", "auto-detect";
    cfg_package_path => "包路径", "Package path";
    cfg_publish_command => "发布命令", "Publish command";
    cfg_no_packages => "(无包路径)", "(no package paths)";

    // ── core/version.rs ───────────────────────────────────────────────────
    err_no_valid_packages =>
        "Invalid config: no valid package paths",
        "Invalid config: no valid package paths";
    err_read_failed => "读取文件失败 {path}: {detail}", "Failed to read file {path}: {detail}";
    err_unsafe_path => "不安全的文件路径: {path}", "Unsafe file path: {path}";
    err_write_failed => "写入文件失败 {path}: {detail}", "Failed to write file {path}: {detail}";
    err_invalid_package => "无效的包名: {name}", "Invalid package name: {name}";
    err_invalid_custom => "无效的自定义版本号: {version}", "Invalid custom version: {version}";
    err_version_calc => "Version calculation failed: {detail}", "Version calculation failed: {detail}";
    info_updating => "正在更新 {target}...", "Updating {target}...";
    target_all => "所有包", "all packages";
    target_package => "包 {name}", "package {name}";
    err_update_failed => "版本更新失败: {detail}", "Version update failed: {detail}";
    warn_git_op_failed => "Git 操作失败: {detail}", "Git operation failed: {detail}";
    warn_tag_create_failed => "创建 tag {tag} 失败: {detail}", "Failed to create tag {tag}: {detail}";
    warn_git_push_failed => "Git push 失败: {detail}", "Git push failed: {detail}";
    err_git_commit_failed => "Git commit 失败: {detail}", "Git commit failed: {detail}";
    err_version_exists =>
        "包 {name} 的版本 {version} 已存在（tag {tag}）",
        "Version {version} of package {name} already exists (tag {tag})";
    info_dryrun_update =>
        "[dry-run] 将更新 {name} 从 v{old} 到 v{new}",
        "[dry-run] Would update {name} from v{old} to v{new}";
    info_updated => "已更新 {name} 到 v{version}", "Updated {name} to v{version}";
    info_skip_changelog =>
        "子包 {name} 跳过 CHANGELOG 生成",
        "Sub-package {name}: skipping CHANGELOG generation";
    warn_changelog_failed => "CHANGELOG 生成失败: {detail}", "CHANGELOG generation failed: {detail}";
    spinner_publishing => "正在发布 {name}...", "Publishing {name}...";
    debug_exec => "执行: {cmd} (目录: {dir})", "Running: {cmd} (cwd: {dir})";
    err_start_publish => "无法启动发布命令: {detail}", "Failed to start publish command: {detail}";
    err_publish_failed => "发布失败 {name}: 退出码 {code}", "Publish failed for {name}: exit code {code}";
    warn_tag_create_pkg_failed => "为 {name} 创建 tag 失败: {detail}", "Failed to create tag for {name}: {detail}";
    err_unsafe_publish =>
        "Unsafe publish command: {cmd}",
        "Unsafe publish command: {cmd}";

    // ── core/git.rs ───────────────────────────────────────────────────────
    err_git_spawn =>
        "无法启动 git（请确认已安装并在 PATH 中）: {detail}",
        "Failed to start git (make sure it is installed and on PATH): {detail}";
    err_git_add => "git add 失败", "git add failed";
    err_git_commit => "git commit 失败: {detail}", "git commit failed: {detail}";
    err_git_spawn_short => "无法启动 git: {detail}", "Failed to start git: {detail}";
    err_tag_create => "创建 tag {tag} 失败", "Failed to create tag {tag}";
    success_tag_created => "已创建 tag: {tag}", "Created tag: {tag}";
    err_git_push => "git push 失败", "git push failed";
    success_tags_pushed => "已推送 tags", "Pushed tags";
    debug_git_commit => "git commit: {msg}", "git commit: {msg}";

    // ── core/provider.rs ──────────────────────────────────────────────────
    err_json_parse => "package.json 解析失败 {path}: {detail}", "Failed to parse package.json {path}: {detail}";
    err_json_not_object =>
        "package.json 顶层必须是对象: {path}",
        "package.json top level must be an object: {path}";
    err_toml_parse => "Cargo.toml 解析失败 {path}: {detail}", "Failed to parse Cargo.toml {path}: {detail}";
    err_cargo_no_package =>
        "Cargo.toml 中未找到 [package] 部分: {path}",
        "No [package] section found in Cargo.toml: {path}";
    err_cargo_no_version_field =>
        "Cargo.toml 中未找到 [package] version 字段: {path}",
        "No version field in [package] section of Cargo.toml: {path}";

    // ── config ────────────────────────────────────────────────────────────
    err_config_toml =>
        "配置文件解析失败（TOML）: {path}",
        "Failed to parse config file (TOML): {path}";
    err_config_yaml =>
        "配置文件解析失败（YAML）: {path}",
        "Failed to parse config file (YAML): {path}";
    err_config_format =>
        "不支持的配置文件格式: .{ext}（仅支持 .toml / .yaml / .yml）",
        "Unsupported config file format: .{ext} (only .toml / .yaml / .yml are supported)";
    schema_commit_message_empty =>
        "git.commitMessage 不能为空",
        "git.commitMessage cannot be empty";
    schema_tag_prefix_empty =>
        "git.tagPrefix 不能为空",
        "git.tagPrefix cannot be empty";
    schema_packages_empty =>
        "packagePaths 不能为空",
        "packagePaths cannot be empty";
    schema_error => "配置错误:\n{errors}", "Configuration error:\n{errors}";

    // ── types / semver ────────────────────────────────────────────────────
    err_unsupported_type =>
        "不支持的版本类型: {type}（支持: major, minor, patch, pre-patch, pre-minor, pre-major, next, as-is, conventional）",
        "Unsupported version type: {type} (supported: major, minor, patch, pre-patch, pre-minor, pre-major, next, as-is, conventional)";
    err_invalid_version => "无效的版本号: {input}", "Invalid version: {input}";

    // ── core/changelog.rs ─────────────────────────────────────────────────
    err_changelog_read => "读取 CHANGELOG 失败: {detail}", "Failed to read CHANGELOG: {detail}";
    err_changelog_write => "写入 CHANGELOG 失败: {detail}", "Failed to write CHANGELOG: {detail}";
    success_changelog_updated => "CHANGELOG 已更新: {path}", "CHANGELOG updated: {path}";

    // commit 类型短标签（写入 changelog 条目行）
    type_feat_label => "新增", "Added";
    type_fix_label => "修复", "Fixed";
    type_perf_label => "优化", "Improved";
    type_refactor_label => "重构", "Refactored";
    type_docs_label => "文档", "Docs";
    type_style_label => "格式", "Style";
    type_chore_label => "工具", "Chore";
    type_build_label => "构建", "Build";
    type_ci_label => "CI", "CI";
    type_test_label => "测试", "Test";
    type_revert_label => "回退", "Reverted";
    type_breaking_label => "破坏", "Breaking";

    // commit 类型分组标题（写入 changelog ### 标题）
    type_feat_title => "新增功能", "Features";
    type_fix_title => "修复 Bug", "Bug Fixes";
    type_perf_title => "性能优化", "Performance Improvements";
    type_refactor_title => "代码重构", "Refactoring";
    type_docs_title => "文档更新", "Documentation";
    type_style_title => "代码格式", "Style";
    type_chore_title => "工具变更", "Miscellaneous Chore";
    type_build_title => "构建系统", "Build System";
    type_ci_title => "CI/CD", "CI/CD";
    type_test_title => "测试用例", "Tests";
    type_revert_title => "回退变更", "Revert";
    type_breaking_title => "破坏性变更", "Breaking Changes";
    type_other_title => "其他", "Other";

    // ── cli/interactive.rs ────────────────────────────────────────────────
    select_prompt => "[{name}] 当前版本 {version}", "[{name}] Current version {version}";
    custom_item => "custom ...", "custom ...";
    custom_prompt => "输入自定义版本号", "Enter custom version";
    invalid_semver => "请输入合法的 semver 版本号", "Please enter a valid semver version";
    confirm_dryrun => "是否继续（dry-run 模式不会实际提交更改）?", "Continue? (dry-run will not commit any changes)";
    confirm_commit => "是否提交这些更改并继续?", "Commit these changes and continue?";
    err_confirm_failed => "交互确认失败: {detail}", "Interactive confirmation failed: {detail}";

    // ── cli/errors.rs: 友好错误 ────────────────────────────────────────────
    friendly_version_exists => "版本 {version} 已存在", "Version {version} already exists";
    friendly_version_exists_hint =>
        "请使用其他版本号，或运行 git tag -d <tag> 删除已有标签",
        "Use a different version, or run git tag -d <tag> to delete the existing tag";
    friendly_git_conflict => "检测到 Git 冲突", "Git conflict detected";
    friendly_git_conflict_hint =>
        "请先解决冲突后重试：git add . && git commit -m \"resolve conflicts\"",
        "Resolve the conflict first: git add . && git commit -m \"resolve conflicts\"";
    friendly_auth => "发布认证失败", "Publish authentication failed";
    friendly_auth_hint =>
        "请运行 npm login / pnpm login / cargo login 后重试",
        "Run npm login / pnpm login / cargo login and retry";
    friendly_permission => "包已存在或无权限", "Package already exists or permission denied";
    friendly_permission_hint =>
        "检查包名是否已被占用，或确认是否有发布权限",
        "Check whether the package name is taken, or verify your publish permission";
    friendly_network => "网络连接失败", "Network connection failed";
    friendly_network_hint =>
        "请检查网络连接，或配置镜像源",
        "Check your network connection or configure a registry mirror";
    friendly_unsafe_path => "检测到不安全的文件路径", "Unsafe file path detected";
    friendly_unsafe_path_hint =>
        "请确保配置文件中的路径在项目根目录内",
        "Make sure paths in the config file stay inside the project root";
    friendly_invalid_package => "无效的包名", "Invalid package name";
    friendly_invalid_package_hint =>
        "请检查配置文件中的 packagePaths 是否正确设置",
        "Check that packagePaths in the config file are set correctly";
    friendly_unsupported_type => "不支持的版本类型", "Unsupported version type";
    friendly_unsupported_type_hint =>
        "支持的版本类型: major, minor, patch, pre-patch, pre-minor, pre-major, next, as-is, conventional",
        "Supported version types: major, minor, patch, pre-patch, pre-minor, pre-major, next, as-is, conventional";
    friendly_invalid_custom => "无效的自定义版本号", "Invalid custom version";
    friendly_invalid_custom_hint =>
        "请使用符合 semver 规范的版本号，如 1.0.0, 1.0.1-beta.1",
        "Use a semver-compliant version, e.g. 1.0.0, 1.0.1-beta.1";
    friendly_cargo => "Cargo.toml 操作失败", "Cargo.toml operation failed";
    friendly_cargo_hint =>
        "请检查 Cargo.toml 文件是否存在、格式是否正确",
        "Check that Cargo.toml exists and is well-formed";
    friendly_pkgjson_missing => "package.json 不存在", "package.json not found";
    friendly_pkgjson_missing_hint =>
        "请确保指定的路径是一个有效的 Node.js 项目目录",
        "Make sure the specified path is a valid Node.js project directory";
    friendly_config => "配置错误", "Configuration error";
    friendly_config_hint =>
        "请检查配置文件是否正确，或使用 --show-config 查看当前配置",
        "Check the config file, or run --show-config to inspect the effective configuration";
    friendly_file_op => "文件操作失败", "File operation failed";
    friendly_file_op_hint =>
        "请检查文件路径是否正确、文件是否存在且有读写权限",
        "Check that the file path is correct and the file exists with read/write permissions";
    friendly_generic_hint =>
        "请检查错误信息，或使用 --verbose 模式查看更多详情",
        "Check the error message, or use --verbose for more details";
}
