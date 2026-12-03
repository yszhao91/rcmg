//! 文档模型
//!
//! 顶层文档，包含特征树和参数表。

use super::feature::{Feature, FeatureError, FeatureId};
use super::parameter::ParameterTable;
use super::tree::FeatureTree;
use alloc::string::String;

/// 文档 ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DocumentId(pub u64);

impl DocumentId {
    /// 创建新的文档 ID
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

/// CAD 文档
///
/// 包含特征树、参数表和元数据。
pub struct Document {
    /// 文档 ID
    pub id: DocumentId,
    /// 文档名称
    pub name: String,
    /// 特征树
    pub feature_tree: FeatureTree,
    /// 参数表
    pub parameters: ParameterTable,
    /// 文档版本
    pub version: u32,
}

impl Document {
    /// 创建新文档
    pub fn new(id: DocumentId, name: String) -> Self {
        Self {
            id,
            name,
            feature_tree: FeatureTree::new(),
            parameters: ParameterTable::new(),
            version: 1,
        }
    }

    /// 添加特征
    pub fn add_feature(&mut self, feature: alloc::boxed::Box<dyn Feature>) -> FeatureId {
        let id = self.feature_tree.add_feature(feature);
        self.version += 1;
        id
    }

    /// 删除特征
    pub fn remove_feature(&mut self, id: FeatureId) -> bool {
        if self.feature_tree.remove_feature(id) {
            self.version += 1;
            true
        } else {
            false
        }
    }

    /// 重新计算所有特征
    pub fn recompute(&mut self) -> Result<(), FeatureError> {
        self.feature_tree.recompute_all(&self.parameters)
    }

    /// 重新计算指定特征及其依赖
    pub fn recompute_feature(&mut self, id: FeatureId) -> Result<(), FeatureError> {
        self.feature_tree.recompute_feature(id, &self.parameters)
    }

    /// 抑制特征
    pub fn suppress_feature(&mut self, id: FeatureId) {
        self.feature_tree.suppress_feature(id);
        self.version += 1;
    }

    /// 取消抑制特征
    pub fn unsuppress_feature(&mut self, id: FeatureId) {
        self.feature_tree.unsuppress_feature(id);
        self.version += 1;
    }

    /// 获取特征数量
    pub fn feature_count(&self) -> usize {
        self.feature_tree.len()
    }

    /// 获取参数数量
    pub fn parameter_count(&self) -> usize {
        self.parameters.all().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parametric::feature::{Feature, FeatureContext, FeatureResult};
    use alloc::boxed::Box;
    use alloc::vec::Vec;

    struct DummyFeature {
        name: String,
    }

    impl Feature for DummyFeature {
        fn name(&self) -> &str {
            &self.name
        }

        fn feature_type(&self) -> &str {
            "Dummy"
        }

        fn dependencies(&self) -> Vec<FeatureId> {
            Vec::new()
        }

        fn compute(&self, _context: &FeatureContext) -> Result<FeatureResult, FeatureError> {
            Ok(FeatureResult::empty())
        }

        fn clone_feature(&self) -> Box<dyn Feature> {
            Box::new(DummyFeature {
                name: self.name.clone(),
            })
        }
    }

    #[test]
    fn test_document_creation() {
        let doc = Document::new(DocumentId(1), "Test Document".into());
        assert_eq!(doc.name, "Test Document");
        assert_eq!(doc.version, 1);
        assert_eq!(doc.feature_count(), 0);
    }

    #[test]
    fn test_document_add_feature() {
        let mut doc = Document::new(DocumentId(1), "Test".into());
        let id = doc.add_feature(Box::new(DummyFeature {
            name: "Feature1".into(),
        }));

        assert_eq!(doc.feature_count(), 1);
        assert_eq!(doc.version, 2);
        assert!(doc.feature_tree.get_node(id).is_some());
    }

    #[test]
    fn test_document_remove_feature() {
        let mut doc = Document::new(DocumentId(1), "Test".into());
        let id = doc.add_feature(Box::new(DummyFeature {
            name: "Feature1".into(),
        }));

        assert!(doc.remove_feature(id));
        assert_eq!(doc.feature_count(), 0);
        assert_eq!(doc.version, 3);
    }

    #[test]
    fn test_document_parameters() {
        let mut doc = Document::new(DocumentId(1), "Test".into());
        doc.parameters.add_float("width".into(), 10.0);
        doc.parameters.add_float("height".into(), 20.0);

        assert_eq!(doc.parameter_count(), 2);
    }

    #[test]
    fn test_document_recompute() {
        let mut doc = Document::new(DocumentId(1), "Test".into());
        doc.add_feature(Box::new(DummyFeature {
            name: "Feature1".into(),
        }));

        assert!(doc.recompute().is_ok());
    }
}
