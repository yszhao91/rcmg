//! 几何约束类型。

#![allow(missing_docs)]

use super::{
    AngleBranch, ConstraintAxis, ContinuityOrder, DistanceSide, EntityId, TangentAlignment,
    TangentMode,
};
use rcmg_core::XYZ;
use rcmg_curve::CurveControl;

super::declaration::declare_constraints! {
    Distance {
        entity_a: EntityId,
        entity_b: EntityId,
        distance: f32,
    },
    DistanceX {
        entity_a: EntityId,
        entity_b: EntityId,
        distance: f32,
    },
    DistanceY {
        entity_a: EntityId,
        entity_b: EntityId,
        distance: f32,
    },
    /// 点到由两点定义的无限支撑直线的垂直距离。
    PointLineDistancePoints {
        point: EntityId,
        start: EntityId,
        end: EntityId,
        distance: f32,
        side: DistanceSide,
        plane_normal: XYZ<f32>,
    },
    /// 两条由端点定义的支撑直线保持平行并具有指定法向距离。
    ParallelDistancePoints {
        a0: EntityId,
        a1: EntityId,
        b0: EntityId,
        b1: EntityId,
        distance: f32,
        side: DistanceSide,
        plane_normal: XYZ<f32>,
    },
    DistanceZ {
        entity_a: EntityId,
        entity_b: EntityId,
        distance: f32,
    },
    Angle {
        line_a: EntityId,
        line_b: EntityId,
        angle: f32,
        branch: AngleBranch,
        plane_normal: XYZ<f32>,
    },
    Parallel {
        line_a: EntityId,
        line_b: EntityId,
    },
    Perpendicular {
        line_a: EntityId,
        line_b: EntityId,
    },
    Coincident {
        point_a: EntityId,
        point_b: EntityId,
    },
    Tangent {
        curve_a: EntityId,
        curve_b: EntityId,
        point: Option<EntityId>,
    },
    CircleTangent {
        circle_a: EntityId,
        circle_b: EntityId,
        mode: TangentMode,
    },
    Horizontal { line: EntityId },
    Vertical { line: EntityId },
    HorizontalPoints {
        point_a: EntityId,
        point_b: EntityId,
    },
    VerticalPoints {
        point_a: EntityId,
        point_b: EntityId,
    },
    Collinear {
        point_a: EntityId,
        point_b: EntityId,
        point_c: EntityId,
    },
    Symmetric {
        entity_a: EntityId,
        entity_b: EntityId,
        axis: EntityId,
    },
    EqualLength {
        line_a: EntityId,
        line_b: EntityId,
    },
    EqualRadius {
        circle_a: EntityId,
        circle_b: EntityId,
    },
    EqualDistance {
        entity_a: EntityId,
        entity_b: EntityId,
        entity_c: EntityId,
        entity_d: EntityId,
    },
    Radius {
        circle: EntityId,
        radius: f32,
    },
    Diameter {
        circle: EntityId,
        diameter: f32,
    },
    ArcLength {
        arc: EntityId,
        length: f32,
    },
    LockCoordinate {
        entity: EntityId,
        axis: ConstraintAxis,
        value: f32,
    },
    Fixed { entity: EntityId },
    PointOnLine {
        point: EntityId,
        line: EntityId,
    },
    PointOnCircle {
        point: EntityId,
        circle: EntityId,
    },
    Midpoint {
        point: EntityId,
        line: EntityId,
    },
    Concentric {
        circle_a: EntityId,
        circle_b: EntityId,
    },
    /// 两组三点角等大。顶点分别是 apex_a、apex_b。分支独立，法向共用，角度单位 rad。
    EqualAnglePoints {
        a0: EntityId, apex_a: EntityId, a1: EntityId,
        b0: EntityId, apex_b: EntityId, b1: EntityId,
        branch_a: AngleBranch, branch_b: AngleBranch, plane_normal: XYZ<f32>,
    },
    /// 两条有限参数曲线的原生弧长关系。左长 = ratio × 右长 + offset_m，长度 m。
    CurveLengthRelation {
        curve_a: EntityId, curve_b: EntityId, ratio: f32, offset_m: f32,
    },
    AnglePoints {
        a0: EntityId,
        a1: EntityId,
        b0: EntityId,
        b1: EntityId,
        angle: f32,
        branch: AngleBranch,
        plane_normal: XYZ<f32>,
    },
    ParallelPoints {
        a0: EntityId,
        a1: EntityId,
        b0: EntityId,
        b1: EntityId,
    },
    PerpendicularPoints {
        a0: EntityId,
        a1: EntityId,
        b0: EntityId,
        b1: EntityId,
    },
    PointOnLinePoints {
        point: EntityId,
        start: EntityId,
        end: EntityId,
    },
    /// 点位于由原点和方向点定义的射线上。
    PointOnRayPoints {
        point: EntityId,
        origin: EntityId,
        through: EntityId,
    },
    PointOnCirclePoints {
        point: EntityId,
        center: EntityId,
        rim: EntityId,
    },
    MidpointPoints {
        point: EntityId,
        start: EntityId,
        end: EntityId,
    },
    SymmetricPoints {
        a: EntityId,
        b: EntityId,
        axis_start: EntityId,
        axis_end: EntityId,
    },
    /// 已由独立约束限制在同一平面内的两点关于平面内轴线对称。
    ///
    /// 该约束只产生平面内的两个独立方程，避免与点的平面锁定重复。
    PlanarSymmetricPoints {
        a: EntityId,
        b: EntityId,
        axis_start: EntityId,
        axis_end: EntityId,
        plane_normal: XYZ<f32>,
    },
    TangentLineCirclePoints {
        line_start: EntityId,
        line_end: EntityId,
        center: EntityId,
        rim: EntityId,
        /// 草图平面的定向单位法向。
        plane_normal: XYZ<f32>,
        /// 圆心位于有向直线左侧为 `1`，右侧为 `-1`。
        side: f32,
    },
    TangentCirclesPoints {
        center_a: EntityId,
        rim_a: EntityId,
        center_b: EntityId,
        rim_b: EntityId,
        mode: TangentMode,
    },
    ArcLengthPoints {
        center: EntityId,
        start: EntityId,
        end: EntityId,
        length: f32,
        branch: AngleBranch,
        plane_normal: XYZ<f32>,
    },
    /// 由圆心、起点和终点定义的有向圆弧扫角尺寸。
    ArcSweepAnglePoints {
        center: EntityId,
        start: EntityId,
        end: EntityId,
        angle: f32,
        branch: AngleBranch,
        plane_normal: XYZ<f32>,
    },
    /// 点位于参数曲线上；参数实体保留沿曲线滑动的一个自由度。
    PointOnCurve {
        point: EntityId,
        curve: EntityId,
        parameter: EntityId,
    },
    /// 点到参数曲线在指定分支上的法向距离。
    PointCurveDistance {
        point: EntityId,
        curve: EntityId,
        parameter: EntityId,
        distance: f32,
    },
    /// 两条参数曲线在各自参数处接触。
    CurveCoincident {
        curve_a: EntityId,
        parameter_a: EntityId,
        curve_b: EntityId,
        parameter_b: EntityId,
    },
    /// 两条参数曲线在指定参数处相切，可选择同时施加接触条件。
    CurveTangent {
        curve_a: EntityId,
        parameter_a: EntityId,
        curve_b: EntityId,
        parameter_b: EntityId,
        alignment: TangentAlignment,
        coincident: bool,
    },
    /// 参数曲线的 G0/G1/G2 连续性。
    CurveContinuity {
        curve_a: EntityId,
        parameter_a: EntityId,
        curve_b: EntityId,
        parameter_b: EntityId,
        order: ContinuityOrder,
        alignment: TangentAlignment,
    },
    /// 参数曲线弧长尺寸。
    CurveLength {
        curve: EntityId,
        length: f32,
    },
    /// 将可选择控制点与曲线内部参数双向绑定。
    CurveControlPoint {
        curve: EntityId,
        control: CurveControl,
        point: EntityId,
    },
    /// 有向弧中点到弦中点的距离（m）。共面和等半径由建弧方程独立保证。
    ArcSagittaPoints {
        center: EntityId,
        start: EntityId,
        end: EntityId,
        sagitta_m: f32,
        branch: AngleBranch,
        plane_normal: XYZ<f32>,
    },
    /// 两段距离的驱动关系 |AB| = ratio × |CD| + offset_m。比例为正，差值用 m。
    DistanceRelationPoints {
        entity_a: EntityId,
        entity_b: EntityId,
        entity_c: EntityId,
        entity_d: EntityId,
        ratio: f32,
        offset_m: f32,
    },
    /// 绑定有理曲线的正权重和无量纲标量实体。二次曲线只选中间极点（下标 1）。
    CurveWeight { curve: EntityId, index: usize, parameter: EntityId },
    /// 圆或弧的单位法向与线段从起点到终点的方向一致。
    NormalAxis { entity: EntityId, axis: EntityId },
    /// 原生参数处的切线方向与独立空间轴的关系，不要求切点落在轴上。
    CurveDirection { curve: EntityId, parameter: EntityId, axis: EntityId, alignment: TangentAlignment },
}
