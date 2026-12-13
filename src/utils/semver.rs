use anyhow::{anyhow, Result};
use semver::{BuildMetadata, Prerelease, Version};

/// 宽松解析版本号：容忍前导 `v`/`=`，容忍缺省 patch 位（1.2 → 1.2.0）
pub fn parse_version(input: &str) -> Result<Version> {
    let s = input.trim();
    let s = s.strip_prefix('v').or_else(|| s.strip_prefix('=')).unwrap_or(s);
    if let Ok(v) = Version::parse(s) {
        return Ok(v);
    }
    // 尝试补齐缺省位：1.2 -> 1.2.0，1 -> 1.0.0
    let parts: Vec<&str> = s.split('.').collect();
    if !parts.is_empty() && parts.len() < 3 {
        let nums: Option<Vec<u64>> = parts.iter().map(|p| p.parse::<u64>().ok()).collect();
        if let Some(nums) = nums {
            let major = nums.first().copied().unwrap_or(0);
            let minor = nums.get(1).copied().unwrap_or(0);
            let patch = nums.get(2).copied().unwrap_or(0);
            if let Ok(v) = Version::parse(&format!("{}.{}.{}", major, minor, patch)) {
                return Ok(v);
            }
        }
    }
    Err(anyhow!("无效的版本号: {}", input))
}

pub fn is_valid_version(input: &str) -> bool {
    parse_version(input).is_ok()
}

pub fn is_prerelease(input: &str) -> bool {
    parse_version(input).map(|v| !v.pre.is_empty()).unwrap_or(false)
}

pub fn get_major(input: &str) -> Option<u64> {
    parse_version(input).ok().map(|v| v.major)
}

pub fn get_minor(input: &str) -> Option<u64> {
    parse_version(input).ok().map(|v| v.minor)
}

/// major +1，低位清零，清除预发布/构建元数据
/// 预发布版本（如 1.0.0-beta.1）做 release 递增时仅"毕业"为正式版 1.0.0，数字不变（对齐 npm semver.inc）
pub fn inc_major(input: &str) -> Result<String> {
    let mut v = parse_version(input)?;
    if !v.pre.is_empty() {
        v.pre = Prerelease::EMPTY;
        v.build = BuildMetadata::EMPTY;
        return Ok(v.to_string());
    }
    v.major += 1;
    v.minor = 0;
    v.patch = 0;
    v.build = BuildMetadata::EMPTY;
    Ok(v.to_string())
}

/// minor +1，patch 清零，清除预发布/构建元数据
/// 预发布版本做 release 递增时仅"毕业"为正式版，数字不变（对齐 npm semver.inc）
pub fn inc_minor(input: &str) -> Result<String> {
    let mut v = parse_version(input)?;
    if !v.pre.is_empty() {
        v.pre = Prerelease::EMPTY;
        v.build = BuildMetadata::EMPTY;
        return Ok(v.to_string());
    }
    v.minor += 1;
    v.patch = 0;
    v.build = BuildMetadata::EMPTY;
    Ok(v.to_string())
}

/// patch +1，清除预发布/构建元数据
/// 预发布版本做 release 递增时仅"毕业"为正式版，数字不变（对齐 npm semver.inc）
pub fn inc_patch(input: &str) -> Result<String> {
    let mut v = parse_version(input)?;
    if !v.pre.is_empty() {
        v.pre = Prerelease::EMPTY;
        v.build = BuildMetadata::EMPTY;
        return Ok(v.to_string());
    }
    v.patch += 1;
    v.build = BuildMetadata::EMPTY;
    Ok(v.to_string())
}

/// prepatch：patch +1，预发布标识设为 [ident, 0]
pub fn inc_prepatch(input: &str, ident: &str) -> Result<String> {
    let mut v = parse_version(input)?;
    v.patch += 1;
    v.pre = Prerelease::new(&format!("{}.0", ident))?;
    v.build = BuildMetadata::EMPTY;
    Ok(v.to_string())
}

/// preminor：minor +1，patch 清零，预发布标识 [ident, 0]
pub fn inc_preminor(input: &str, ident: &str) -> Result<String> {
    let mut v = parse_version(input)?;
    v.minor += 1;
    v.patch = 0;
    v.pre = Prerelease::new(&format!("{}.0", ident))?;
    v.build = BuildMetadata::EMPTY;
    Ok(v.to_string())
}

/// premajor：major +1，低位清零，预发布标识 [ident, 0]
pub fn inc_premajor(input: &str, ident: &str) -> Result<String> {
    let mut v = parse_version(input)?;
    v.major += 1;
    v.minor = 0;
    v.patch = 0;
    v.pre = Prerelease::new(&format!("{}.0", ident))?;
    v.build = BuildMetadata::EMPTY;
    Ok(v.to_string())
}

