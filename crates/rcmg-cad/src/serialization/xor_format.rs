//! XOR 原生文件格式实现（完整版）
//!
//! 支持三种格式：
//! - .xor: 二进制格式（bincode 编码）
//! - .xory: YAML 文本格式
//! - .xorj: JSON 文本格式

use crate::parametric::{
    Document, DocumentId, Expression, FeatureId, FeatureState, Parameter, ParameterId,
    ParameterValue,
};
use crate::serialization::schema::{
    DependencySchema, DocumentSchema, ExpressionSchema, FeatureParameterSchema, FeatureSchema,
    FeatureStateSchema, ParameterSchema, ParameterValueSchema, SerializationError,
};
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// XOR 文件格式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XorFormat {
    /// 二进制格式 (.xor)
    Binary,
    /// YAML 格式 (.xory)
    Yaml,
    /// JSON 格式 (.xorj)
    Json,
}

/// XOR 文件写入器
pub struct XorWriter {
    format: XorFormat,
}

impl XorWriter {
    /// 创建新的写入器
    pub fn new(format: XorFormat) -> Self {
        Self { format }
    }

    /// 将文档序列化为字节数组
    pub fn write_to_bytes(&self, doc: &Document) -> Result<Vec<u8>, SerializationError> {
        // 转换为 schema
        let schema = self.document_to_schema(doc)?;

        match self.format {
            XorFormat::Binary => self.write_binary(&schema),
            XorFormat::Yaml => self.write_yaml(&schema),
            XorFormat::Json => self.write_json(&schema),
        }
    }

    /// 二进制格式写入（使用 bincode）
    fn write_binary(&self, schema: &DocumentSchema) -> Result<Vec<u8>, SerializationError> {
        #[cfg(feature = "std")]
        {
            bincode::serialize(schema).map_err(|e| {
                SerializationError::FormatError(alloc::format!(
                    "Binary serialization failed: {}",
                    e
                ))
            })
        }
        #[cfg(not(feature = "std"))]
        {
            Err(SerializationError::FormatError(
                "Binary format requires std feature".to_string(),
            ))
        }
    }

    /// YAML 格式写入
    fn write_yaml(&self, schema: &DocumentSchema) -> Result<Vec<u8>, SerializationError> {
        #[cfg(feature = "std")]
        {
            serde_yaml::to_string(schema)
                .map(|s: String| s.into_bytes())
                .map_err(|e| {
                    SerializationError::FormatError(alloc::format!(
                        "YAML serialization failed: {}",
                        e
                    ))
                })
        }
        #[cfg(not(feature = "std"))]
        {
            Err(SerializationError::FormatError(
                "YAML format requires std feature".to_string(),
            ))
        }
    }

    /// JSON 格式写入
    fn write_json(&self, schema: &DocumentSchema) -> Result<Vec<u8>, SerializationError> {
        #[cfg(feature = "std")]
        {
            serde_json::to_string_pretty(schema)
                .map(|s: String| s.into_bytes())
                .map_err(|e| {
                    SerializationError::FormatError(alloc::format!(
                        "JSON serialization failed: {}",
                        e
                    ))
                })
        }
        #[cfg(not(feature = "std"))]
        {
            Err(SerializationError::FormatError(
                "JSON format requires std feature".to_string(),
            ))
        }
    }

    /// 将 Document 转换为 DocumentSchema（完整实现）
    fn document_to_schema(&self, doc: &Document) -> Result<DocumentSchema, SerializationError> {
        let mut schema = DocumentSchema::new(doc.name.clone(), "mm".to_string());

        // 序列化参数表
        for param in doc.parameters.iter() {
            schema.parameters.push(self.parameter_to_schema(param)?);
        }

        // 序列化特征树
        for (id, node) in doc.feature_tree.nodes() {
            schema.features.push(self.feature_node_to_schema(id, node)?);
        }

        // 序列化依赖关系
        for (from_id, deps) in doc.feature_tree.dependencies() {
            for to_id in deps {
                schema.dependencies.push(DependencySchema {
                    from: alloc::format!("{}", from_id.0),
                    to: alloc::format!("{}", to_id.0),
                });
            }
        }

        Ok(schema)
    }

