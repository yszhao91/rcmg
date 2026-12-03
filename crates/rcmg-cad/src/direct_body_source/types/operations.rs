//! 同一直接作者的请求/演化结果，不携带第二历史。
use super::*;
use serde::{Deserialize, Serialize};

/// 独立闭合轮廓成面请求；不含参数特征依赖。
pub struct PlanarFaceRequest<'a> {
    /// 正交单位坐标架。
    pub plane: DirectBodyPlane,
    /// 不重复首点的外环 UV。
    pub outer: &'a [[f32; 2]],
    /// 不重复首点的孔环 UV。
    pub holes: &'a [Vec<[f32; 2]>],
    /// 来源局部长度容差。
    pub tolerance: f32,
}

/// 一个原子操作产生的确证来源演化。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectBodyElementEvolution {
    /// 变化前稳定引用。
    pub source: DirectBodyElementRef,
    /// 确证结果；多个结果必须由调用方明确选择。
    pub results: Vec<DirectBodyElementRef>,
}

/// 仅包含内核来源可以证明的演化，不执行几何相似性猜测。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectBodyEvolution {
    /// 已证明的子形演化。
    pub modified: Vec<DirectBodyElementEvolution>,
    /// 不能证明保留且已从新源移除的引用。
    pub deleted: Vec<DirectBodyElementRef>,
    /// 非任何已证明后继的新元素。
    pub generated: Vec<DirectBodyElementRef>,
}

/// 一次直接作者修改结果；源和演化必须一起提交。
#[derive(Debug, Clone)]
pub struct DirectBodyEditResult {
    /// 原子候选来源。
    pub source: DirectBodySource,
    /// 内核确证的来源关系。
    pub evolution: DirectBodyEvolution,
    /// 交互可明确重新选择的顶盖稳定 ID。
    pub primary_face: String,
}

/// 闭体修改的完整结果；多个/零个可选顶盖明确交给调用者，不自动猜选。
#[derive(Debug, Clone)]
pub struct DirectBodySolidEditResult {
    /// 替换同一几何定义的唯一新来源，不是悬浮附加实体。
    pub source: DirectBodySource,
    /// 由原内核确证的稳定引用演化。
    pub evolution: DirectBodyEvolution,
    /// 来自拉伸顶盖的现存面；空集可表示穿透切除后没有顶盖。
    pub primary_faces: Vec<String>,
}

/// 原引用在一次操作后的严格解析结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DirectBodyReferenceResolution {
    /// 该操作没有改变引用。
    Unchanged,
    /// 有且仅有一个确证后继。
    Replaced(DirectBodyElementRef),
    /// 多个确证后继，禁止自动挑选。
    Ambiguous(Vec<DirectBodyElementRef>),
    /// 没有可证明的现存后继。
    Deleted,
}
