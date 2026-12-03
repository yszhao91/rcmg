//! 装配文档元数据与统计快照。

use alloc::{collections::BTreeMap, string::String};

/// 装配文档元数据。
#[derive(Debug, Clone)]
pub struct AssemblyMetadata {
    /// 创建时间。
    pub created_at: Option<String>,
    /// 最近修改时间。
    pub modified_at: Option<String>,
    /// 作者。
    pub author: Option<String>,
    /// 文档描述。
    pub description: Option<String>,
    /// 文档版本。
    pub version: Option<String>,
    /// 用户自定义属性。
    pub custom_properties: BTreeMap<String, String>,
}

impl Default for AssemblyMetadata {
    fn default() -> Self {
        Self { created_at: None, modified_at: None, author: None, description: None,
            version: Some("1.0".into()), custom_properties: BTreeMap::new() }
    }
}

/// 装配文档统计快照。
#[derive(Debug, Clone)]
pub struct AssemblyStatistics {
    /// 组件总数。
    pub total_components: usize,
    /// 配合总数。
    pub total_mates: usize,
    /// 装配特征总数。
    pub total_features: usize,
    /// 配置总数。
    pub total_configurations: usize,
    /// 固定组件数。
    pub fixed_components: usize,
    /// 压缩组件数。
    pub suppressed_components: usize,
}
