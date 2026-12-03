//! IGES Global Section 的分隔符、比例和长度单位语义。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;

use rcmg_core::{RcmgError, Result};

/// IGES 标准长度单位。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IgesLengthUnit {
    /// 英寸。
    Inch,
    /// 毫米。
    Millimeter,
    /// 英尺。
    Foot,
    /// 英里。
    Mile,
    /// 米。
    Meter,
    /// 千米。
    Kilometer,
    /// 密耳，即千分之一英寸。
    Mil,
    /// 微米。
    Micrometer,
    /// 厘米。
    Centimeter,
    /// 微英寸。
    Microinch,
    /// Unit Flag 3 指定的非标准单位名称。
    Other(String),
}

impl IgesLengthUnit {
    /// 返回规范化单位名称。
    pub fn name(&self) -> &str {
        match self {
            Self::Inch => "inch",
            Self::Millimeter => "millimeter",
            Self::Foot => "foot",
            Self::Mile => "mile",
            Self::Meter => "meter",
            Self::Kilometer => "kilometer",
            Self::Mil => "mil",
            Self::Micrometer => "micrometer",
            Self::Centimeter => "centimeter",
            Self::Microinch => "microinch",
            Self::Other(name) => name,
        }
    }

    /// 返回一个单位对应的米数；未知自定义单位返回 `None`。
    pub fn meters_per_unit(&self) -> Option<f64> {
        match self {
            Self::Inch => Some(0.0254),
            Self::Millimeter => Some(0.001),
            Self::Foot => Some(0.3048),
            Self::Mile => Some(1609.344),
            Self::Meter => Some(1.0),
            Self::Kilometer => Some(1000.0),
            Self::Mil => Some(0.000_025_4),
            Self::Micrometer => Some(0.000_001),
            Self::Centimeter => Some(0.01),
            Self::Microinch => Some(0.000_000_025_4),
            Self::Other(_) => None,
        }
    }
}

/// IGES Global Section 中影响几何解释的公共元数据。
#[derive(Debug, Clone, PartialEq)]
pub struct IgesGlobalSection {
    /// 参数分隔符，标准默认值为逗号。
    pub parameter_delimiter: char,
    /// 记录终止符，标准默认值为分号。
    pub record_delimiter: char,
    /// 发送方产品显示名称。
    pub product_name: Option<String>,
    /// 来源文件名。
    pub file_name: Option<String>,
    /// 发送方产品稳定标识。
    pub sender_product_id: Option<String>,
    /// Model Space Scale，模型坐标到声明单位的比例。
    pub model_space_scale: f64,
    /// 文件声明的长度单位。
    pub length_unit: Option<IgesLengthUnit>,
}

impl Default for IgesGlobalSection {
    fn default() -> Self {
        Self {
            parameter_delimiter: ',', record_delimiter: ';',
            product_name: None, file_name: None, sender_product_id: None,
            model_space_scale: 1.0, length_unit: None,
        }
    }
}

impl IgesGlobalSection {
    /// 返回一个模型坐标对应的米数。
    pub fn meters_per_model_unit(&self) -> Option<f64> {
        let meters = self.length_unit.as_ref()?.meters_per_unit()? * self.model_space_scale;
        meters.is_finite().then_some(meters).filter(|value| *value > 0.0)
    }
}

pub(crate) fn parse_global(data: &str) -> Result<IgesGlobalSection> {
    let data = data.trim_end();
    if data.is_empty() { return Ok(IgesGlobalSection::default()) }
    let (parameter, after_parameter) = hollerith(data, 0)?;
    let parameter_delimiter = one_ascii_char(&parameter, "参数分隔符")?;
    let cursor = consume(data, after_parameter, parameter_delimiter)?;
    let (record, after_record) = hollerith(data, cursor)?;
    let record_delimiter = one_ascii_char(&record, "记录终止符")?;
    let mut fields = vec![parameter, record];
    let mut cursor = after_record;
    if byte_at(data, cursor) == Some(parameter_delimiter as u8) { cursor += 1; }
    while cursor < data.len() && byte_at(data, cursor) != Some(record_delimiter as u8) {
        if byte_at(data, cursor) == Some(parameter_delimiter as u8) {
            fields.push(String::new());
            cursor += 1;
            continue;
        }
        let (value, next) = token(data, cursor, parameter_delimiter, record_delimiter)?;
        fields.push(value);
        cursor = next;
        if byte_at(data, cursor) == Some(parameter_delimiter as u8) { cursor += 1; }
    }
    let model_space_scale = optional_f64(fields.get(12)).unwrap_or(1.0);
    if !model_space_scale.is_finite() || model_space_scale <= 0.0 {
        return Err(parse_error("IGES Model Space Scale 必须是有限正数"));
    }
    let unit_flag = optional_i32(fields.get(13));
    let unit_name = fields.get(14).map(String::as_str).unwrap_or_default();
    Ok(IgesGlobalSection {
        parameter_delimiter, record_delimiter, model_space_scale,
        product_name: non_empty(fields.get(2)),
        file_name: non_empty(fields.get(3)),
        sender_product_id: non_empty(fields.get(11)),
        length_unit: unit_flag.map(|flag| length_unit(flag, unit_name)),
    })
}

