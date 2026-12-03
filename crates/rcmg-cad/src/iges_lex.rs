//! IGES 80 列固定记录和目录参数关联词法层。

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use rcmg_core::{RcmgError, Result};

pub(crate) struct IgesRecords {
    pub start_text: String,
    pub global_text: String,
    pub directory: Vec<IgesDirectoryRecord>,
}

pub(crate) struct IgesDirectoryRecord {
    pub entity_type: i32,
    pub form_number: i32,
    pub transformation_pointer: Option<i32>,
    pub level: Option<i32>,
    pub label: Option<String>,
    pub sequence: i32,
    pub parameter_data: String,
}

struct RawDirectory {
    entity_type: i32,
    parameter_pointer: i32,
    parameter_line_count: usize,
    form_number: i32,
    transformation_pointer: Option<i32>,
    level: Option<i32>,
    label: Option<String>,
    sequence: i32,
}

pub(crate) fn parse_records(content: &str) -> Result<IgesRecords> {
    if !content.is_ascii() {
        return Err(parse_error("IGES 固定记录必须使用 ASCII"));
    }
    let lines = content.lines().collect::<Vec<_>>();
    let mut start_text = String::new();
    let mut global_text = String::new();
    let mut directory_lines = Vec::new();
    let mut parameters = BTreeMap::<i32, String>::new();
    let mut fallback_parameter_sequence = 1_i32;
    for line in &lines {
        if line.len() < 73 {
            continue;
        }
        match line.as_bytes()[72] {
            b'S' => start_text.push_str(field(line, 0, 72)?.trim_end()),
            b'G' => global_text.push_str(field(line, 0, 72)?),
            b'D' => directory_lines.push(*line),
            b'P' => {
                let record_sequence = sequence(line).unwrap_or(fallback_parameter_sequence);
                fallback_parameter_sequence = record_sequence.saturating_add(1);
                parameters.insert(record_sequence, field(line, 0, 64)?.to_string());
            }
            b'T' => {}
            value => return Err(parse_error(format!("未知 IGES 记录段: {}", value as char))),
        }
    }
    if directory_lines.len() % 2 != 0 {
        return Err(parse_error("IGES Directory Entry 记录没有成对出现"));
    }
    let mut raw = Vec::new();
    for (index, pair) in directory_lines.as_chunks::<2>().0.iter().enumerate() {
        let first_type = integer(field(pair[0], 0, 8)?)?;
        let second_type = integer(field(pair[1], 0, 8)?)?;
        if first_type != second_type {
            return Err(parse_error(format!(
                "IGES 目录记录实体类型不一致: {first_type}/{second_type}"
            )));
        }
        let pointer = integer(field(pair[0], 8, 16)?)?;
        let transformation_pointer =
            optional_integer(field(pair[0], 48, 56)?).filter(|value| *value != 0);
        let level = optional_integer(field(pair[0], 32, 40)?).filter(|value| *value != 0);
        let label = non_empty(field(pair[1], 56, 64)?);
        let line_count = integer(field(pair[1], 24, 32)?)?;
        let form_number = integer(field(pair[1], 32, 40)?)?;
        let record_sequence = sequence(pair[0]).unwrap_or((index as i32) * 2 + 1);
        if pointer <= 0 || line_count <= 0 {
            return Err(parse_error(format!(
                "IGES 实体 D{record_sequence} 的参数指针或行数无效"
            )));
        }
        raw.push(RawDirectory {
            entity_type: first_type,
            parameter_pointer: pointer,
            parameter_line_count: line_count as usize,
            form_number,
            transformation_pointer,
            level,
            label,
            sequence: record_sequence,
        });
    }
    let mut directory = Vec::with_capacity(raw.len());
    for entry in raw {
        let mut parameter_data = String::new();
        for offset in 0..entry.parameter_line_count {
            let record_sequence = entry.parameter_pointer.saturating_add(offset as i32);
            let line = parameters.get(&record_sequence).ok_or_else(|| {
                parse_error(format!(
                    "IGES 实体 D{} 缺少参数记录 P{record_sequence}",
                    entry.sequence,
                ))
            })?;
            parameter_data.push_str(line.trim_end());
        }
        if !parameter_data.trim_end().ends_with(';') {
            return Err(parse_error(format!(
                "IGES 实体 D{} 参数没有终止符",
                entry.sequence
            )));
        }
        directory.push(IgesDirectoryRecord {
            entity_type: entry.entity_type,
            form_number: entry.form_number,
            transformation_pointer: entry.transformation_pointer,
            level: entry.level,
            label: entry.label,
            sequence: entry.sequence,
            parameter_data,
        });
    }
    Ok(IgesRecords {
        start_text,
        global_text,
        directory,
    })
}

fn field(line: &str, start: usize, end: usize) -> Result<&str> {
    line.get(start..end)
        .ok_or_else(|| parse_error("IGES 固定记录宽度不足"))
}

fn sequence(line: &str) -> Option<i32> {
    line.get(73..80).and_then(|value| value.trim().parse().ok())
}

fn integer(value: &str) -> Result<i32> {
    value
        .trim()
        .parse()
        .map_err(|_| parse_error(format!("IGES 整数字段无效: {value}")))
}

fn optional_integer(value: &str) -> Option<i32> {
    value.trim().parse().ok()
}

fn non_empty(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

fn parse_error(message: impl Into<String>) -> RcmgError {
    RcmgError::ParseError(message.into())
}
