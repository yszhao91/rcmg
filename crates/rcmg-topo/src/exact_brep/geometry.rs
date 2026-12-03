//! 原精确B-Rep解析几何数据合同。

use alloc::{boxed::Box, vec::Vec};
use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;
use rcmg_surface::{
    ConicalSurface, CylindricalSurface, ExtrusionSurface, LoftSurface, NurbsSurface, PlaneSurface,
    RationalTriangularBezierSurface, RuledSurface, SphericalSurface, SurfaceOfRevolution,
    ToroidalSurface,
};

/// 沿精确路径布置截面的旋转最小化标架规律。
#[derive(Debug, Clone)]
pub struct SweepLaw {
    /// 精确路径曲线。
    pub path: Box<CurveGeometry>,
    /// 路径原生参数域。
    pub path_parameter_range: (f32, f32),
    /// 起点截面 X 轴，求值时会重新投影到切平面。
    pub initial_x_axis: XYZ<f32>,
    /// 从起点到终点累计施加的扭转角。
    pub twist_radians: f32,
    /// 起点比例。
    pub start_scale: f32,
    /// 终点比例。
    pub end_scale: f32,
}

/// 扫掠规律在路径参数处的正交截面标架。
#[derive(Debug, Clone, Copy)]
pub struct SweepFrame {
    /// 路径位置。
    pub origin: XYZ<f32>,
    /// 单位切向。
    pub tangent: XYZ<f32>,
    /// 截面 X 轴。
    pub x_axis: XYZ<f32>,
    /// 截面 Y 轴。
    pub y_axis: XYZ<f32>,
    /// 当前比例。
    pub scale: f32,
}

/// Loft 开放端部的连续性等级。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoftContinuity {
    /// 位置连续。
    G0,
    /// 切向连续。
    G1,
    /// 曲率连续。
    G2,
}

/// Loft 端部导数条件。
#[derive(Debug, Clone, Copy)]
pub struct LoftEndCondition {
    /// 连续性等级。
    pub continuity: LoftContinuity,
    /// 沿放样方向的一阶导数方向。
    pub direction: XYZ<f32>,
    /// 相对相邻截面距离的导数权重。
    pub weight: f32,
}
impl Default for LoftEndCondition {
    fn default() -> Self {
        Self {
            continuity: LoftContinuity::G0,
            direction: XYZ::new(0.0, 0.0, 0.0),
            weight: 1.0,
        }
    }
}

/// 曲线几何类型（简化版，用于 B-Rep）
#[derive(Debug, Clone)]
pub enum CurveGeometry {
    /// NURBS 曲线
    Nurbs(NurbsCurve<f32>),
    /// 直线段
    Line {
        /// 线段起点。
        start: XYZ<f32>,
        /// 线段终点。
        end: XYZ<f32>,
    },
    /// 圆弧
    Arc {
        /// 圆心。
        center: XYZ<f32>,
        /// 半径。
        radius: f32,
        /// 起始参数角。
        start_angle: f32,
        /// 终止参数角。
        end_angle: f32,
    },
    /// 任意三维平面内的有向圆弧。
    CircularArc {
        /// 圆心。
        center: XYZ<f32>,
        /// 圆弧平面单位法向。
        normal: XYZ<f32>,
        /// 参数零角方向。
        reference_direction: XYZ<f32>,
        /// 半径。
        radius: f32,
        /// 起始参数角。
        start_angle: f32,
        /// 终止参数角。
        end_angle: f32,
    },
    /// 截面局部点沿扫掠规律形成的轨迹边。
    SweepRail {
        /// 共享扫掠规律。
        law: Box<SweepLaw>,
        /// 截面局部坐标。
        profile_offset: XYZ<f32>,
    },
    /// 对应截面顶点之间的放样轨迹边。
    LoftRail {
        /// 有序截面点。
        section_points: Vec<XYZ<f32>>,
        /// 是否首尾周期闭合。
        closed: bool,
        /// 是否使用光滑三次插值，否则逐段线性。
        smooth: bool,
    },
}

/// 曲面几何类型（简化版，用于 B-Rep）
#[derive(Debug, Clone)]
pub enum SurfaceGeometry {
    /// 沿基准曲面的单位法向等距偏移。
    Offset {
        /// 被偏移的权威曲面。
        base: Box<SurfaceGeometry>,
        /// 沿基准曲面法向的有符号距离。
        distance: f32,
    },
    /// NURBS 曲面
    Nurbs(NurbsSurface),
    /// 定义在 `u >= 0, v >= 0, u + v <= 1` 上的有理三角 Bé塞尔曲面。
    RationalTriangularBezier(RationalTriangularBezierSurface),
    /// 平面
    Plane(PlaneSurface<f32>),
    /// 圆柱面
    Cylinder(CylindricalSurface<f32>),
    /// 球面
    Sphere(SphericalSurface<f32>),
    /// 圆锥面
    Cone(ConicalSurface<f32>),
    /// 环面
    Torus(ToroidalSurface<f32>),
    /// 旋转曲面
    Revolution(SurfaceOfRevolution<f32>),
    /// 放样曲面
    Loft(LoftSurface<f32>),
    /// 拉伸曲面
    Extrusion(ExtrusionSurface<f32>),
    /// 直纹曲面
    Ruled(RuledSurface<f32>),
    /// 解析轮廓曲线沿固定向量生成的精确拉伸面。
    CurveExtrusion {
        /// 侧面的母线曲线。
        profile: CurveGeometry,
        /// 从底部到顶部的完整拉伸向量。
        direction: XYZ<f32>,
    },
    /// 保留解析母线及其原生参数域的旋转曲面。
    CurveRevolution {
        /// 精确母线。
        profile: CurveGeometry,
        /// 母线原生参数范围。
        profile_parameter_range: (f32, f32),
        /// 旋转轴上一点。
        axis_origin: XYZ<f32>,
        /// 单位旋转轴方向。
        axis_direction: XYZ<f32>,
        /// 起始旋转角。
        start_angle: f32,
        /// 终止旋转角。
        end_angle: f32,
    },
    /// 精确截面母线沿路径规律生成的程序化扫掠曲面。
    CurveSweep {
        /// 截面局部精确曲线。
        profile: CurveGeometry,
        /// 截面曲线原生参数域。
        profile_parameter_range: (f32, f32),
        /// 路径、标架、扭转和缩放规律。
        law: SweepLaw,
    },
    /// 多条对应精确截面曲线之间的程序化放样曲面。
    CurveLoft {
        /// 按放样方向排列的截面曲线。
        sections: Vec<CurveGeometry>,
        /// 每条截面曲线的原生参数域。
        section_parameter_ranges: Vec<(f32, f32)>,
        /// 每条截面在放样方向上的归一化参数，开放放样首尾必须为 0 和 1。
        section_parameters: Vec<f32>,
        /// 是否沿放样方向周期闭合。
        closed: bool,
        /// 是否为直纹放样。
        ruled: bool,
        /// 起始开放端条件。
        start_condition: LoftEndCondition,
        /// 结束开放端条件。
        end_condition: LoftEndCondition,
    },
}
