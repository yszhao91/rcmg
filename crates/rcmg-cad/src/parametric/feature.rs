//! 特征（Feature）核心定义
//!
//! 特征是参数化建模的基本单元，代表一个可重计算的建模操作。

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// 特征 ID（唯一标识符）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FeatureId(pub u64);

impl FeatureId {
    /// 创建新的特征 ID
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

/// 特征状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureState {
    /// 有效（已成功计算）
    Valid,
    /// 无效（需要重新计算）
    Invalid,
    /// 抑制（暂时禁用）
    Suppressed,
    /// 错误（计算失败）
    Error,
}

/// 特征错误
#[derive(Debug, Clone)]
pub enum FeatureError {
    /// 参数无效
    InvalidParameter(String),
    /// 依赖缺失
    MissingDependency(FeatureId),
    /// 循环依赖
    CircularDependency,
    /// 计算失败
    ComputationFailed(String),
    /// 几何错误
    GeometryError(String),
}

impl fmt::Display for FeatureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidParameter(msg) => write!(f, "Invalid parameter: {}", msg),
            Self::MissingDependency(id) => write!(f, "Missing dependency: {:?}", id),
            Self::CircularDependency => write!(f, "Circular dependency detected"),
            Self::ComputationFailed(msg) => write!(f, "Computation failed: {}", msg),
            Self::GeometryError(msg) => write!(f, "Geometry error: {}", msg),
        }
    }
}

/// 特征结果（几何数据）
#[derive(Debug, Clone)]
pub struct FeatureResult {
    /// 顶点
    pub vertices: Vec<rcmg_core::XYZ<f32>>,
    /// 三角形索引
    pub indices: Vec<usize>,
}

impl FeatureResult {
    /// 创建空结果
    pub fn empty() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    /// 创建新结果
    pub fn new(vertices: Vec<rcmg_core::XYZ<f32>>, indices: Vec<usize>) -> Self {
        Self { vertices, indices }
    }
}

/// 特征上下文（用于计算时访问依赖）
pub struct FeatureContext<'a> {
    /// 依赖特征的结果
    pub dependencies: &'a [(FeatureId, FeatureResult)],
    /// 参数表（用于参数驱动的特征）
    pub parameters: &'a super::parameter::ParameterTable,
}

impl<'a> FeatureContext<'a> {
    /// 获取依赖特征的结果
    pub fn get_dependency(&self, id: FeatureId) -> Option<&FeatureResult> {
        self.dependencies
            .iter()
            .find(|(dep_id, _)| *dep_id == id)
            .map(|(_, result)| result)
    }
}

/// 特征 trait（所有特征必须实现）
pub trait Feature: Send + Sync {
    /// 获取特征名称
    fn name(&self) -> &str;

    /// 获取特征类型
    fn feature_type(&self) -> &str;

    /// 获取依赖的特征 ID 列表
    fn dependencies(&self) -> Vec<FeatureId>;

    /// 计算特征（生成几何）
    fn compute(&self, context: &FeatureContext) -> Result<FeatureResult, FeatureError>;

    /// 验证参数有效性
    fn validate(&self) -> Result<(), FeatureError> {
        Ok(())
    }

    /// 克隆特征（用于序列化）
    fn clone_feature(&self) -> Box<dyn Feature>;

    /// 序列化特征参数（用于保存）
    fn serialize_parameters(&self) -> alloc::collections::BTreeMap<String, String> {
        alloc::collections::BTreeMap::new()
    }
}

/// 特征节点（包含特征和状态）
pub struct FeatureNode {
    /// 特征 ID
    pub id: FeatureId,
    /// 特征实现
    pub feature: Box<dyn Feature>,
    /// 特征状态
    pub state: FeatureState,
    /// 缓存的计算结果
    pub result: Option<FeatureResult>,
    /// 错误信息
    pub error: Option<FeatureError>,
}

impl FeatureNode {
    /// 创建新的特征节点
    pub fn new(id: FeatureId, feature: Box<dyn Feature>) -> Self {
        Self {
            id,
            feature,
            state: FeatureState::Invalid,
            result: None,
            error: None,
        }
    }

    /// 标记为无效（需要重新计算）
    pub fn invalidate(&mut self) {
        self.state = FeatureState::Invalid;
        self.result = None;
        self.error = None;
    }

    /// 抑制特征
    pub fn suppress(&mut self) {
        self.state = FeatureState::Suppressed;
    }

    /// 取消抑制
    pub fn unsuppress(&mut self) {
        self.state = FeatureState::Invalid;
    }

    /// 是否需要重新计算
    pub fn needs_recompute(&self) -> bool {
        matches!(self.state, FeatureState::Invalid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn test_feature_node_creation() {
        let feature = Box::new(DummyFeature {
            name: "Test".into(),
        });
        let node = FeatureNode::new(FeatureId(1), feature);

        assert_eq!(node.id, FeatureId(1));
        assert_eq!(node.state, FeatureState::Invalid);
        assert!(node.result.is_none());
    }

    #[test]
    fn test_feature_node_invalidate() {
        let feature = Box::new(DummyFeature {
            name: "Test".into(),
        });
        let mut node = FeatureNode::new(FeatureId(1), feature);

        node.state = FeatureState::Valid;
        node.result = Some(FeatureResult::empty());

        node.invalidate();

        assert_eq!(node.state, FeatureState::Invalid);
        assert!(node.result.is_none());
    }

    #[test]
    fn test_feature_node_suppress() {
        let feature = Box::new(DummyFeature {
            name: "Test".into(),
        });
        let mut node = FeatureNode::new(FeatureId(1), feature);

        node.suppress();
        assert_eq!(node.state, FeatureState::Suppressed);

        node.unsuppress();
        assert_eq!(node.state, FeatureState::Invalid);
    }
}
