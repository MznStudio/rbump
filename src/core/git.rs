use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{anyhow, Result};

use crate::i18n::{self, tr};

/// 单条提交信息
#[derive(Debug, Clone)]
pub struct Commit {
    pub hash: String,
    pub message: String,
    pub files: Vec<String>,
}

/// GitManager：全部通过系统 git CLI 完成（与原实现一致，不引入 libgit2）
pub struct GitManager {
    root_dir: PathBuf,
    repo_url_cache: Option<String>,
}

fn run_git(root_dir: &Path, args: &[&str]) -> Result<(i32, String)> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root_dir)
        .output()
        .map_err(|e| {
            anyhow!(
                "{}",
                tr!(i18n::t().err_git_spawn, "detail" => e.to_string())
            )
        })?;
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    Ok((output.status.code().unwrap_or(-1), stdout))
}

impl GitManager {
    pub fn new(root_dir: &Path) -> Self {
        GitManager {
            root_dir: root_dir.to_path_buf(),
            repo_url_cache: None,
        }
    }

    /// 是否有未提交更改
    pub fn has_uncommitted_changes(&self) -> bool {
        match run_git(&self.root_dir, &["status", "--porcelain"]) {
            Ok((_, out)) => !out.trim().is_empty(),
            Err(_) => false,
        }
    }

    /// 最近一个 tag
    pub fn get_last_tag(&self) -> Option<String> {
        run_git(&self.root_dir, &["describe", "--tags", "--abbrev=0"])
            .ok()
            .map(|(_, out)| out.trim().to_string())
            .filter(|s| !s.is_empty())
    }

    /// 当前分支名
    pub fn get_current_branch(&self) -> Option<String> {
        let (_, out) = run_git(&self.root_dir, &["rev-parse", "--abbrev-ref", "HEAD"]).ok()?;
        let branch = out.trim().to_string();
        if branch.is_empty() {
            None
        } else {
            Some(branch)
        }
    }

    /// 默认 remote：优先分支 upstream，其次 origin，最后第一个 remote
    pub fn get_default_remote(&self) -> Option<String> {
        if let Some(branch) = self.get_current_branch() {
            let key = format!("branch.{}.remote", branch);
            if let Ok((status, out)) = run_git(&self.root_dir, &["config", &key]) {
                let upstream = out.trim().to_string();
                if status == 0 && !upstream.is_empty() {
                    return Some(upstream);
                }
            }
        }

        if let Ok((_, out)) = run_git(&self.root_dir, &["remote"]) {
            let remotes: Vec<&str> = out
                .lines()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            if let Some(origin) = remotes.iter().find(|r| **r == "origin") {
                return Some(origin.to_string());
            }
            if let Some(first) = remotes.first() {
                return Some(first.to_string());
            }
        }
        None
    }

    /// 仓库 https URL（缓存）
    pub fn get_repo_url(&mut self) -> Option<String> {
        if let Some(url) = &self.repo_url_cache {
            return Some(url.clone());
        }

        let remote = self.get_default_remote()?;
        let (_, out) = run_git(&self.root_dir, &["remote", "get-url", &remote]).ok()?;
        let url = out.trim().to_string();

        let mut https_url = if let Some(rest) = url.strip_prefix("git@") {
            // git@host:repo.git
            let (host, repo) = rest.split_once(':')?;
            format!("https://{}/{}", host, repo)
        } else if let Some(rest) = url.strip_prefix("git://") {
            format!("https://{}", rest)
        } else if url.starts_with("https://") {
            url.clone()
        } else {
            return None;
        };

        if https_url.ends_with(".git") {
            https_url.truncate(https_url.len() - 4);
        }

        self.repo_url_cache = Some(https_url.clone());
        Some(https_url)
    }

    /// 推断 commit 链接路径（对齐 detectCommitPath）
    fn detect_commit_path(repo_url: &str) -> Option<String> {
        let host = url_host(repo_url)?;
        if host.contains("github.com") {
            Some("/commit/".to_string())
        } else if host.contains("gitlab.") {
            Some("/-/commit/".to_string())
        } else if host.contains("bitbucket.") {
            Some("/commits/".to_string())
        } else if host.contains("gitee.") || host.contains("coding.") {
            Some("/commit/".to_string())
        } else {
            Some("/-/commit/".to_string())
        }
    }

    pub fn get_commit_relative_path(
        &mut self,
        hash: &str,
        custom_commit_path: Option<&str>,
    ) -> Option<String> {
        self.get_repo_url()?;
        let commit_path = custom_commit_path
            .map(|s| s.to_string())
            .or_else(|| Self::detect_commit_path(&self.get_repo_url()?))?;
        Some(format!("{}{}", commit_path, hash))
    }

    /// 自上次 tag 以来的提交（无 tag 时取最近 50 条）
    pub fn get_commits_since_last_tag(&self) -> Vec<Commit> {
        let last_tag = self.get_last_tag();
        let args: Vec<String> = match &last_tag {
            Some(tag) => vec![
                "log".into(),
                format!("{}..HEAD", tag),
                "--format=COMMIT_START%n%H%n%s".into(),
                "--name-only".into(),
            ],
            None => vec![
                "log".into(),
                "--max-count=50".into(),
                "--format=COMMIT_START%n%H%n%s".into(),
                "--name-only".into(),
            ],
        };
        let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();

        let (_, out) = match run_git(&self.root_dir, &arg_refs) {
            Ok(v) => v,
            Err(_) => return vec![],
        };

        let mut commits = vec![];
        for block in out.split("COMMIT_START").skip(1) {
            let lines: Vec<&str> = block.trim().lines().map(str::trim).collect();
            if lines.is_empty() {
                continue;
            }
            let hash = lines.first().copied().unwrap_or("").to_string();
            let message = lines.get(1).copied().unwrap_or("").to_string();
            if hash.is_empty() || message.is_empty() {
                continue;
            }
            let files: Vec<String> = lines[2..]
                .iter()
                .map(|f| f.to_string())
                .filter(|f| !f.is_empty() && !f.starts_with("COMMIT_START"))
                .collect();
            commits.push(Commit {
                hash,
                message,
                files,
            });
        }
        commits
    }

