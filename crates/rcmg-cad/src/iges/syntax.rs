//! IGES 数值参数语法原语。

use alloc::format;
use rcmg_core::{RcmgError, Result};

use super::IgesFile;

impl IgesFile {
    /// 解析整数
    pub(super) fn parse_int(s: &str) -> Result<i32> {
        s.trim()
            .parse::<i32>()
            .map_err(|_| RcmgError::ParseError(format!("Invalid integer: {}", s)))
    }

    /// 解析浮点数
    #[allow(dead_code)]
    pub(super) fn parse_float(s: &str) -> Result<f32> {
        s.trim().replace(['D', 'd'], "E")
            .parse::<f32>()
            .map_err(|_| RcmgError::ParseError(format!("Invalid float: {}", s)))
    }
}
