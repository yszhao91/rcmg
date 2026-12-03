//! IFC STEP 文件 I/O
//!
//! 简化 IFC 风格元数据读写；不解析完整标准字段、引用图、位姿或几何表示。

use crate::{IfcEntity, IfcEntityType};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use rcmg_core::{Quat, XYZ};

#[cfg(feature = "std")]
use std::io::{self, BufRead, Write};

/// IFC 文件解析错误
#[derive(Debug, Clone)]
pub enum IfcParseError {
    /// 无效的文件格式
    InvalidFormat(String),
    /// 缺少必需字段
    MissingField(String),
    /// 无效的实体类型
    InvalidEntityType(String),
    /// 解析数值失败
    ParseNumberError(String),
    /// I/O 错误
    #[cfg(feature = "std")]
    IoError(String),
}

#[cfg(feature = "std")]
impl From<io::Error> for IfcParseError {
    fn from(err: io::Error) -> Self {
        IfcParseError::IoError(err.to_string())
    }
}

/// 逐行简化解析器：只转换墙/柱/梁/板的名称和 GUID，忽略其余实体类型。
pub struct IfcParser {
    entities: Vec<ParsedEntity>,
}

#[derive(Debug, Clone)]
struct ParsedEntity {
    _id: usize,
    entity_type: String,
    fields: Vec<String>,
}

impl IfcParser {
    /// 创建新的解析器
    pub fn new() -> Self {
        Self {
            entities: Vec::new(),
        }
    }

    /// 读取简化实体行；输出位置为零、旋转为单位值，不解析几何/placement 引用。
    pub fn parse_str(&mut self, content: &str) -> Result<Vec<IfcEntity>, IfcParseError> {
        self.entities.clear();

        // 解析 STEP 实体
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty()
                || line.starts_with("ISO-")
                || line.starts_with("HEADER")
                || line.starts_with("ENDSEC")
                || line.starts_with("DATA")
                || line.starts_with("END-ISO")
            {
                continue;
            }

            if line.starts_with('#') {
                self.parse_entity_line(line)?;
            }
        }