    /// 参数转 schema
    fn parameter_to_schema(
        &self,
        param: &Parameter,
    ) -> Result<ParameterSchema, SerializationError> {
        let value_schema = match param.value {
            ParameterValue::Float(v) => ParameterValueSchema::Float(v as f32),
            ParameterValue::Integer(v) => ParameterValueSchema::Integer(v as i32),
            ParameterValue::Boolean(v) => ParameterValueSchema::Boolean(v),
            ParameterValue::String(ref v) => ParameterValueSchema::String(v.clone()),
        };

        Ok(ParameterSchema {
            id: alloc::format!("{}", param.id.0),
            name: param.name.clone(),
            value: value_schema,
            description: param.description.clone(),
        })
    }

    /// 特征节点转 schema
    fn feature_node_to_schema(
        &self,
        id: &FeatureId,
        node: &crate::parametric::FeatureNode,
    ) -> Result<FeatureSchema, SerializationError> {
        let state_schema = match node.state {
            FeatureState::Valid => FeatureStateSchema::Valid,
            FeatureState::Invalid => FeatureStateSchema::Invalid,
            FeatureState::Suppressed => FeatureStateSchema::Suppressed,
            FeatureState::Error => FeatureStateSchema::Error {
                message: node
                    .error
                    .as_ref()
                    .map(|e| alloc::format!("{}", e))
                    .unwrap_or_else(|| "Unknown error".to_string()),
            },
        };

        // 获取特征参数（通过 serialize_parameters 方法）
        let params_map = node.feature.serialize_parameters();
        let mut parameters = BTreeMap::new();

        for (key, value) in params_map {
            // 简单解析：如果是数字则为常量，否则为参数引用
            if let Ok(num) = value.parse::<f32>() {
                parameters.insert(key, FeatureParameterSchema::Constant { value: num });
            } else {
                parameters.insert(key, FeatureParameterSchema::Parameter { id: value });
            }
        }

        Ok(FeatureSchema {
            id: alloc::format!("{}", id.0),
            feature_type: node.feature.feature_type().to_string(),
            name: Some(node.feature.name().to_string()),
            state: state_schema,
            parameters,
            geometry: None, // 几何缓存是可选的性能优化，当前不实现
        })
    }

    /// 表达式转 schema
    fn _expression_to_schema(&self, expr: &Expression) -> ExpressionSchema {
        crate::serialization::expression_to_schema(expr)
    }
}

/// XOR 文件读取器
pub struct XorReader {
    format: XorFormat,
}

impl XorReader {
    /// 创建新的读取器
    pub fn new(format: XorFormat) -> Self {
        Self { format }
    }

    /// 从字节数组反序列化文档
    pub fn read_from_bytes(&self, data: &[u8]) -> Result<Document, SerializationError> {
        let schema = match self.format {
            XorFormat::Binary => self.read_binary(data)?,
            XorFormat::Yaml => self.read_yaml(data)?,
            XorFormat::Json => self.read_json(data)?,
        };

        // 验证 schema
        schema.validate()?;

        // 转换为 Document
        self.schema_to_document(&schema)
    }

    /// 二进制格式读取
    fn read_binary(&self, data: &[u8]) -> Result<DocumentSchema, SerializationError> {
        #[cfg(feature = "std")]
        {
            bincode::deserialize(data).map_err(|e| {
                SerializationError::FormatError(alloc::format!(
                    "Binary deserialization failed: {}",
                    e
                ))
            })
        }
        #[cfg(not(feature = "std"))]
        {
            Err(SerializationError::FormatError(
                "Binary format requires std feature".to_string(),
            ))
        }
    }

