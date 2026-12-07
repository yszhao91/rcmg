//! 中性数据合同：原点索引、来源行和边两侧材料域；没有作者对象或几何容差。
use alloc::vec::Vec;

/// 已由原平面图Owner分割成原子段的真实约束。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanarConstraint<R> {
    /// 原输入点索引；同几何位置必须先有唯一、明确的来源cohort，禁止隐式焊接。
    pub vertices: [usize; 2],
    /// 沿`vertices[0]→vertices[1]`的`[左域,右域]`；None域为外部/孔。
    /// 整个字段None为面内作者线：约束三角化，但不改变材料域。
    pub regions: Option<[Option<R>; 2]>,
}

/// 调用者显式数量预算；不是后端暂存字节上界或实时性能声明。
#[derive(Debug, Clone, Copy)]
pub struct PlanarConstraintLimits {
    /// 最大真实输入点数。
    pub max_vertices: usize,
    /// 最大原子约束行数（重复来源同样计数）。
    pub max_constraints: usize,
    /// 最大实际材料三角输出数；失败不返回部分输出。
    pub max_triangles: usize,
}

/// 一条输出侧的原输入约束行；多个声明保持完整来源，不任取首/末项。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanarConstraintUse {
    /// 原约束数组中的行编号。
    pub constraint: usize,
    /// 输出有向侧相对原输入约束反向。
    pub reversed: bool,
}

/// 只输出实际材料域内三角；顶点都是原输入索引，没有后端插入的作者点。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanarConstrainedTriangle<R> {
    /// 原输入顶点索引，沿公共工作平面CCW。
    pub vertices: [usize; 3],
    /// 原调用者材料域身份；不等于后端临时三角/Face编号。
    pub region: R,
    /// `side[i]`与`vertices[i]`相对；未约束内部对角为空。
    pub sides: [Vec<PlanarConstraintUse>; 3],
}

/// 明确失败，禁止静默删除约束/填孔或回退为普通耳切。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarConstraintError {
    /// 输入或输出超过调用者预算。
    Capacity,
    /// 自有缓冲无法预留（后端分配仍遵循Rust全局分配策略）。
    Allocation,
    /// 非有限、后端数值域不支持或输入点少于三个。
    InvalidVertex,
    /// 两个输入索引几何位置完全相同，来源cohort未统一。
    DuplicateVertex,
    /// 地址越界/自环。
    InvalidConstraint,
    /// 约束真正交叉；调用者须由原arrangement分割后提交。
    CrossingConstraint,
    /// 存在原输入顶点落在约束中间，输入尚未原子化。
    NonAtomicConstraint,
    /// 同一边两侧域声明冲突或材料边界未闭合。
    ConflictingRegions,
    /// 全图未产生任何材料三角。
    EmptyMaterial,
}

/// 与调用者原取消/工作预算共用一个出口，不持有另一任务或计数器。
#[derive(Debug, PartialEq, Eq)]
pub enum PlanarConstraintWorkError<E> {
    /// 几何/来源/数量失败。
    Geometry(PlanarConstraintError),
    /// 原调用者停止原因。
    Stopped(E),
}
impl<E> From<PlanarConstraintError> for PlanarConstraintWorkError<E> {
    fn from(value: PlanarConstraintError) -> Self {
        Self::Geometry(value)
    }
}
