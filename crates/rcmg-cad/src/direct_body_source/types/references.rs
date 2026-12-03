//! 原稳定身份及单次解码位置，不把解析支撑表当可选拓扑。
use super::*;
use alloc::collections::BTreeMap;
use rcmg_topo::BRepTopology;
use serde::{Deserialize, Serialize};

/// 持久来源中的子形种类，不能与某次 BRep 的稠密索引混用。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DirectBodyElementKind {
    /// 顶点。
    Vertex,
    /// 边。
    Edge,
    /// 环。
    Loop,
    /// 面。
    Face,
    /// 壳。
    Shell,
    /// 实体。
    Solid,
}

/// 一条持久子形引用。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectBodyElementRef {
    /// 子形种类。
    pub kind: DirectBodyElementKind,
    /// 不随稠密表重排变化的 ID。
    pub id: String,
}

/// 仅当前解码结果有效的稠密位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectBodyLocation {
    /// 子形种类。
    pub kind: DirectBodyElementKind,
    /// 当前 BRep 数组索引。
    pub index: usize,
}

/// 一次解码的稳定 ID 到稠密位置映射。
pub type DirectBodyIndex = BTreeMap<String, DirectBodyLocation>;

/// 来源解码后的原公共 BRep 与本次位置映射。
#[derive(Debug, Clone)]
pub struct DecodedDirectBody {
    /// 公共几何算法消费的原 BRep。
    pub topology: BRepTopology,
    /// 外部稳定 ID 到当前稠密位置。
    pub index: DirectBodyIndex,
    /// 本次验证的稠密顶层根，仅派生缓存，不能使v1持久表示改变。
    pub roots: Vec<rcmg_topo::ExactTopologyEntity>,
    /// 此次Codec已认证的原生关联；旧版本为空，不借另一Source重新猜参数。
    pub native_parameters: DecodedNativeParameters,
}
