//! crate 分层与依赖方向。

/// RCMG crate 所属架构层。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Layer {
    /// 无上游依赖的标量、trait 与指令级原语。
    Foundation,
    /// 稳定值类型、错误和基础数据结构。
    Core,
    /// 线性代数、微积分、统计和张量。
    Mathematics,
    /// 几何描述、曲线曲面、网格、拓扑和空间索引。
    Geometry,
    /// 优化、约束、碰撞和跨领域算法。
    Algorithm,
    /// CAD、物理、机器人等领域语义适配。
    Domain,
    /// GPU、FFI 等外围集成后端。
    Integration,
}

impl Layer {
    /// 返回稳定层级编号，用于报告和架构工具。
    pub const fn number(self) -> u8 {
        match self {
            Self::Foundation => 0,
            Self::Core => 1,
            Self::Mathematics => 2,
            Self::Geometry => 3,
            Self::Algorithm => 4,
            Self::Domain => 5,
            Self::Integration => 6,
        }
    }

    /// 返回中文层级名称。
    pub const fn name(self) -> &'static str {
        match self {
            Self::Foundation => "基础原语",
            Self::Core => "核心值类型",
            Self::Mathematics => "数学计算",
            Self::Geometry => "几何描述",
            Self::Algorithm => "通用算法",
            Self::Domain => "领域适配",
            Self::Integration => "平台集成",
        }
    }
}

/// 一个 crate 的稳定架构登记。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrateBoundary {
    /// Cargo 包名。
    pub package: &'static str,
    /// 所属架构层。
    pub layer: Layer,
    /// 该 crate 的职责摘要。
    pub capability: &'static str,
    /// 从根 crate 访问能力的规范路径。
    pub stable_path: &'static str,
}

/// 全部内部 crate 的唯一边界登记。
pub const CRATE_BOUNDARIES: &[CrateBoundary] = &[
    boundary(
        "rcmg-scalar",
        Layer::Foundation,
        "标量与认证数值原语",
        "numerics::scalar",
    ),
    boundary(
        "rcmg-simd",
        Layer::Foundation,
        "SIMD 原语",
        "platform::simd",
    ),
    boundary("rcmg-traits", Layer::Foundation, "数学公共 trait", "core"),
    boundary("rcmg-core", Layer::Core, "稳定数学值类型", "core"),
    boundary(
        "rcmg-linalg",
        Layer::Mathematics,
        "稠密与稀疏线性代数",
        "numerics::linalg",
    ),
    boundary(
        "rcmg-calculus",
        Layer::Mathematics,
        "微积分、自动微分与频域变换",
        "numerics::calculus",
    ),
    boundary(
        "rcmg-stats",
        Layer::Mathematics,
        "概率统计",
        "numerics::stats",
    ),
    boundary(
        "rcmg-tensor",
        Layer::Mathematics,
        "张量",
        "numerics::tensor",
    ),
    boundary(
        "rcmg-geometry",
        Layer::Geometry,
        "基础几何与认证谓词",
        "geometry::primitives",
    ),
    boundary("rcmg-curve", Layer::Geometry, "参数曲线", "geometry::curve"),
    boundary(
        "rcmg-surface",
        Layer::Geometry,
        "参数曲面",
        "geometry::surface",
    ),
    boundary("rcmg-mesh", Layer::Geometry, "离散网格", "geometry::mesh"),
    boundary(
        "rcmg-topo",
        Layer::Geometry,
        "边界表示与拓扑",
        "geometry::topology",
    ),
    boundary(
        "rcmg-spatial",
        Layer::Geometry,
        "空间索引",
        "algorithmic::spatial",
    ),
    boundary(
        "rcmg-algo",
        Layer::Algorithm,
        "通用几何算法",
        "algorithmic::generic",
    ),
    boundary(
        "rcmg-optim",
        Layer::Mathematics,
        "统一数值优化",
        "numerics::optimization",
    ),
    boundary(
        "rcmg-collision",
        Layer::Algorithm,
        "碰撞查询",
        "algorithmic::collision",
    ),
    boundary(
        "rcmg-constraints",
        Layer::Algorithm,
        "约束描述与互补问题",
        "algorithmic::constraints",
    ),
    boundary("rcmg-game", Layer::Domain, "游戏数学适配", "domain::game"),
    boundary(
        "rcmg-physics",
        Layer::Domain,
        "物理仿真适配",
        "domain::physics",
    ),
    boundary("rcmg-cad", Layer::Domain, "CAD 建模语义", "domain::cad"),
    boundary("rcmg-ai", Layer::Domain, "AI 数学适配", "domain::ai"),
    boundary("rcmg-robot", Layer::Domain, "机器人学适配", "domain::robot"),
    boundary("rcmg-bim", Layer::Domain, "BIM 适配", "domain::bim"),
    boundary(
        "rcmg-autonomous",
        Layer::Domain,
        "自动驾驶适配",
        "domain::autonomous",
    ),
    boundary(
        "rcmg-gpu",
        Layer::Integration,
        "GPU 计算后端",
        "platform::gpu",
    ),
    boundary(
        "rcmg-ffi",
        Layer::Integration,
        "外部语言接口",
        "platform::ffi",
    ),
];

const fn boundary(
    package: &'static str,
    layer: Layer,
    capability: &'static str,
    stable_path: &'static str,
) -> CrateBoundary {
    CrateBoundary {
        package,
        layer,
        capability,
        stable_path,
    }
}

/// 查询内部 crate 的架构登记。
pub fn crate_boundary(package: &str) -> Option<&'static CrateBoundary> {
    CRATE_BOUNDARIES
        .iter()
        .find(|entry| entry.package == package)
}

/// 判断一条内部依赖是否符合单向分层规则。
///
/// 同层依赖允许存在并由依赖图门禁阻止环。领域 crate 之间禁止直接依赖。
/// FFI 出站绑定可消费 Geometry、Algo 点集和 CAD 约束。其它 Algorithm/Domain 仍禁止。
/// GPU 等其他集成后端保持原限制。所有登记层均不得反向依赖 FFI。
pub fn dependency_allowed(source: &str, dependency: &str) -> bool {
    let (Some(source), Some(dependency)) = (crate_boundary(source), crate_boundary(dependency))
    else {
        return false;
    };
    if source.package == dependency.package || dependency.package == "rcmg-ffi" {
        return false;
    }
    // 只扩语言绑定的消费方向；不将 GPU 或整个 Integration 放开到几何层。
    if source.package == "rcmg-ffi"
        && (dependency.layer == Layer::Geometry
            || matches!(dependency.package, "rcmg-algo" | "rcmg-cad"))
    {
        return true;
    }
    match source.layer {
        Layer::Foundation => dependency.layer == Layer::Foundation,
        Layer::Core => matches!(dependency.layer, Layer::Foundation | Layer::Core),
        Layer::Mathematics => dependency.layer <= Layer::Mathematics,
        Layer::Geometry => dependency.layer <= Layer::Geometry,
        Layer::Algorithm => dependency.layer <= Layer::Algorithm,
        Layer::Domain => dependency.layer <= Layer::Algorithm,
        Layer::Integration => matches!(
            dependency.layer,
            Layer::Foundation | Layer::Core | Layer::Mathematics | Layer::Integration
        ),
    }
}
