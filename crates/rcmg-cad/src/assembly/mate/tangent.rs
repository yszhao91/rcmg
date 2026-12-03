//! 相切配合的领域语义与解析能力矩阵。

/// 相切接触拓扑。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TangentContactMode {
    /// 两个实体位于彼此外侧，目标距离为半径之和。
    #[default]
    External,
    /// 一个实体位于另一个实体内侧，目标距离为半径之差的绝对值。
    Internal,
}

/// 与具体拓扑内核解耦的相切几何类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TangentGeometryClass {
    /// 平面。
    Plane,
    /// 圆柱面。
    Cylinder,
    /// 球面。
    Sphere,
    /// 圆或圆弧。
    Circle,
    /// 圆锥面。
    Cone,
    /// 圆环面。
    Torus,
    /// 通过离散采样描述的曲面。
    SampledSurface,
    /// 不属于已知相切类别的几何。
    Other,
}

/// 一对几何实体的相切求解能力。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TangentPairSupport {
    /// 当前解析求解器可直接求解。
    Analytic,
    /// 必须补充接触参数或局部参数锚点后才能求解。
    RequiresContactParameter,
    /// 该组合没有定义专业相切语义。
    Unsupported,
}

impl TangentPairSupport {
    /// 面向命令、GUI 和 AI 的稳定诊断文本。
    pub const fn diagnostic(self) -> &'static str {
        match self {
            Self::Analytic => "支持解析相切求解",
            Self::RequiresContactParameter => {
                "该相切组合需要显式曲面参数或接触锚点，不能使用中心距离近似"
            }
            Self::Unsupported => "该几何组合没有定义可求解的相切关系",
        }
    }
}

/// 查询解析相切能力；这是所有上层场景的唯一能力判定入口。
pub const fn tangent_pair_support(
    first: TangentGeometryClass,
    second: TangentGeometryClass,
    contact_mode: TangentContactMode,
) -> TangentPairSupport {
    use TangentGeometryClass::{
        Circle, Cone, Cylinder, Other, Plane, SampledSurface, Sphere, Torus,
    };
    use TangentPairSupport::{Analytic, RequiresContactParameter, Unsupported};

    if matches!(first, Cone | Torus) || matches!(second, Cone | Torus) {
        return RequiresContactParameter;
    }
    if matches!(first, Other) || matches!(second, Other) {
        return Unsupported;
    }
    match (first, second, contact_mode) {
        (SampledSurface, SampledSurface, _) => Analytic,
        (Sphere, Sphere, _) | (Cylinder, Cylinder, _) | (Circle, Circle, _)
        | (Sphere, Cylinder, _) | (Cylinder, Sphere, _) => Analytic,
        (Plane, Sphere, TangentContactMode::External)
        | (Sphere, Plane, TangentContactMode::External)
        | (Plane, Cylinder, TangentContactMode::External)
        | (Cylinder, Plane, TangentContactMode::External) => Analytic,
        _ => Unsupported,
    }
}
