//! 普通点集DT的公开合同；坐标复用Core，数据不包含Spade句柄或领域作者。
use alloc::vec::Vec;
use rcmg_core::{XY, revision::RevisionId};

/// 去重后的真实几何维数；共线集合不是失败或空图。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DelaunayDimension {
    /// 无输入。
    Empty,
    /// 一个几何位置，可以有多个作者来源。
    Point,
    /// 至少两位置、全共线，edges表达真实线链。
    Line,
    /// 二维平面三角网。
    Plane,
}
/// 构建策略明确可选；不把单一语料最快模式伪装成自动最优策略。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DelaunayBuildStrategy {
    /// 按输入顺序逐点插入，至少 128 个站点时预计算空间邻点提示。插入之间可取消。
    Incremental,
    /// 沿较大轴排序后插入；排序计入成本，旋转细长集不由AABB比值猜分类。
    AxisSorted,
    /// 同一Hierarchy后端批构建；后端内部不可抢占。
    Bulk,
}
/// 输入与操作预算；不是谓词计数、字节上界或硬实时保证。
#[derive(Clone, Copy, Debug)]
pub struct DelaunayOptions {
    /// 全部原身份数量上限，重复位置仍分别计数。
    pub max_sources: usize,
    /// 不同几何位置数量上限。
    pub max_sites: usize,
    /// 本次构建/编辑公开工作项上限，验证/插入与导出分别说明。
    pub max_work: usize,
    /// 删除的星形度超过此值时明确改走完整重建，不冒充局部更新。
    pub max_local_star_degree: usize,
    /// 明确构建策略。
    pub strategy: DelaunayBuildStrategy,
}
impl Default for DelaunayOptions {
    fn default() -> Self {
        Self {
            max_sources: 1_000_000,
            max_sites: 1_000_000,
            max_work: 20_000_000,
            max_local_star_degree: 2048,
            strategy: DelaunayBuildStrategy::Incremental,
        }
    }
}
/// 普通点集DT失败；没有假成功或未经标记的部分结果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DelaunayError {
    /// 非有限坐标。
    NonFinite,
    /// 超出固定后端安全数值域；不clamp或jitter。
    NumericRange,
    /// 原身份重复；相同位置的不同身份合法。
    DuplicateSource(u64),
    /// 要修改/查找的原身份不存在。
    MissingSource(u64),
    /// 显式数量/工作/导出预算不足，或索引无法无损表示。
    Capacity,
    /// 调用方在公开取消点停止。
    Cancelled,
    /// 修订不能继续增长，禁止回绕后旧引用重新生效。
    RevisionExhausted,
    /// 内部作者与派生后端不一致，不把它当作未命中。
    InconsistentState,
}
impl core::fmt::Display for DelaunayError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Delaunay2: {self:?}")
    }
}
#[cfg(feature = "std")]
impl std::error::Error for DelaunayError {}

/// 同一时刻的完整派生快照；所有u32序号只属于本快照，不能作为跨编辑永久ID。
/// 这些是DT输出索引/邻接元数据，不是第二份可变Mesh/半边作者模型。
#[derive(Clone, Debug, PartialEq)]
pub struct DelaunaySnapshot {
    /// 所属Owner当前修订；不单独充当跨对象身份。
    pub revision: RevisionId,
    /// 真实几何维数。
    pub dimension: DelaunayDimension,
    /// 几何站点，单位m；±0位置合一，作者原始位模式由Owner保留。
    pub points_m: Vec<XY<f64>>,
    /// 每站点累计原来源数量；对应source_ids连续段。
    pub source_ends: Vec<u32>,
    /// 全部原身份，组内递增；不经f64传输。
    pub source_ids: Vec<u64>,
    /// 所有无向真实边，线维集合仍保留链边。
    pub edges: Vec<[u32; 2]>,
    /// CCW三角的站点序号。
    pub triangles: Vec<[u32; 3]>,
    /// 三角侧`3*face+side`的相反侧；边界None，side从第i顶点到下一点。
    pub opposite_halfedges: Vec<Option<u32>>,
    /// 二维CCW凸包；一维仅首尾端点，零维为单点；不是伪闭合线环。
    pub hull: Vec<u32>,
}

/// 点定位关系以原身份代表当前cohort；不是可跨图使用的后端引用。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DelaunayLocation {
    /// 空集。
    Empty,
    /// 命中一个站点；身份为cohort最小原ID。
    Site(u64),
    /// 真实边上。
    Edge([u64; 2]),
    /// CCW三角内部。
    Triangle([u64; 3]),
    /// 在线维凸包/二维凸包外；给出的边用于拓扑定位，不承诺是最近边。
    OutsideHull([u64; 2]),
    /// 单站点集合中未命中；不是一张空平面三角网。
    OutsidePoint(u64),
}
