//! STEP 参数列表、标量、引用和嵌套列表语法原语。

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use rcmg_core::{RcmgError, Result, XYZ};

use super::StepFile;

impl StepFile {
    /// 提取括号内的参数
    pub(super) fn extract_params(s: &str) -> Result<String> {
        let start = s
            .find('(')
            .ok_or_else(|| RcmgError::ParseError("Missing opening parenthesis".to_string()))?;
        let end = s
            .rfind(')')
            .ok_or_else(|| RcmgError::ParseError("Missing closing parenthesis".to_string()))?;
        Ok(s[start + 1..end].to_string())
    }

    /// 智能分割参数（尊重嵌套括号）
    pub(super) fn split_params(s: &str) -> Vec<String> {
        let mut result = Vec::new();
        let mut current = String::new();
        let mut depth = 0;

        for ch in s.chars() {
            match ch {
                '(' => {
                    depth += 1;
                    current.push(ch);
                }
                ')' => {
                    depth -= 1;
                    current.push(ch);
                }
                ',' if depth == 0 => {
                    result.push(current.trim().to_string());
                    current.clear();
                }
                _ => {
                    current.push(ch);
                }
            }
        }

        if !current.is_empty() {
            result.push(current.trim().to_string());
        }

        result
    }

    /// 解析字符串（去除引号）
    pub(super) fn parse_string(s: &str) -> Result<String> {
        let s = s.trim();
        if s.starts_with('\'') && s.ends_with('\'') {
            Ok(s[1..s.len() - 1].to_string())
        } else {
            Err(RcmgError::ParseError(format!("Invalid string: {}", s)))
        }
    }

    /// 解析坐标 (x, y, z)
    pub(super) fn parse_coords(s: &str) -> Result<XYZ<f32>> {
        let s = s.trim();
        if !s.starts_with('(') || !s.ends_with(')') {
            return Err(RcmgError::ParseError(format!("Invalid coords: {}", s)));
        }

        let content = &s[1..s.len() - 1];
        let parts = Self::split_params(content);
        if parts.len() != 3 {
            return Err(RcmgError::ParseError(format!("Invalid coords: {}", s)));
        }

        let x = Self::parse_float(&parts[0])?;
        let y = Self::parse_float(&parts[1])?;
        let z = Self::parse_float(&parts[2])?;

        Ok(XYZ::new(x, y, z))
    }

    /// 解析浮点数
    pub(super) fn parse_float(s: &str) -> Result<f32> {
        s.trim()
            .parse::<f32>()
            .map_err(|_| RcmgError::ParseError(format!("Invalid float: {}", s)))
    }

    /// 解析实体引用 #123
    pub(super) fn parse_reference(s: &str) -> Result<i32> {
        let s = s.trim();
        if !s.starts_with('#') {
            return Err(RcmgError::ParseError(format!("Invalid reference: {}", s)));
        }
        s[1..]
            .parse::<i32>()
            .map_err(|_| RcmgError::ParseError(format!("Invalid reference: {}", s)))
    }

    /// 解析可选的实体引用（可能是 $ 表示空）
    pub(super) fn parse_optional_reference(s: &str) -> Result<Option<i32>> {
        let s = s.trim();
        if s == "$" {
            Ok(None)
        } else {
            Ok(Some(Self::parse_reference(s)?))
        }
    }

    /// 解析布尔值 (.T. 或 .F.)
    pub(super) fn parse_bool(s: &str) -> Result<bool> {
        let s = s.trim();
        match s {
            ".T." => Ok(true),
            ".F." => Ok(false),
            _ => Err(RcmgError::ParseError(format!("Invalid boolean: {}", s))),
        }
    }

    /// 解析引用列表 (#1, #2, #3)
    pub(super) fn parse_reference_list(s: &str) -> Result<Vec<i32>> {
        let s = s.trim();
        if !s.starts_with('(') || !s.ends_with(')') {
            return Err(RcmgError::ParseError(format!(
                "Invalid reference list: {}",
                s
            )));
        }

        let content = &s[1..s.len() - 1];
        if content.is_empty() {
            return Ok(Vec::new());
        }

        Self::split_params(content)
            .iter()
            .map(|part| Self::parse_reference(part.trim()))
            .collect()
    }

    /// 解析整数
    pub(super) fn parse_int(s: &str) -> Result<i32> {
        s.trim()
            .parse::<i32>()
            .map_err(|_| RcmgError::ParseError(format!("Invalid integer: {}", s)))
    }

    /// 解析浮点数列表 (1.0, 2.0, 3.0)
    pub(super) fn parse_float_list(s: &str) -> Result<Vec<f32>> {
        let s = s.trim();
        if !s.starts_with('(') || !s.ends_with(')') {
            return Err(RcmgError::ParseError(format!("Invalid float list: {}", s)));
        }

        let content = &s[1..s.len() - 1];
        if content.is_empty() {
            return Ok(Vec::new());
        }

        Self::split_params(content)
            .iter()
            .map(|part| Self::parse_float(part.trim()))
            .collect()
    }

    /// 解析整数列表 (1, 2, 3)
    pub(super) fn parse_int_list(s: &str) -> Result<Vec<i32>> {
        let s = s.trim();
        if !s.starts_with('(') || !s.ends_with(')') {
            return Err(RcmgError::ParseError(format!("Invalid int list: {}", s)));
        }

        let content = &s[1..s.len() - 1];
        if content.is_empty() {
            return Ok(Vec::new());
        }

        Self::split_params(content)
            .iter()
            .map(|part| Self::parse_int(part.trim()))
            .collect()
    }

    /// 解析二维引用列表 ((#1, #2), (#3, #4))
    pub(super) fn parse_reference_list_2d(s: &str) -> Result<Vec<Vec<i32>>> {
        let s = s.trim();
        if !s.starts_with('(') || !s.ends_with(')') {
            return Err(RcmgError::ParseError(format!(
                "Invalid 2D reference list: {}",
                s
            )));
        }

        let content = &s[1..s.len() - 1];
        if content.is_empty() {
            return Ok(Vec::new());
        }

        Self::split_params(content)
            .iter()
            .map(|part| Self::parse_reference_list(part.trim()))
            .collect()
    }
}
