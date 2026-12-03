//! 不依赖文件名的精确交换格式探测。

use super::model::{ExactExchangeError, ExactExchangeFormat, ExactExchangeStage};

/// 根据标准文件签名探测 STEP 或 IGES。
pub fn detect_exact_format(content: &str) -> Result<ExactExchangeFormat, ExactExchangeError> {
    let content = content.trim_start_matches('\u{feff}');
    let upper_prefix = content.get(..content.len().min(4096)).unwrap_or(content).to_ascii_uppercase();
    let step = upper_prefix.contains("ISO-10303-21") && upper_prefix.contains("HEADER;");
    let mut iges_start = false;
    let mut iges_directory = false;
    let mut iges_parameter = false;
    for line in content.lines().take(4096) {
        match line.as_bytes().get(72).copied() {
            Some(b'S') => iges_start = true,
            Some(b'D') => iges_directory = true,
            Some(b'P') => iges_parameter = true,
            _ => {}
        }
    }
    let iges = iges_start && iges_directory && iges_parameter;
    match (step, iges) {
        (true, false) => Ok(ExactExchangeFormat::Step),
        (false, true) => Ok(ExactExchangeFormat::Iges),
        (true, true) => Err(ExactExchangeError::new(None, ExactExchangeStage::Detection,
            "内容同时匹配 STEP 与 IGES 签名")),
        (false, false) => Err(ExactExchangeError::new(None, ExactExchangeStage::Detection,
            "内容不包含有效 STEP 或 IGES 标准签名")),
    }
}
