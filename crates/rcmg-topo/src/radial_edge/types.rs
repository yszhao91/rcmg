/// Radial-edge 顶点稳定 ID。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RadialVertexId(
    /// 调用方维护的稳定数值身份。
    pub u64,
);

/// Radial-edge 几何边稳定 ID。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RadialEdgeId(
    /// 调用方维护的稳定数值身份。
    pub u64,
);

/// Radial-edge 面稳定 ID。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RadialFaceId(
    /// 调用方维护的稳定数值身份。
    pub u64,
);

/// 面内环稳定 ID。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RadialLoopId(
    /// 调用方维护的稳定数值身份。
    pub u64,
);

/// 有向 edge-use 稳定 ID。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RadialUseId(
    /// 调用方维护的稳定数值身份。
    pub u64,
);

/// edge-use 相对几何边端点顺序的方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadialOrientation {
    /// 从边的第一个顶点走向第二个顶点。
    Forward,
    /// 从边的第二个顶点走向第一个顶点。
    Reversed,
}

/// 几何边的拓扑端点类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadialEdgeClosure {
    /// 具有两个不同拓扑端点。
    Open,
    /// 周期边在同一个稳定顶点处闭合。
    Closed,
}

/// 面内 loop 的边界角色。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadialLoopRole {
    /// 面的唯一外边界。
    Outer,
    /// 面中的孔洞边界。
    Inner,
}

/// 纯拓扑顶点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RadialVertex {
    /// 稳定身份。
    pub id: RadialVertexId,
}

/// 可具有任意数量径向 edge-use 的几何边。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RadialEdge {
    /// 稳定身份。
    pub id: RadialEdgeId,
    /// 不随 edge-use 方向变化的规范端点顺序。
    pub vertices: [RadialVertexId; 2],
    /// 开放边或周期闭合边。
    pub closure: RadialEdgeClosure,
    /// 径向双向循环入口；无使用时为空。
    pub first_use: Option<RadialUseId>,
}

/// 面及其面内环循环入口。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RadialFace {
    /// 稳定身份。
    pub id: RadialFaceId,
    /// 面的 loop 双向循环入口。
    pub first_loop: Option<RadialLoopId>,
}

/// 面上的一个边界环。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RadialLoop {
    /// 稳定身份。
    pub id: RadialLoopId,
    /// 所属面。
    pub face: RadialFaceId,
    /// 外边界或孔洞边界。
    pub role: RadialLoopRole,
    /// 环内 edge-use 双向循环入口。
    pub first_use: Option<RadialUseId>,
    /// 同一面中的下一条环。
    pub next_loop: RadialLoopId,
    /// 同一面中的上一条环。
    pub previous_loop: RadialLoopId,
}

/// 同时参与面环循环和边径向循环的有向边使用。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RadialEdgeUse {
    /// 稳定身份。
    pub id: RadialUseId,
    /// 被使用的几何边。
    pub edge: RadialEdgeId,
    /// 所属面内环。
    pub loop_id: RadialLoopId,
    /// 相对边规范端点顺序的方向。
    pub orientation: RadialOrientation,
    /// 面环中的下一项。
    pub next: RadialUseId,
    /// 面环中的上一项。
    pub previous: RadialUseId,
    /// 同一几何边径向循环中的下一项。
    pub radial_next: RadialUseId,
    /// 同一几何边径向循环中的上一项。
    pub radial_previous: RadialUseId,
}

/// Radial-edge 拓扑编辑错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadialTopologyError {
    /// 顶点 ID 已存在。
    DuplicateVertex(RadialVertexId),
    /// 边 ID 已存在。
    DuplicateEdge(RadialEdgeId),
    /// 面 ID 已存在。
    DuplicateFace(RadialFaceId),
    /// 环 ID 已存在。
    DuplicateLoop(RadialLoopId),
    /// edge-use ID 已存在。
    DuplicateUse(RadialUseId),
    /// 引用的顶点不存在。
    MissingVertex(RadialVertexId),
    /// 引用的边不存在。
    MissingEdge(RadialEdgeId),
    /// 引用的面不存在。
    MissingFace(RadialFaceId),
    /// 引用的环不存在。
    MissingLoop(RadialLoopId),
    /// 引用的 edge-use 不存在。
    MissingUse(RadialUseId),
    /// 边的两个端点相同。
    DegenerateEdge(RadialVertexId),
    /// 顶点仍被至少一条边引用。
    VertexInUse(RadialVertexId),
    /// 边仍具有径向 edge-use。
    EdgeHasUses(RadialEdgeId),
    /// 面仍拥有边界 loop。
    FaceHasLoops(RadialFaceId),
    /// loop 仍拥有 edge-use。
    LoopHasUses(RadialLoopId),
    /// loop 的局部双向循环不满足删除前置条件。
    BrokenLoopCycle(RadialLoopId),
    /// edge-use 的面环或径向环不满足删除前置条件。
    BrokenUseCycle(RadialUseId),
}
