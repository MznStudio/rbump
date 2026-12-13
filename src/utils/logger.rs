use std::borrow::Cow;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use console::style;
use indicatif::{ProgressBar, ProgressStyle};

/// 日志级别：0=error, 1=warn, 2=info, 3=debug
static LEVEL: AtomicU8 = AtomicU8::new(2);

pub fn set_verbose(verbose: bool) {
    LEVEL.store(if verbose { 3 } else { 2 }, Ordering::Relaxed);
}

fn enabled(level: u8) -> bool {
    level <= LEVEL.load(Ordering::Relaxed)
}

/// 分段标题（加粗，跟随终端颜色能力自动降级）
pub fn heading(msg: &str) {
    if enabled(2) {
        println!("{}", style(msg).bold());
    }
}

/// 次要说明文字（暗色，跟随终端颜色能力自动降级）
pub fn muted(msg: &str) {
    if enabled(2) {
        println!("{}", style(msg).dim());
    }
}

/// 错误解决建议（输出到 stderr，带箭头前缀）
pub fn hint(msg: &str) {
    if enabled(0) {
        eprintln!("  {} {}", style("→").cyan(), style(msg).dim());
    }
}

pub fn info(msg: &str) {
    if enabled(2) {
        println!("{} {}", style("ℹ").cyan().bold(), msg);
    }
}

pub fn plain(msg: &str) {
    println!("{}", msg);
}

pub fn success(msg: &str) {
    if enabled(2) {
        println!("{} {}", style("✔").green().bold(), msg);
    }
}

pub fn warn(msg: &str) {
    if enabled(1) {
        eprintln!("{} {}", style("⚠").yellow().bold(), msg);
    }
}

pub fn error(msg: &str) {
    if enabled(0) {
        eprintln!("{} {}", style("✖").red().bold(), msg);
    }
}

pub fn debug(msg: &str) {
    if enabled(3) {
        eprintln!("{} {}", style("[rbump:debug]").magenta(), msg);
    }
}

/// 创建 stderr spinner；非 TTY 环境返回 None，避免污染 CI 日志
pub fn spinner(message: impl Into<Cow<'static, str>>) -> Option<ProgressBar> {
    if !console::Term::stderr().is_term() {
        return None;
    }

    let progress = ProgressBar::new_spinner();
    progress.set_style(
        ProgressStyle::with_template("{spinner:.cyan} {msg}")
            .expect("static progress template must be valid"),
    );
    progress.set_message(message);
    progress.enable_steady_tick(Duration::from_millis(80));
    Some(progress)
}
