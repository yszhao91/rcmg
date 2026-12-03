//! IGES Directory/Parameter 实体编号与固定 80 列文件写入。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::{IgesExportError, IgesExportOptions};

struct Entity {
    entity_type: i32,
    form: i32,
    transform: Option<i32>,
    label: String,
    parameters: String,
}

pub(super) struct IgesWriter { entities: Vec<Entity> }

impl IgesWriter {
    pub(super) fn new() -> Self { Self { entities: Vec::new() } }

    pub(super) fn add(
        &mut self,
        entity_type: i32,
        form: i32,
        transform: Option<i32>,
        label: &str,
        values: Vec<String>,
    ) -> i32 {
        let sequence = self.entities.len() as i32 * 2 + 1;
        let mut parameters = entity_type.to_string();
        if !values.is_empty() {
            parameters.push(',');
            parameters.push_str(&values.join(","));
        }
        parameters.push(';');
        self.entities.push(Entity {
            entity_type, form, transform, label: label.to_string(), parameters,
        });
        sequence
    }

    pub(super) fn finish(
        self,
        options: &IgesExportOptions,
        maximum_coordinate: f32,
    ) -> Result<String, IgesExportError> {
        let start = "Xor Engine exact manifold B-Rep";
        let global = global_parameters(options, maximum_coordinate);
        let start_records = chunks(start, 72)?;
        let global_records = chunks(&global, 72)?;
        let parameter_chunks = self.entities.iter().map(|entity| chunks(&entity.parameters, 64))
            .collect::<Result<Vec<_>, _>>()?;
        let mut parameter_pointer = 1_i32;
        let mut directory = Vec::with_capacity(self.entities.len());
        for (index, entity) in self.entities.iter().enumerate() {
            let count = parameter_chunks[index].len() as i32;
            directory.push(directory_lines(
                entity, parameter_pointer, count, index as i32 * 2 + 1,
            )?);
            parameter_pointer += count;
        }
        let mut output = String::new();
        append_section(&mut output, &start_records, 'S')?;
        append_section(&mut output, &global_records, 'G')?;
        for lines in &directory {
            output.push_str(&lines.0); output.push('\n');
            output.push_str(&lines.1); output.push('\n');
        }
        let mut parameter_sequence = 1_i32;
        for (index, records) in parameter_chunks.iter().enumerate() {
            let directory_sequence = index as i32 * 2 + 1;
            for record in records {
                output.push_str(&format!(
                    "{record:<64}{directory_sequence:>8}P{parameter_sequence:>7}\n"
                ));
                parameter_sequence += 1;
            }
        }
        let terminate = format!(
            "S{:>7}G{:>7}D{:>7}P{:>7}",
            start_records.len(), global_records.len(), directory.len() * 2,
            parameter_sequence - 1,
        );
        output.push_str(&fixed_record(&terminate, 72, 'T', 1)?);
        output.push('\n');
        Ok(output)
    }
}

pub(super) fn number(value: f32) -> String {
    if value == 0.0 { "0.0".to_string() } else { format!("{value:.9E}") }
}

pub(super) fn integer(value: usize) -> String { value.to_string() }

pub(super) fn boolean(value: bool) -> String { if value { "1" } else { "0" }.to_string() }

fn directory_lines(
    entity: &Entity,
    parameter_pointer: i32,
    parameter_count: i32,
    sequence: i32,
) -> Result<(String, String), IgesExportError> {
    if entity.label.len() > 8 || !entity.label.is_ascii() {
        return Err(IgesExportError::InvalidInput("IGES Directory label 必须是不超过 8 字节的 ASCII".into()));
    }
    let first = format!(
        "{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}",
        entity.entity_type, parameter_pointer, 0, 0, 0, 0,
        entity.transform.unwrap_or(0), 0, 0,
    );
    let second = format!(
        "{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:<8}{:>8}",
        entity.entity_type, 0, 0, parameter_count, entity.form, 0, 0, entity.label, 0,
    );
    Ok((fixed_record(&first, 72, 'D', sequence)?,
        fixed_record(&second, 72, 'D', sequence + 1)?))
}

fn global_parameters(options: &IgesExportOptions, maximum_coordinate: f32) -> String {
    let date = hollerith("19700101.000000");
    let fields = [
        "1H,".to_string(), "1H;".to_string(), hollerith(&options.product_name),
        hollerith(&options.file_name), hollerith("Xor"), hollerith("xor-modeler"),
        "32".to_string(), "38".to_string(), "7".to_string(), "308".to_string(),
        "15".to_string(), hollerith(&options.product_id), "1.0".to_string(),
        options.length_unit.flag().to_string(), hollerith(options.length_unit.global_name()),
        "8".to_string(), "1.0".to_string(), date.clone(),
        number(options.minimum_resolution), number(maximum_coordinate.max(1.0)),
        "0H".to_string(), "0H".to_string(), "11".to_string(), "0".to_string(),
        date, "0H".to_string(),
    ];
    format!("{};", fields.join(","))
}

fn hollerith(value: &str) -> String { format!("{}H{value}", value.len()) }

fn append_section(output: &mut String, records: &[String], section: char) -> Result<(), IgesExportError> {
    for (index, record) in records.iter().enumerate() {
        output.push_str(&fixed_record(record, 72, section, index + 1)?);
        output.push('\n');
    }
    Ok(())
}

fn fixed_record(
    data: &str,
    width: usize,
    section: char,
    sequence: impl core::fmt::Display,
) -> Result<String, IgesExportError> {
    if !data.is_ascii() || data.len() > width {
        return Err(IgesExportError::InvalidInput(format!("IGES {section} 记录宽度或字符集无效")));
    }
    Ok(format!("{data:<width$}{section}{sequence:>7}"))
}

fn chunks(value: &str, width: usize) -> Result<Vec<String>, IgesExportError> {
    if !value.is_ascii() {
        return Err(IgesExportError::InvalidInput("IGES 记录必须使用 ASCII".into()));
    }
    if value.is_empty() { return Ok(alloc::vec![String::new()]) }
    Ok(value.as_bytes().chunks(width).map(|chunk| {
        core::str::from_utf8(chunk).unwrap_or_default().to_string()
    }).collect())
}
