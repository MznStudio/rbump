use std::sync::atomic::{AtomicU8, Ordering};

/// 日志级别：0=error, 1=warn, 2=info, 3=debug
static LEVEL: AtomicU8 = AtomicU8::new(2);

pub fn set_verbose(verbose: bool) {
    LEVEL.store(if verbose { 3 } else { 2 }, Ordering::Relaxed);
}

fn enabled(level: u8) -> bool {
    level <= LEVEL.load(Ordering::Relaxed)
}

pub fn info(msg: &str) {
    if enabled(2) {
        println!("ℹ {}", msg);
    }
}

pub fn plain(msg: &str) {
    println!("{}", msg);
}

pub fn success(msg: &str) {
    if enabled(2) {
        println!("✔ {}", msg);
    }
}

pub fn warn(msg: &str) {
    if enabled(1) {
        eprintln!("⚠ {}", msg);
    }
}

pub fn error(msg: &str) {
    if enabled(0) {
        eprintln!("✖ {}", msg);
    }
}

pub fn debug(msg: &str) {
    if enabled(3) {
        eprintln!("[rbump:debug] {}", msg);
    }
}