    /// 版本 tag 是否已存在（按 `v{ver}` / `name@ver` 规则推断，兼容旧调用）
    pub fn check_version_exists(
        &self,
        version: &str,
        tag_prefix: &str,
        package_name: Option<&str>,
    ) -> bool {
        let tag = match package_name {
            Some(name) => format!("{}@{}", name, version),
            None => format!("{}{}", tag_prefix, version),
        };
        self.tag_exists(&tag)
    }

    /// 指定 tag 名是否已存在（冲突检测统一走实际 tag 名，避免检测与创建规则不一致）
    pub fn tag_exists(&self, tag: &str) -> bool {
        matches!(
            run_git(&self.root_dir, &["rev-parse", "--verify", tag]),
            Ok((0, _))
        )
    }

    pub fn add_files(&self, files: &[&str]) -> Result<()> {
        let mut args = vec!["add"];
        args.extend_from_slice(files);
        let (status, _) = run_git(&self.root_dir, &args)?;
        if status != 0 {
            return Err(anyhow!("{}", i18n::t().err_git_add));
        }
        Ok(())
    }

    pub fn commit(&self, message: &str) -> Result<()> {
        let (status, stderr) = self.commit_capture(message)?;
        if status != 0 {
            let msg = stderr.trim();
            // "nothing to commit" 不视为失败（与原实现的宽容行为一致）
            if msg.contains("nothing to commit") {
                crate::utils::logger::debug("git commit: nothing to commit, skipped");
                return Ok(());
            }
            return Err(anyhow!(
                "{}",
                tr!(i18n::t().err_git_commit, "detail" => msg)
            ));
        }
        crate::utils::logger::debug(&tr!(i18n::t().debug_git_commit, "msg" => message));
        Ok(())
    }

    fn commit_capture(&self, message: &str) -> Result<(i32, String)> {
        let output = Command::new("git")
            .args(["commit", "-m", message])
            .current_dir(&self.root_dir)
            .output()
            .map_err(|e| {
                anyhow!(
                    "{}",
                    tr!(i18n::t().err_git_spawn_short, "detail" => e.to_string())
                )
            })?;
        Ok((
            output.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&output.stderr).to_string(),
        ))
    }

    pub fn create_tag(
        &self,
        version: &str,
        tag_prefix: &str,
        tag_name: Option<&str>,
    ) -> Result<()> {
        let final_tag = tag_name
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("{}{}", tag_prefix, version));
        let (status, _) = run_git(
            &self.root_dir,
            &[
                "tag",
                "-a",
                &final_tag,
                "-m",
                &format!("Release {}", final_tag),
            ],
        )?;
        if status != 0 {
            return Err(anyhow!(
                "{}",
                tr!(i18n::t().err_tag_create, "tag" => final_tag)
            ));
        }
        crate::utils::logger::success(&tr!(i18n::t().success_tag_created, "tag" => final_tag));
        Ok(())
    }

    pub fn push(&self, include_tags: bool) -> Result<()> {
        let remote = self.get_default_remote();
        let branch = self.get_current_branch();

        let mut push_args: Vec<String> = vec!["push".into()];
        if let Some(r) = &remote {
            push_args.push(r.clone());
        }
        if let Some(b) = &branch {
            push_args.push(b.clone());
        }
        if include_tags {
            push_args.push("--tags".into());
        }
        let arg_refs: Vec<&str> = push_args.iter().map(|s| s.as_str()).collect();
        let (status, _) = run_git(&self.root_dir, &arg_refs)?;
        if status != 0 {
            return Err(anyhow!("{}", i18n::t().err_git_push));
        }

        crate::utils::logger::debug("git push");
        if include_tags {
            crate::utils::logger::success(i18n::t().success_tags_pushed);
        }
        Ok(())
    }

    /// 提交 + （可选）打 tag + （可选）推送
    pub fn commit_and_push(
        &mut self,
        message: &str,
        push: bool,
        create_tag: bool,
        tag_version: Option<&str>,
        tag_prefix: &str,
        tag_name: Option<&str>,
    ) -> Result<()> {
        // 关闭 autocrlf，避免 Windows 行尾干扰
        let _ = run_git(
            &self.root_dir,
            &["config", "--local", "core.autocrlf", "false"],
        );

        // 注意：必须用 -A（--all）而非 -u，否则新增的未跟踪文件（如本次生成的
        // CHANGELOG.md）不会被暂存进提交。-A 仍会尊重 .gitignore。
        self.add_files(&["-A"])?;
        self.commit(message)?;

        if create_tag {
            if let Some(ver) = tag_version {
                self.create_tag(ver, tag_prefix, tag_name)?;
            }
        }

        if push {
            if let Err(e) = self.push(create_tag) {
                crate::utils::logger::warn(
                    &tr!(i18n::t().warn_git_push_failed, "detail" => e.to_string()),
                );
            }
        }
        Ok(())
    }
}

/// 从 URL 提取 host
fn url_host(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    Some(rest.split('/').next().unwrap_or_default().to_string())
}