/// prerelease 自增：已有预发布段时，最后一个数字标识 +1（无数字则追加 .0）；
/// 无预发布段时，patch +1 并创建 [ident, 0]
pub fn inc_prerelease(input: &str, ident: &str) -> Result<String> {
    let mut v = parse_version(input)?;
    if v.pre.is_empty() {
        v.patch += 1;
        v.pre = Prerelease::new(&format!("{}.0", ident))?;
        return Ok(v.to_string());
    }

    // 解析现有预发布标识
    let idents: Vec<String> = v.pre.as_str().split('.').map(|s| s.to_string()).collect();
    let mut new_idents = idents.clone();
    let bump = match idents.last().and_then(|s| s.parse::<u64>().ok()) {
        Some(n) => n + 1,
        None => {
            new_idents.push("0".to_string());
            0
        }
    };
    if !new_idents.is_empty() && new_idents.last().unwrap().chars().all(|c| c.is_ascii_digit()) {
        let last = new_idents.len() - 1;
        new_idents[last] = bump.to_string();
    }
    v.pre = Prerelease::new(&new_idents.join("."))?;
    v.build = BuildMetadata::EMPTY;
    Ok(v.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_loose() {
        assert!(parse_version("1.2.3").is_ok());
        assert!(parse_version("v1.2.3").is_ok());
        assert_eq!(parse_version("1.2").unwrap().to_string(), "1.2.0");
        assert_eq!(parse_version("1").unwrap().to_string(), "1.0.0");
        assert!(parse_version("abc").is_err());
        assert!(parse_version("1..2").is_err());
    }

    #[test]
    fn test_parse_overflow_no_panic() {
        // 超出 u64 范围的数字必须优雅报错，不能 panic（曾导致 parse::<u64>().unwrap() 崩溃）
        assert!(parse_version("99999999999999999999999999").is_err());
        assert!(parse_version("99999999999999999999999.1").is_err());
        assert!(parse_version("1.99999999999999999999999").is_err());
        // u64 最大值仍是合法版本号
        assert_eq!(parse_version("18446744073709551615").unwrap().to_string(), "18446744073709551615.0.0");
    }

    #[test]
    fn test_inc_basic() {
        assert_eq!(inc_major("1.2.3").unwrap(), "2.0.0");
        assert_eq!(inc_minor("1.2.3").unwrap(), "1.3.0");
        assert_eq!(inc_patch("1.2.3").unwrap(), "1.2.4");
        // 预发布版 release 递增只"毕业"为正式版，数字不变（对齐 npm semver）
        assert_eq!(inc_major("v1.2.3-beta.1").unwrap(), "1.2.3");
    }

    #[test]
    fn test_inc_prerelease_promotes_to_release() {
        // npm semver: 1.0.0-beta.1 < 1.0.0，patch/minor/major 都只去掉预发布标识
        assert_eq!(inc_patch("1.0.0-beta.1").unwrap(), "1.0.0");
        assert_eq!(inc_minor("1.0.0-beta.1").unwrap(), "1.0.0");
        assert_eq!(inc_major("1.0.0-beta.1").unwrap(), "1.0.0");
        // 无点分隔的预发布标识同样适用
        assert_eq!(inc_patch("1.0.0-beta1").unwrap(), "1.0.0");
        assert_eq!(inc_patch("1.0.0-rc.0").unwrap(), "1.0.0");
        // 构建元数据一并清除
        assert_eq!(inc_patch("1.0.0-beta.1+build.5").unwrap(), "1.0.0");
        // 正式版仍按常规递增
        assert_eq!(inc_patch("1.0.0").unwrap(), "1.0.1");
        assert_eq!(inc_minor("1.0.0").unwrap(), "1.1.0");
        assert_eq!(inc_major("1.0.0").unwrap(), "2.0.0");
    }

    #[test]
    fn test_inc_pre() {
        assert_eq!(inc_prepatch("1.2.3", "beta").unwrap(), "1.2.4-beta.0");
        assert_eq!(inc_preminor("1.2.3", "beta").unwrap(), "1.3.0-beta.0");
        assert_eq!(inc_premajor("1.2.3", "beta").unwrap(), "2.0.0-beta.0");
        assert_eq!(inc_prerelease("1.2.3-beta.0", "beta").unwrap(), "1.2.3-beta.1");
        assert_eq!(inc_prerelease("1.2.3-beta", "beta").unwrap(), "1.2.3-beta.0");
        assert_eq!(inc_prerelease("1.2.3", "beta").unwrap(), "1.2.4-beta.0");
    }

    #[test]
    fn test_prerelease_flag() {
        assert!(is_prerelease("0.0.22-beta.0"));
        assert!(!is_prerelease("1.0.0"));
    }
}
