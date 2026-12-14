use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use anyhow::{anyhow, Result};
use chrono::Local;
use regex::Regex;

use crate::core::git::Commit;
use crate::i18n::{self, tr};
use crate::types::ReleaseType;

static RE_COMMIT_TYPE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\w+)(?:\(([^)]+)\))?").unwrap());
static RE_STRIP_TYPE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\w+)(?:\([^)]+\))?:\s*").unwrap());
// 破坏性变更约定：type! 或 type(scope)!（subject-only，不读 body footer）
static RE_BREAKING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\w+(?:\([^)]+\))?!:").unwrap());
static RE_HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^#{1,3}\s+").unwrap());
// 版本条目二级标题：KeepAChangelog `## [1.0.0]` / Conventional `## 1.0.0`，不含 `# Changelog` 主标题
static RE_VERSION_HEADING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^##\s+\[?\d+[\d.]*\]?").unwrap());
static RE_KEEPACHANGELOG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^## \[\d+\.\d+\.\d+\]").unwrap());
static RE_CONVENTIONAL_1: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^# Changelog").unwrap());
static RE_CONVENTIONAL_2: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^## [\d.]+").unwrap());

/// 一条归一化后的 changelog 提交
#[derive(Debug, Clone)]
pub struct ChangelogCommit {
    pub hash: String,
    pub short_hash: String,
    pub hash_link: Option<String>,
    pub message: String,
    pub commit_type: String,
    pub scope: String,
    pub files: Vec<String>,
}

/// commit 链接生成函数类型
pub type CommitUrlFn<'a> = &'a dyn Fn(&str) -> Option<String>;

/// 分组排序顺序（对齐 TYPE_ORDER）
const TYPE_ORDER: &[&str] = &[
    "🚀", "🩹", "🔥", "♻️", "📝", "💄", "🔧", "📦", "👷", "✅", "⏪", "💥",
];