        // 转换为 IFC 实体
        self.convert_entities()
    }

    #[cfg(feature = "std")]
    /// 按 parse_str 的同一简化合同读取文件，不代表任意 IFC 标准文件支持。
    pub fn parse_file(&mut self, path: &str) -> Result<Vec<IfcEntity>, IfcParseError> {
        let file = std::fs::File::open(path)?;
        let reader = io::BufReader::new(file);
        let mut content = String::new();

        for line in reader.lines() {
            let line = line?;
            content.push_str(&line);
            content.push('\n');
        }

        self.parse_str(&content)
    }

    fn parse_entity_line(&mut self, line: &str) -> Result<(), IfcParseError> {
        // 格式: #123=IFCWALL('guid','name',...);
        let eq_pos = line.find('=').ok_or_else(|| {
            IfcParseError::InvalidFormat("Missing '=' in entity line".to_string())
        })?;

        let id_str = &line[1..eq_pos].trim();
        let id = id_str.parse::<usize>().map_err(|_| {
            IfcParseError::ParseNumberError(format!("Invalid entity ID: {}", id_str))
        })?;

        let rest = &line[eq_pos + 1..].trim();
        let paren_pos = rest.find('(').ok_or_else(|| {
            IfcParseError::InvalidFormat("Missing '(' in entity line".to_string())
        })?;

        let entity_type = rest[..paren_pos].trim().to_string();

        let end_paren = rest.rfind(')').ok_or_else(|| {
            IfcParseError::InvalidFormat("Missing ')' in entity line".to_string())
        })?;

        let fields_str = &rest[paren_pos + 1..end_paren];
        let fields = self.parse_fields(fields_str);

        self.entities.push(ParsedEntity {
            _id: id,
            entity_type,
            fields,
        });

        Ok(())
    }

    fn parse_fields(&self, fields_str: &str) -> Vec<String> {
        let mut fields = Vec::new();
        let mut current = String::new();
        let mut in_quotes = false;
        let mut depth = 0;

        for ch in fields_str.chars() {
            match ch {
                '\'' => {
                    in_quotes = !in_quotes;
                    current.push(ch);
                }
                '(' => {
                    depth += 1;
                    current.push(ch);
                }
                ')' => {
                    depth -= 1;
                    current.push(ch);
                }
                ',' if !in_quotes && depth == 0 => {
                    fields.push(current.trim().to_string());
                    current.clear();
                }
                _ => current.push(ch),
            }
        }

        if !current.is_empty() {
            fields.push(current.trim().to_string());
        }

        fields
    }

    fn convert_entities(&self) -> Result<Vec<IfcEntity>, IfcParseError> {
        let mut entities = Vec::new();

        for parsed in &self.entities {
            match parsed.entity_type.as_str() {
                "IFCWALL" => {
                    if let Some(entity) = self.parse_wall(parsed)? {
                        entities.push(entity);
                    }
                }
                "IFCCOLUMN" => {
                    if let Some(entity) = self.parse_column(parsed)? {
                        entities.push(entity);
                    }
                }
                "IFCBEAM" => {
                    if let Some(entity) = self.parse_beam(parsed)? {
                        entities.push(entity);
                    }
                }
                "IFCSLAB" => {
                    if let Some(entity) = self.parse_slab(parsed)? {
                        entities.push(entity);
                    }
                }
                _ => {
                    // 忽略不支持的实体类型
                }
            }
        }

        Ok(entities)
    }

    fn parse_wall(&self, parsed: &ParsedEntity) -> Result<Option<IfcEntity>, IfcParseError> {
        if parsed.fields.len() < 2 {
            return Ok(None);
        }

        let guid = self.extract_string(&parsed.fields[0]);
        let name = self.extract_string(&parsed.fields[1]);

        Ok(Some(IfcEntity::new(
            guid,
            IfcEntityType::Wall,
            name,
            XYZ::new(0.0, 0.0, 0.0),
            Quat::identity(),
        )))
    }

    fn parse_column(&self, parsed: &ParsedEntity) -> Result<Option<IfcEntity>, IfcParseError> {
        if parsed.fields.len() < 2 {
            return Ok(None);
        }

        let guid = self.extract_string(&parsed.fields[0]);
        let name = self.extract_string(&parsed.fields[1]);

        Ok(Some(IfcEntity::new(
            guid,
            IfcEntityType::Column,
            name,
            XYZ::new(0.0, 0.0, 0.0),
            Quat::identity(),
        )))
    }

    fn parse_beam(&self, parsed: &ParsedEntity) -> Result<Option<IfcEntity>, IfcParseError> {
        if parsed.fields.len() < 2 {
            return Ok(None);
        }

        let guid = self.extract_string(&parsed.fields[0]);
        let name = self.extract_string(&parsed.fields[1]);

        Ok(Some(IfcEntity::new(
            guid,
            IfcEntityType::Beam,
            name,
            XYZ::new(0.0, 0.0, 0.0),
            Quat::identity(),
        )))
    }

    fn parse_slab(&self, parsed: &ParsedEntity) -> Result<Option<IfcEntity>, IfcParseError> {
        if parsed.fields.len() < 2 {
            return Ok(None);
        }

        let guid = self.extract_string(&parsed.fields[0]);
        let name = self.extract_string(&parsed.fields[1]);

        Ok(Some(IfcEntity::new(
            guid,
            IfcEntityType::Slab,
            name,
            XYZ::new(0.0, 0.0, 0.0),
            Quat::identity(),
        )))
    }

    fn extract_string(&self, field: &str) -> String {
        field.trim_matches('\'').to_string()
    }
}

impl Default for IfcParser {
    fn default() -> Self {
        Self::new()
    }
}

/// 简化元数据导出器；IFC4 文件头不代表标准 IFC4 实体/几何合规。
pub struct IfcExporter {
    next_id: usize,
}

impl IfcExporter {
    /// 创建新的导出器
    pub fn new() -> Self {
        Self { next_id: 1 }
    }

    /// 写出实体类型、GUID、名称和说明；不输出位姿、几何或完整 IFC 引用结构。
    pub fn export_to_string(&mut self, entities: &[IfcEntity]) -> String {
        let mut output = String::new();

        // STEP 文件头
        output.push_str("ISO-10303-21;\n");
        output.push_str("HEADER;\n");
        output.push_str("FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');\n");
        output.push_str("FILE_NAME('','2024-01-01T00:00:00',(''),(''),'','RCMG','');\n");
        output.push_str("FILE_SCHEMA(('IFC4'));\n");
        output.push_str("ENDSEC;\n");
        output.push_str("DATA;\n");

        // 导出实体
        for entity in entities {
            output.push_str(&self.export_entity(entity));
            output.push('\n');
        }

        output.push_str("ENDSEC;\n");
        output.push_str("END-ISO-10303-21;\n");

        output
    }