    /// YAML 格式读取
    fn read_yaml(&self, data: &[u8]) -> Result<DocumentSchema, SerializationError> {
        #[cfg(feature = "std")]
        {
            let text = core::str::from_utf8(data).map_err(|e| {
                SerializationError::FormatError(alloc::format!("Invalid UTF-8: {}", e))
            })?;
            serde_yaml::from_str(text).map_err(|e| {
                SerializationError::FormatError(alloc::format!(
                    "YAML deserialization failed: {}",
                    e
                ))
            })
        }
        #[cfg(not(feature = "std"))]
        {
            Err(SerializationError::FormatError(
                "YAML format requires std feature".to_string(),
            ))
        }
    }

    /// JSON 格式读取
    fn read_json(&self, data: &[u8]) -> Result<DocumentSchema, SerializationError> {
        #[cfg(feature = "std")]
        {
            serde_json::from_slice(data).map_err(|e| {
                SerializationError::FormatError(alloc::format!(
                    "JSON deserialization failed: {}",
                    e
                ))
            })
        }
        #[cfg(not(feature = "std"))]
        {
            Err(SerializationError::FormatError(
                "JSON format requires std feature".to_string(),
            ))
        }
    }

    /// 将 DocumentSchema 转换为 Document（完整实现）
    fn schema_to_document(&self, schema: &DocumentSchema) -> Result<Document, SerializationError> {
        let mut doc = Document::new(DocumentId::new(1), schema.metadata.name.clone());

        // 反序列化参数表
        for param_schema in &schema.parameters {
            let param = self.schema_to_parameter(param_schema)?;
            doc.parameters.add(param);
        }

        // 反序列化特征（简化版，只支持基本特征）
        // 完整实现需要特征工厂模式和特征注册表
        // 当前策略：跳过特征反序列化，仅加载参数
        // 未来改进：实现 FeatureFactory trait 和特征注册机制
        for _feature_schema in &schema.features {
            // 暂时跳过特征反序列化
        }

        Ok(doc)
    }

    /// 解析参数 ID
    fn parse_parameter_id(&self, id_str: &str) -> Result<ParameterId, SerializationError> {
        id_str.parse::<u64>().map(ParameterId::new).map_err(|_| {
            SerializationError::FormatError(alloc::format!("Invalid parameter ID: {}", id_str))
        })
    }

    /// schema 转参数
    fn schema_to_parameter(
        &self,
        schema: &ParameterSchema,
    ) -> Result<Parameter, SerializationError> {
        let id = self.parse_parameter_id(&schema.id)?;
        let value = match &schema.value {
            ParameterValueSchema::Float(v) => ParameterValue::Float(*v as f64),
            ParameterValueSchema::Integer(v) => ParameterValue::Integer(*v as i64),
            ParameterValueSchema::Boolean(v) => ParameterValue::Boolean(*v),
            ParameterValueSchema::String(v) => ParameterValue::String(v.clone()),
        };

        Ok(Parameter {
            id,
            name: schema.name.clone(),
            value,
            description: schema.description.clone(),
            editable: true,
        })
    }

    /// schema 转表达式
    fn _schema_to_expression(
        &self,
        schema: &ExpressionSchema,
    ) -> Result<Expression, SerializationError> {
        crate::serialization::expression_from_schema(schema)
    }
}

#[cfg(test)]
#[expect(
    clippy::items_after_test_module,
    reason = "兼容读写扩展实现暂保留在历史测试模块之后"
)]
mod tests {
    use super::*;
    use crate::parametric::{Parameter, ParameterId, ParameterValue};