fn length_unit(flag: i32, name: &str) -> IgesLengthUnit {
    match flag {
        1 => IgesLengthUnit::Inch,
        2 => IgesLengthUnit::Millimeter,
        4 => IgesLengthUnit::Foot,
        5 => IgesLengthUnit::Mile,
        6 => IgesLengthUnit::Meter,
        7 => IgesLengthUnit::Kilometer,
        8 => IgesLengthUnit::Mil,
        9 => IgesLengthUnit::Micrometer,
        10 => IgesLengthUnit::Centimeter,
        11 => IgesLengthUnit::Microinch,
        _ => custom_unit(name),
    }
}

fn custom_unit(name: &str) -> IgesLengthUnit {
    match name.trim().to_ascii_lowercase().as_str() {
        "in" | "inch" | "inches" => IgesLengthUnit::Inch,
        "mm" | "millimeter" | "millimeters" => IgesLengthUnit::Millimeter,
        "ft" | "foot" | "feet" => IgesLengthUnit::Foot,
        "m" | "meter" | "meters" => IgesLengthUnit::Meter,
        "km" | "kilometer" | "kilometers" => IgesLengthUnit::Kilometer,
        "um" | "micron" | "micrometer" => IgesLengthUnit::Micrometer,
        "cm" | "centimeter" | "centimeters" => IgesLengthUnit::Centimeter,
        value => IgesLengthUnit::Other(value.to_string()),
    }
}

fn token(data: &str, start: usize, parameter: char, record: char) -> Result<(String, usize)> {
    if starts_hollerith(data, start) { return hollerith(data, start) }
    let mut cursor = start;
    while cursor < data.len() {
        let byte = data.as_bytes()[cursor];
        if byte == parameter as u8 || byte == record as u8 { break }
        cursor += 1;
    }
    Ok((data[start..cursor].trim().to_string(), cursor))
}

fn hollerith(data: &str, start: usize) -> Result<(String, usize)> {
    let mut cursor = start;
    while byte_at(data, cursor).is_some_and(|byte| byte.is_ascii_digit()) { cursor += 1; }
    if cursor == start || !matches!(byte_at(data, cursor), Some(b'H' | b'h')) {
        return Err(parse_error("IGES Global Section Hollerith 字段无效"));
    }
    let count = data[start..cursor].parse::<usize>()
        .map_err(|_| parse_error("IGES Hollerith 长度无效"))?;
    let value_start = cursor + 1;
    let value_end = value_start.checked_add(count)
        .ok_or_else(|| parse_error("IGES Hollerith 长度溢出"))?;
    let value = data.get(value_start..value_end)
        .ok_or_else(|| parse_error("IGES Hollerith 内容被截断"))?;
    Ok((value.to_string(), value_end))
}

fn starts_hollerith(data: &str, start: usize) -> bool {
    let mut cursor = start;
    while byte_at(data, cursor).is_some_and(|byte| byte.is_ascii_digit()) { cursor += 1; }
    cursor > start && matches!(byte_at(data, cursor), Some(b'H' | b'h'))
}

fn consume(data: &str, cursor: usize, delimiter: char) -> Result<usize> {
    (byte_at(data, cursor) == Some(delimiter as u8)).then_some(cursor + 1)
        .ok_or_else(|| parse_error(format!("IGES Global Section 缺少分隔符 {delimiter}")))
}

fn one_ascii_char(value: &str, label: &str) -> Result<char> {
    let mut chars = value.chars();
    let value = chars.next().filter(|value| value.is_ascii())
        .ok_or_else(|| parse_error(format!("IGES {label}无效")))?;
    if chars.next().is_some() { return Err(parse_error(format!("IGES {label}必须是单字符"))) }
    Ok(value)
}

fn optional_f64(value: Option<&String>) -> Option<f64> {
    value.and_then(|value| value.trim().replace(['D', 'd'], "E").parse().ok())
}

fn optional_i32(value: Option<&String>) -> Option<i32> {
    value.and_then(|value| value.trim().parse().ok())
}

fn non_empty(value: Option<&String>) -> Option<String> {
    value
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

fn byte_at(data: &str, index: usize) -> Option<u8> { data.as_bytes().get(index).copied() }

fn parse_error(message: impl Into<String>) -> RcmgError {
    RcmgError::ParseError(message.into())
}