    #[cfg(feature = "std")]
    /// 导出到文件
    pub fn export_to_file(&mut self, entities: &[IfcEntity], path: &str) -> io::Result<()> {
        let content = self.export_to_string(entities);
        let mut file = std::fs::File::create(path)?;
        file.write_all(content.as_bytes())?;
        Ok(())
    }

    fn export_entity(&mut self, entity: &IfcEntity) -> String {
        let id = self.next_id;
        self.next_id += 1;

        let type_name = match entity.entity_type {
            IfcEntityType::Wall => "IFCWALL",
            IfcEntityType::Column => "IFCCOLUMN",
            IfcEntityType::Beam => "IFCBEAM",
            IfcEntityType::Slab => "IFCSLAB",
            IfcEntityType::Door => "IFCDOOR",
            IfcEntityType::Window => "IFCWINDOW",
            IfcEntityType::Stair => "IFCSTAIR",
            IfcEntityType::Roof => "IFCROOF",
            IfcEntityType::Space => "IFCSPACE",
        };

        format!(
            "#{}={}('{}','{}','{}');",
            id, type_name, entity.guid, entity.name, entity.description
        )
    }
}

impl Default for IfcExporter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_ifc() {
        let ifc_content = r#"
ISO-10303-21;
HEADER;
ENDSEC;
DATA;
#1=IFCWALL('guid-001','Wall-01','External Wall');
#2=IFCCOLUMN('guid-002','Column-01','Structural Column');
ENDSEC;
END-ISO-10303-21;
"#;

        let mut parser = IfcParser::new();
        let entities = parser.parse_str(ifc_content).unwrap();

        assert_eq!(entities.len(), 2);
        assert_eq!(entities[0].entity_type, IfcEntityType::Wall);
        assert_eq!(entities[0].guid, "guid-001");
        assert_eq!(entities[0].name, "Wall-01");
        assert_eq!(entities[1].entity_type, IfcEntityType::Column);
        assert_eq!(entities[1].guid, "guid-002");
    }

    #[test]
    fn test_export_simple_ifc() {
        let entities = vec![
            IfcEntity::new(
                "guid-001".to_string(),
                IfcEntityType::Wall,
                "Wall-01".to_string(),
                XYZ::new(0.0, 0.0, 0.0),
                Quat::identity(),
            ),
            IfcEntity::new(
                "guid-002".to_string(),
                IfcEntityType::Column,
                "Column-01".to_string(),
                XYZ::new(5.0, 0.0, 0.0),
                Quat::identity(),
            ),
        ];

        let mut exporter = IfcExporter::new();
        let output = exporter.export_to_string(&entities);

        assert!(output.contains("ISO-10303-21"));
        assert!(output.contains("IFCWALL"));
        assert!(output.contains("IFCCOLUMN"));
        assert!(output.contains("guid-001"));
        assert!(output.contains("guid-002"));
    }

    #[test]
    fn test_roundtrip() {
        let original = vec![IfcEntity::new(
            "test-guid-1".to_string(),
            IfcEntityType::Beam,
            "Beam-01".to_string(),
            XYZ::new(0.0, 0.0, 0.0),
            Quat::identity(),
        )];

        let mut exporter = IfcExporter::new();
        let exported = exporter.export_to_string(&original);

        let mut parser = IfcParser::new();
        let parsed = parser.parse_str(&exported).unwrap();

        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].entity_type, IfcEntityType::Beam);
        assert_eq!(parsed[0].guid, "test-guid-1");
        assert_eq!(parsed[0].name, "Beam-01");
    }

    #[test]
    fn test_parse_multiple_entities() {
        let ifc_content = r#"
DATA;
#10=IFCWALL('w1','Wall 1','');
#20=IFCBEAM('b1','Beam 1','');
#30=IFCSLAB('s1','Slab 1','');
#40=IFCCOLUMN('c1','Column 1','');
ENDSEC;
"#;

        let mut parser = IfcParser::new();
        let entities = parser.parse_str(ifc_content).unwrap();

        assert_eq!(entities.len(), 4);
        assert_eq!(entities[0].entity_type, IfcEntityType::Wall);
        assert_eq!(entities[1].entity_type, IfcEntityType::Beam);
        assert_eq!(entities[2].entity_type, IfcEntityType::Slab);
        assert_eq!(entities[3].entity_type, IfcEntityType::Column);
    }
}