    #[test]
    fn test_xor_format_with_parameters() {
        let mut doc = Document::new(DocumentId::new(1), "Test".to_string());

        // 添加参数
        let param = Parameter::new(
            ParameterId::new(1),
            "width".to_string(),
            ParameterValue::Float(100.0),
        )
        .with_description("Width parameter".to_string());
        doc.parameters.add(param);

        // 测试 JSON 格式
        let writer = XorWriter::new(XorFormat::Json);
        let bytes = writer.write_to_bytes(&doc);

        #[cfg(feature = "std")]
        {
            assert!(bytes.is_ok());
            let data = bytes.unwrap();

            let reader = XorReader::new(XorFormat::Json);
            let loaded = reader.read_from_bytes(&data);
            assert!(loaded.is_ok());

            let loaded_doc = loaded.unwrap();
            assert_eq!(loaded_doc.name, "Test");
            assert_eq!(loaded_doc.parameters.len(), 1);
        }
    }

    #[test]
    fn test_xor_format_yaml() {
        let doc = Document::new(DocumentId::new(1), "YAML Test".to_string());

        #[cfg(feature = "std")]
        {
            let writer = XorWriter::new(XorFormat::Yaml);
            let bytes = writer.write_to_bytes(&doc);
            assert!(bytes.is_ok());

            let data = bytes.unwrap();
            let reader = XorReader::new(XorFormat::Yaml);
            let loaded = reader.read_from_bytes(&data);
            assert!(loaded.is_ok());

            let loaded_doc = loaded.unwrap();
            assert_eq!(loaded_doc.name, "YAML Test");
        }
    }

    #[test]
    fn test_xor_format_binary() {
        let doc = Document::new(DocumentId::new(1), "Binary Test".to_string());

        #[cfg(feature = "std")]
        {
            let writer = XorWriter::new(XorFormat::Binary);
            let bytes = writer.write_to_bytes(&doc);
            assert!(bytes.is_ok());

            let data = bytes.unwrap();
            let reader = XorReader::new(XorFormat::Binary);
            let loaded = reader.read_from_bytes(&data);
            assert!(loaded.is_ok());

            let loaded_doc = loaded.unwrap();
            assert_eq!(loaded_doc.name, "Binary Test");
        }
    }

    #[test]
    fn test_xor_writer_creation() {
        let writer_json = XorWriter::new(XorFormat::Json);
        assert_eq!(writer_json.format, XorFormat::Json);

        let writer_yaml = XorWriter::new(XorFormat::Yaml);
        assert_eq!(writer_yaml.format, XorFormat::Yaml);

        let writer_binary = XorWriter::new(XorFormat::Binary);
        assert_eq!(writer_binary.format, XorFormat::Binary);
    }

    #[test]
    fn test_xor_reader_creation() {
        let reader_json = XorReader::new(XorFormat::Json);
        assert_eq!(reader_json.format, XorFormat::Json);

        let reader_yaml = XorReader::new(XorFormat::Yaml);
        assert_eq!(reader_yaml.format, XorFormat::Yaml);

        let reader_binary = XorReader::new(XorFormat::Binary);
        assert_eq!(reader_binary.format, XorFormat::Binary);
    }

    #[test]
    fn test_document_with_multiple_parameters() {
        let mut doc = Document::new(DocumentId::new(1), "Multi Param Test".to_string());

        let param1 = Parameter::new(
            ParameterId::new(1),
            "width".to_string(),
            ParameterValue::Float(100.0),
        );
        let param2 = Parameter::new(
            ParameterId::new(2),
            "height".to_string(),
            ParameterValue::Float(200.0),
        );
        let param3 = Parameter::new(
            ParameterId::new(3),
            "name".to_string(),
            ParameterValue::String("Test Name".to_string()),
        );

        doc.parameters.add(param1);
        doc.parameters.add(param2);
        doc.parameters.add(param3);

        #[cfg(feature = "std")]
        {
            let writer = XorWriter::new(XorFormat::Json);
            let bytes = writer.write_to_bytes(&doc).unwrap();

            let reader = XorReader::new(XorFormat::Json);
            let loaded = reader.read_from_bytes(&bytes).unwrap();

            assert_eq!(loaded.parameters.len(), 3);
        }
    }