type CommitGroup = (String, Vec<ChangelogCommit>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangelogFormat {
    KeepAChangelog,
    Conventional,
    Unknown,
}

pub struct ChangelogManager {
    root_dir: PathBuf,
}

/// 从 conventional commit subject 推断版本级别（纯函数，便于单测）。
/// 规则：breaking（`!:` / `BREAKING` 开头）→ major，feat → minor，fix/perf → patch，其余忽略。
pub(crate) fn infer_release_type(messages: &[String]) -> Option<ReleaseType> {
    fn rank(t: ReleaseType) -> u8 {
        match t {
            ReleaseType::Major => 3,
            ReleaseType::Minor => 2,
            ReleaseType::Patch => 1,
            _ => 0,
        }
    }

    let mut best: Option<ReleaseType> = None;
    for message in messages {
        let level = if RE_BREAKING.is_match(message) || message.starts_with("BREAKING") {
            Some(ReleaseType::Major)
        } else {
            match RE_COMMIT_TYPE
                .captures(message)
                .and_then(|c| c.get(1))
                .map(|m| m.as_str())
            {
                Some("feat") => Some(ReleaseType::Minor),
                Some("fix") | Some("perf") => Some(ReleaseType::Patch),
                _ => None,
            }
        };
        if let Some(level) = level {
            match best {
                None => best = Some(level),
                Some(cur) if rank(level) > rank(cur) => best = Some(level),
                _ => {}
            }
        }
    }
    best
}

impl ChangelogManager {
    pub fn new(root_dir: &Path) -> Self {
        ChangelogManager {
            root_dir: root_dir.to_path_buf(),
        }
    }

    pub fn detect_changelog_format(&self, content: &str) -> ChangelogFormat {
        if RE_KEEPACHANGELOG.is_match(content) {
            return ChangelogFormat::KeepAChangelog;
        }
        if RE_CONVENTIONAL_1.is_match(content) || RE_CONVENTIONAL_2.is_match(content) {
            return ChangelogFormat::Conventional;
        }
        ChangelogFormat::Unknown
    }

    /// 解析 conventional commit：type(scope)
    fn parse_commit_message(&self, message: &str) -> (String, String) {
        match RE_COMMIT_TYPE.captures(message) {
            Some(c) => (
                c.get(1).map(|m| m.as_str()).unwrap_or("other").to_string(),
                c.get(2).map(|m| m.as_str()).unwrap_or_default().to_string(),
            ),
            None => ("other".to_string(), String::new()),
        }
    }

    pub fn get_type_emoji(&self, commit_type: &str) -> &'static str {
        match commit_type {
            "feat" => "🚀",
            "fix" => "🩹",
            "perf" => "🔥",
            "refactor" => "♻️",
            "docs" => "📝",
            "style" => "💄",
            "chore" => "🔧",
            "build" => "📦",
            "ci" => "👷",
            "test" => "✅",
            "revert" => "⏪",
            "breaking" => "💥",
            _ => "📝",
        }
    }

    /// commit 类型短标签（本地化，写入 changelog 条目行）
    pub fn get_type_chinese(&self, commit_type: &str) -> String {
        let m = i18n::t();
        match commit_type {
            "feat" => m.type_feat_label,
            "fix" => m.type_fix_label,
            "perf" => m.type_perf_label,
            "refactor" => m.type_refactor_label,
            "docs" => m.type_docs_label,
            "style" => m.type_style_label,
            "chore" => m.type_chore_label,
            "build" => m.type_build_label,
            "ci" => m.type_ci_label,
            "test" => m.type_test_label,
            "revert" => m.type_revert_label,
            "breaking" => m.type_breaking_label,
            other => other,
        }
        .to_string()
    }

    /// commit 类型分组标题（本地化，写入 changelog ### 标题）
    pub fn get_type_title(&self, commit_type: &str) -> String {
        let m = i18n::t();
        match commit_type {
            "feat" => m.type_feat_title,
            "fix" => m.type_fix_title,
            "perf" => m.type_perf_title,
            "refactor" => m.type_refactor_title,
            "docs" => m.type_docs_title,
            "style" => m.type_style_title,
            "chore" => m.type_chore_title,
            "build" => m.type_build_title,
            "ci" => m.type_ci_title,
            "test" => m.type_test_title,
            "revert" => m.type_revert_title,
            "breaking" => m.type_breaking_title,
            _ => m.type_other_title,
        }
        .to_string()
    }

    /// 按文件首级目录推断 scope（对齐 inferScopeFromFiles）
    fn infer_scope_from_files(&self, files: &[String]) -> String {
        if files.is_empty() {
            return String::new();
        }
        let dir_map: &[(&str, &str)] = &[
            ("src", "core"),
            ("lib", "core"),
            ("dist", "build"),
            ("docs", "docs"),
            ("test", "tests"),
            ("tests", "tests"),
            ("__tests__", "tests"),
            ("examples", "examples"),
            (".github", "ci"),
            ("scripts", "scripts"),
        ];
        let mut counts: Vec<(String, usize)> = vec![];
        for file in files {
            let dir = file.split('/').next().unwrap_or_default().to_string();
            if let Some(entry) = counts.iter_mut().find(|(d, _)| *d == dir) {
                entry.1 += 1;
            } else {
                counts.push((dir, 1));
            }
        }
        counts.sort_by_key(|(_, count)| std::cmp::Reverse(*count)); // 稳定排序，保持插入顺序
        if let Some((dir, _)) = counts.first() {
            if let Some((_, mapped)) = dir_map.iter().find(|(k, _)| k == dir) {
                return mapped.to_string();
            }
            return dir.clone();
        }
        String::new()
    }

    /// 生成并更新 CHANGELOG.md
    pub fn update_changelog(
        &self,
        new_version: &str,
        commits: &[Commit],
        package_name: Option<&str>,
        commit_url_fn: Option<CommitUrlFn<'_>>,
    ) -> Result<()> {
        let changelog_path = self.root_dir.join("CHANGELOG.md");

        let content = if changelog_path.is_file() {
            fs::read_to_string(&changelog_path).map_err(|e| {
                anyhow!(
                    "{}",
                    tr!(i18n::t().err_changelog_read, "detail" => e.to_string())
                )
            })?
        } else {
            String::new()
        };

        let format = self.detect_changelog_format(&content);
        let date = Local::now().format("%Y-%m-%d").to_string();
        let version_title = match package_name {
            Some(name) => format!("{} v{}", name, new_version),
            None => format!("v{}", new_version),
        };

        // 分组：key = emoji|type
        let mut grouped: Vec<CommitGroup> = vec![];
        for commit in commits {
            let (commit_type, scope) = self.parse_commit_message(&commit.message);
            let emoji = self.get_type_emoji(&commit_type);
            let short_hash = commit.hash.chars().take(7).collect::<String>();
            let commit_url = commit_url_fn.and_then(|f| f(&commit.hash));
            let inferred_scope = if scope.is_empty() {
                self.infer_scope_from_files(&commit.files)
            } else {
                scope
            };
            let key = format!("{}|{}", emoji, commit_type);
            let entry = ChangelogCommit {
                hash: commit.hash.clone(),
                short_hash,
                hash_link: commit_url,
                message: commit.message.clone(),
                commit_type,
                scope: inferred_scope,
                files: commit.files.clone(),
            };
            if let Some(group) = grouped.iter_mut().find(|(k, _)| *k == key) {
                group.1.push(entry);
            } else {
                grouped.push((key, vec![entry]));
            }
        }

        // 按 TYPE_ORDER 稳定排序
        grouped.sort_by_key(|(key, _)| {
            let emoji = key.split('|').next().unwrap_or("");
            TYPE_ORDER
                .iter()
                .position(|e| *e == emoji)
                .unwrap_or(TYPE_ORDER.len())
        });

        let mut new_content = String::new();
        for (key, group_commits) in &grouped {
            let commit_type = key.split('|').nth(1).unwrap_or("other");
            let title = self.get_type_title(commit_type);
            let emoji = self.get_type_emoji(commit_type);
            new_content.push_str(&format!("\n### {} {}\n\n", emoji, title));
            for commit in group_commits {
                let scope_part = if commit.scope.is_empty() {
                    String::new()
                } else {
                    format!("({})", commit.scope)
                };
                let message_without_type = RE_STRIP_TYPE.replace(&commit.message, "").to_string();
                let files_part = if commit.files.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", commit.files.join(", "))
                };
                let hash_link = match &commit.hash_link {
                    Some(url) => format!("[{}]({})", commit.short_hash, url),
                    None => commit.short_hash.clone(),
                };
                let chinese_type = self.get_type_chinese(&commit.commit_type);
                new_content.push_str(&format!(
                    "- {} {}{}: {}{}\n",
                    hash_link, chinese_type, scope_part, message_without_type, files_part
                ));
            }
        }

        let entry = match format {
            ChangelogFormat::KeepAChangelog => {
                format!("\n## [{}] - {}{}\n", new_version, date, new_content)
            }
            ChangelogFormat::Conventional => {
                format!("\n## {} ({}){}\n", version_title, date, new_content)
            }
            ChangelogFormat::Unknown => format!(
                "\n# Changelog\n\n## [{}] - {}{}\n",
                new_version, date, new_content
            ),
        };

        // entry 自带前导换行用于与后文分隔；插入时必须去掉，否则每次更新都会在
        // 首个标题前多留一个空行，多次累积后文件顶部出现一排空白。
        let entry = entry.trim_start_matches('\n');
        if content.is_empty() {
            fs::write(&changelog_path, entry).map_err(|e| {
                anyhow!(
                    "{}",
                    tr!(i18n::t().err_changelog_write, "detail" => e.to_string())
                )
            })?;
        } else {
            let mut content = content;
            // 插入位置：新版本条目属于二级标题（## x.y.z），应插在第一个二级版本条目前，
            // 而不是文件里第一个 #/##/### 标题前——否则会把 `# Changelog` 主标题顶到后面。
            // 找不到二级标题但有主标题时，退而插到主标题首行之后。
            let entry_block = format!("{}\n\n", entry.trim_end_matches('\n'));
            if let Some(m) = RE_VERSION_HEADING.find(&content) {
                content.insert_str(m.start(), &entry_block);
                let cleaned = content.trim_start_matches('\n');
                content = cleaned.to_string();
            } else if let Some(m) = RE_HEADING.find(&content) {
                // 主标题（# Changelog / # 更新日志）：插到该行末尾之后，保留主标题在文件开头
                let line_end = content[m.start()..]
                    .find('\n')
                    .map(|off| m.start() + off + 1)
                    .unwrap_or(content.len());
                content.insert_str(line_end, &format!("\n{}", entry.trim_end_matches('\n')));
            } else {
                content.push_str(&format!("\n{}", entry.trim_end_matches('\n')));
            }
            fs::write(&changelog_path, content).map_err(|e| {
                anyhow!(
                    "{}",
                    tr!(i18n::t().err_changelog_write, "detail" => e.to_string())
                )
            })?;
        }

        crate::utils::logger::success(
            &tr!(i18n::t().success_changelog_updated, "path" => changelog_path.display().to_string()),
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manager() -> ChangelogManager {
        ChangelogManager::new(Path::new("."))
    }

    #[test]
    fn test_detect_format() {
        let m = manager();
        assert_eq!(
            m.detect_changelog_format("## [1.0.0] - 2026-01-01\n\n### Added"),
            ChangelogFormat::KeepAChangelog
        );
        assert_eq!(
            m.detect_changelog_format("# Changelog\n\n## 1.0.0"),
            ChangelogFormat::Conventional
        );
        assert_eq!(m.detect_changelog_format(""), ChangelogFormat::Unknown);
    }

    #[test]
    fn test_parse_commit_message() {
        let m = manager();
        assert_eq!(
            m.parse_commit_message("feat(cli): add flag"),
            ("feat".into(), "cli".into())
        );
        assert_eq!(
            m.parse_commit_message("fix: bug"),
            ("fix".into(), String::new())
        );
    }

    #[test]
    fn test_infer_release_type() {
        let msgs = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // 感叹号破坏性约定（subject-only，不读 body）
        assert_eq!(
            infer_release_type(&msgs(&["feat!: drop old api"])),
            Some(ReleaseType::Major)
        );
        assert_eq!(
            infer_release_type(&msgs(&["fix(parser)!: rewrite"])),
            Some(ReleaseType::Major)
        );
        assert_eq!(
            infer_release_type(&msgs(&["BREAKING CHANGE: drop old api"])),
            Some(ReleaseType::Major)
        );
        // 类型映射
        assert_eq!(
            infer_release_type(&msgs(&["feat(cli): add flag"])),
            Some(ReleaseType::Minor)
        );
        assert_eq!(
            infer_release_type(&msgs(&["fix: bug", "perf: faster"])),
            Some(ReleaseType::Patch)
        );
        // 混合取最高
        assert_eq!(
            infer_release_type(&msgs(&["fix: a", "feat: b", "chore: c"])),
            Some(ReleaseType::Minor)
        );
        // 无可发布 commit
        assert_eq!(
            infer_release_type(&msgs(&["docs: readme", "chore: tidy", "random message"])),
            None
        );
        assert_eq!(infer_release_type(&[]), None);
    }

    #[test]
    fn test_emoji_and_title() {
        let m = manager();
        assert_eq!(m.get_type_emoji("feat"), "🚀");
        assert_eq!(m.get_type_chinese("fix"), "修复");
        assert_eq!(m.get_type_title("feat"), "新增功能");
        assert_eq!(m.get_type_title("unknown"), "其他");
    }

    #[test]
    fn test_infer_scope() {
        let m = manager();
        assert_eq!(
            m.infer_scope_from_files(&["src/a.ts".into(), "src/b.ts".into()]),
            "core"
        );
        assert_eq!(m.infer_scope_from_files(&["tests/x.rs".into()]), "tests");
        assert_eq!(m.infer_scope_from_files(&[]), "");
    }

    /// 顶部空行不可累积：连续更新多次后，文件以主标题开头，最新版本为第一个版本条目。
    #[test]
    fn test_no_leading_blank_lines_after_repeated_updates() {
        let dir =
            std::env::temp_dir().join(format!("rbump-changelog-blank-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let m = ChangelogManager::new(&dir);
        let commits = vec![Commit {
            hash: "abcdef1234567890".to_string(),
            message: "fix: 修复顶部空行".to_string(),
            files: vec!["src/core/changelog.rs".to_string()],
        }];
        for version in ["0.1.0", "0.1.1", "0.1.2", "0.1.3"] {
            m.update_changelog(version, &commits, None, None).unwrap();
        }
        let content = fs::read_to_string(dir.join("CHANGELOG.md")).unwrap();
        assert!(
            !content.starts_with('\n'),
            "CHANGELOG 顶部不应出现空行，实际开头: {:?}",
            &content[..content.len().min(20)]
        );
        assert!(
            content.starts_with("# Changelog"),
            "主标题必须保留在文件开头，实际: {:?}",
            content.chars().take(30).collect::<String>()
        );
        let latest = content.find("## [0.1.3]").expect("最新版本条目应存在");
        let previous = content.find("## [0.1.2]").expect("上一版本条目应存在");
        assert!(
            latest < previous,
            "版本条目必须倒序：最新版本在上一版本之前"
        );
        fs::remove_dir_all(&dir).ok();
    }

    /// 文件含主标题时，新版本条目应插在主标题之后、旧版本之前（P2-1）。
    #[test]
    fn test_insert_below_main_heading() {
        let dir =
            std::env::temp_dir().join(format!("rbump-changelog-heading-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("CHANGELOG.md"),
            "# Changelog\n\n## [1.0.0] - 2026-01-01\n\n- abc1234 初始化\n",
        )
        .unwrap();
        let m = ChangelogManager::new(&dir);
        let commits = vec![Commit {
            hash: "fedcba9876543210".to_string(),
            message: "fix: 修复插入位置".to_string(),
            files: vec!["src/main.rs".to_string()],
        }];
        m.update_changelog("1.0.1", &commits, None, None).unwrap();

        let content = fs::read_to_string(dir.join("CHANGELOG.md")).unwrap();
        assert!(
            content.starts_with("# Changelog"),
            "主标题必须保留在文件开头，实际: {:?}",
            content.chars().take(30).collect::<String>()
        );
        let main_pos = content.find("# Changelog").unwrap();
        let new_pos = content.find("## [1.0.1]").expect("新版本条目应存在");
        let old_pos = content.find("## [1.0.0]").expect("旧版本条目应保留");
        assert!(
            main_pos < new_pos && new_pos < old_pos,
            "新版本应插在主标题之后、旧版本之前: main={} new={} old={}",
            main_pos,
            new_pos,
            old_pos
        );
        fs::remove_dir_all(&dir).ok();
    }
}
