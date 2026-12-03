//! BOM 确定性 CSV/TSV 导出。

use super::model::{BOMPartSource, BOMPropertyRollup, BillOfMaterials};
use crate::assembly::PartFormat;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// BOM 文本表格格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BOMDelimitedFormat {
    /// 逗号分隔格式。
    Csv,
    /// 制表符分隔格式。
    Tsv,
}

/// BOM 文本导出列选项。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BOMExportOptions {
    /// 输出文本格式。
    pub format: BOMDelimitedFormat,
    /// 是否输出零件来源列。
    pub include_source: bool,
    /// 是否输出实例路径列。
    pub include_instance_paths: bool,
    /// 是否输出自定义属性列。
    pub include_custom_properties: bool,
}

impl Default for BOMExportOptions {
    fn default() -> Self {
        Self {
            format: BOMDelimitedFormat::Csv,
            include_source: true,
            include_instance_paths: false,
            include_custom_properties: true,
        }
    }
}

impl BillOfMaterials {
    /// 生成确定性 UTF-8 CSV 或 TSV 文本。
    pub fn to_delimited(&self, options: BOMExportOptions) -> String {
        let delimiter = match options.format {
            BOMDelimitedFormat::Csv => ',',
            BOMDelimitedFormat::Tsv => '\t',
        };
        let custom_columns = custom_columns(self, options.include_custom_properties);
        let mut header = [
            "item_number", "part_id", "part_number", "part_name", "description", "quantity",
            "material", "unit_mass_kg", "total_mass_kg", "suppressed_quantity",
            "reference_quantity", "parent_path",
        ]
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
        if options.include_source {
            header.push("source".to_string());
        }
        if options.include_instance_paths {
            header.push("instance_paths".to_string());
        }
        header.extend(custom_columns.iter().map(|name| format!("property.{name}")));

        let mut output = String::new();
        push_row(&mut output, &header, delimiter);
        for item in &self.items {
            let mut row = alloc::vec![
                item.item_number.clone(),
                item.part_id.raw().to_string(),
                item.part_number.clone(),
                item.part_name.clone(),
                item.description.clone().unwrap_or_default(),
                item.quantity.to_string(),
                item.material.clone().unwrap_or_default(),
                item.unit_mass.map(|value| value.to_string()).unwrap_or_default(),
                item.mass.map(|value| value.to_string()).unwrap_or_default(),
                item.suppressed_quantity.to_string(),
                item.reference_quantity.to_string(),
                item.parent_path.clone().unwrap_or_default(),
            ];
            if options.include_source {
                row.push(source_text(&item.source));
            }
            if options.include_instance_paths {
                row.push(item.instance_paths.join(" | "));
            }
            row.extend(custom_columns.iter().map(|name| {
                item.custom_properties
                    .get(name)
                    .map(property_text)
                    .unwrap_or_default()
            }));
            push_row(&mut output, &row, delimiter);
        }
        output
    }
}

fn custom_columns(report: &BillOfMaterials, enabled: bool) -> Vec<String> {
    if !enabled {
        return Vec::new();
    }
    report
        .items
        .iter()
        .flat_map(|item| item.custom_properties.keys().cloned())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn property_text(value: &BOMPropertyRollup) -> String {
    match value {
        BOMPropertyRollup::Uniform(value) => value.clone(),
        BOMPropertyRollup::Mixed(values) => format!("mixed:[{}]", values.join(" | ")),
        BOMPropertyRollup::PartiallyMissing(values) => {
            format!("partially_missing:[{}]", values.join(" | "))
        }
    }
}

fn source_text(source: &BOMPartSource) -> String {
    match source {
        BOMPartSource::Catalog { catalog_id } => format!("catalog:{catalog_id}"),
        BOMPartSource::External { path, format } => {
            format!("external:{}:{path}", format_name(*format))
        }
        BOMPartSource::Internal => "internal".to_string(),
        BOMPartSource::Parametric { generator } => format!("parametric:{generator}"),
        BOMPartSource::Missing => "missing".to_string(),
    }
}

fn format_name(value: PartFormat) -> &'static str {
    match value {
        PartFormat::STEP => "step",
        PartFormat::IGES => "iges",
        PartFormat::STL => "stl",
        PartFormat::OBJ => "obj",
        PartFormat::Native => "native",
        PartFormat::Unknown => "unknown",
    }
}

fn push_row(output: &mut String, cells: &[String], delimiter: char) {
    for (index, cell) in cells.iter().enumerate() {
        if index > 0 {
            output.push(delimiter);
        }
        push_cell(output, cell, delimiter);
    }
    output.push_str("\r\n");
}

fn push_cell(output: &mut String, value: &str, delimiter: char) {
    let quoted = value.contains(delimiter)
        || value.contains('"')
        || value.contains('\n')
        || value.contains('\r');
    if !quoted {
        output.push_str(value);
        return;
    }
    output.push('"');
    for character in value.chars() {
        if character == '"' {
            output.push_str("\"\"");
        } else {
            output.push(character);
        }
    }
    output.push('"');
}