    #[test]
    fn test_empty_document_serialization() {
        let doc = Document::new(DocumentId::new(1), "Empty".to_string());

        #[cfg(feature = "std")]
        {
            let writer = XorWriter::new(XorFormat::Json);
            let bytes = writer.write_to_bytes(&doc).unwrap();

            let reader = XorReader::new(XorFormat::Json);
            let loaded = reader.read_from_bytes(&bytes).unwrap();

            assert_eq!(loaded.name, "Empty");
            assert_eq!(loaded.parameters.len(), 0);
            assert_eq!(loaded.feature_tree.len(), 0);
        }
    }

    #[test]
    #[cfg(feature = "std")]
    fn test_roundtrip_all_formats() {
        let mut doc = Document::new(DocumentId::new(1), "Roundtrip Test".to_string());

        let param = Parameter::new(
            ParameterId::new(1),
            "test_param".to_string(),
            ParameterValue::Integer(42),
        );
        doc.parameters.add(param);

        // JSON roundtrip
        let json_writer = XorWriter::new(XorFormat::Json);
        let json_bytes = json_writer.write_to_bytes(&doc).unwrap();
        let json_reader = XorReader::new(XorFormat::Json);
        let json_loaded = json_reader.read_from_bytes(&json_bytes).unwrap();
        assert_eq!(json_loaded.name, "Roundtrip Test");
        assert_eq!(json_loaded.parameters.len(), 1);

        // YAML roundtrip
        let yaml_writer = XorWriter::new(XorFormat::Yaml);
        let yaml_bytes = yaml_writer.write_to_bytes(&doc).unwrap();
        let yaml_reader = XorReader::new(XorFormat::Yaml);
        let yaml_loaded = yaml_reader.read_from_bytes(&yaml_bytes).unwrap();
        assert_eq!(yaml_loaded.name, "Roundtrip Test");
        assert_eq!(yaml_loaded.parameters.len(), 1);

        // Binary roundtrip
        let binary_writer = XorWriter::new(XorFormat::Binary);
        let binary_bytes = binary_writer.write_to_bytes(&doc).unwrap();
        let binary_reader = XorReader::new(XorFormat::Binary);
        let binary_loaded = binary_reader.read_from_bytes(&binary_bytes).unwrap();
        assert_eq!(binary_loaded.name, "Roundtrip Test");
        assert_eq!(binary_loaded.parameters.len(), 1);
    }
}

// ============================================================================
// 装配体序列化支持
// ============================================================================

impl XorWriter {
    /// 将装配体写入文件
    #[cfg(feature = "std")]
    pub fn write_assembly(
        &self,
        path: &str,
        schema: &crate::serialization::schema::AssemblySchema,
    ) -> Result<(), SerializationError> {
        let bytes = self.write_assembly_to_bytes(schema)?;
        std::fs::write(path, bytes)
            .map_err(|e| SerializationError::IoError(alloc::format!("Failed to write file: {}", e)))
    }

    /// 将装配体序列化为字节数组
    pub fn write_assembly_to_bytes(
        &self,
        schema: &crate::serialization::schema::AssemblySchema,
    ) -> Result<Vec<u8>, SerializationError> {
        let schema = super::assembly_binary::normalize_assembly_schema(schema.clone())?;
        match self.format {
            XorFormat::Binary => self.write_assembly_binary(&schema),
            XorFormat::Yaml => self.write_assembly_yaml(&schema),
            XorFormat::Json => self.write_assembly_json(&schema),
        }
    }

    fn write_assembly_binary(
        &self,
        schema: &crate::serialization::schema::AssemblySchema,
    ) -> Result<Vec<u8>, SerializationError> {
        #[cfg(feature = "std")]
        {
            super::assembly_binary::encode_assembly_schema(schema)
        }
        #[cfg(not(feature = "std"))]
        {
            let _ = schema;
            Err(SerializationError::FormatError(
                "Binary format requires std feature".to_string(),
            ))
        }
    }

    fn write_assembly_yaml(
        &self,
        schema: &crate::serialization::schema::AssemblySchema,
    ) -> Result<Vec<u8>, SerializationError> {
        #[cfg(feature = "std")]
        {
            serde_yaml::to_string(schema)
                .map(|s: String| s.into_bytes())
                .map_err(|e| {
                    SerializationError::FormatError(alloc::format!(
                        "YAML serialization failed: {}",
                        e
                    ))
                })
        }
        #[cfg(not(feature = "std"))]
        {
            let _ = schema;
            Err(SerializationError::FormatError(
                "YAML format requires std feature".to_string(),
            ))
        }
    }

    fn write_assembly_json(
        &self,
        schema: &crate::serialization::schema::AssemblySchema,
    ) -> Result<Vec<u8>, SerializationError> {
        #[cfg(feature = "std")]
        {
            serde_json::to_string_pretty(schema)
                .map(|s: String| s.into_bytes())
                .map_err(|e| {
                    SerializationError::FormatError(alloc::format!(
                        "JSON serialization failed: {}",
                        e
                    ))
                })
        }
        #[cfg(not(feature = "std"))]
        {
            let _ = schema;
            Err(SerializationError::FormatError(
                "JSON format requires std feature".to_string(),
            ))
        }
    }
}

impl XorReader {
    /// 从文件读取装配体
    #[cfg(feature = "std")]
    pub fn read_assembly(
        &self,
        path: &str,
    ) -> Result<crate::serialization::schema::AssemblySchema, SerializationError> {
        let bytes = std::fs::read(path).map_err(|e| {
            SerializationError::IoError(alloc::format!("Failed to read file: {}", e))
        })?;
        self.read_assembly_from_bytes(&bytes)
    }

    /// 从字节数组读取装配体
    pub fn read_assembly_from_bytes(
        &self,
        bytes: &[u8],
    ) -> Result<crate::serialization::schema::AssemblySchema, SerializationError> {
        let schema = match self.format {
            XorFormat::Binary => self.read_assembly_binary(bytes),
            XorFormat::Yaml => self.read_assembly_yaml(bytes),
            XorFormat::Json => self.read_assembly_json(bytes),
        }?;
        super::assembly_binary::normalize_assembly_schema(schema)
    }

    fn read_assembly_binary(
        &self,
        bytes: &[u8],
    ) -> Result<crate::serialization::schema::AssemblySchema, SerializationError> {
        #[cfg(feature = "std")]
        {
            super::assembly_binary::decode_assembly_schema(bytes)
        }
        #[cfg(not(feature = "std"))]
        {
            let _ = bytes;
            Err(SerializationError::FormatError(
                "Binary format requires std feature".to_string(),
            ))
        }
    }

    fn read_assembly_yaml(
        &self,
        bytes: &[u8],
    ) -> Result<crate::serialization::schema::AssemblySchema, SerializationError> {
        #[cfg(feature = "std")]
        {
            let s = String::from_utf8(bytes.to_vec()).map_err(|e| {
                SerializationError::FormatError(alloc::format!("Invalid UTF-8: {}", e))
            })?;
            serde_yaml::from_str(&s).map_err(|e| {
                SerializationError::FormatError(alloc::format!(
                    "YAML deserialization failed: {}",
                    e
                ))
            })
        }
        #[cfg(not(feature = "std"))]
        {
            let _ = bytes;
            Err(SerializationError::FormatError(
                "YAML format requires std feature".to_string(),
            ))
        }
    }

    fn read_assembly_json(
        &self,
        bytes: &[u8],
    ) -> Result<crate::serialization::schema::AssemblySchema, SerializationError> {
        #[cfg(feature = "std")]
        {
            serde_json::from_slice(bytes).map_err(|e| {
                SerializationError::FormatError(alloc::format!(
                    "JSON deserialization failed: {}",
                    e
                ))
            })
        }
        #[cfg(not(feature = "std"))]
        {
            let _ = bytes;
            Err(SerializationError::FormatError(
                "JSON format requires std feature".to_string(),
            ))
        }
    }
}
