//! 只映射曲线构造参数。控制数据校验与微分属于 rcmg-curve。
use super::{
    entities::{controls, vector},
    *,
};
use rcmg_curve::ParametricCurve as Curve;
#[wasm_bindgen]
impl ConstraintSketch {
    /// 有限线段，端点 xyz（m），参数 `[0,1]`。
    #[wasm_bindgen(js_name=addCurveLine)]
    pub fn add_curve_line(
        &mut self,
        start_m: &[f32],
        end_m: &[f32],
        fixed: bool,
    ) -> Result<usize, JsValue> {
        self.insert(
            E::Curve(Curve::Line {
                start: vector(start_m)?,
                end: vector(end_m)?,
            }),
            fixed,
        )
    }
    /// 完整圆，圆心及圆周点 xyz（m），参数 rad。
    #[wasm_bindgen(js_name=addCurveCircle)]
    pub fn add_curve_circle(
        &mut self,
        center_m: &[f32],
        rim_m: &[f32],
        normal: &[f32],
        fixed: bool,
    ) -> Result<usize, JsValue> {
        self.insert(
            E::Curve(Curve::Circle {
                center: vector(center_m)?,
                rim: vector(rim_m)?,
                normal: vector(normal)?,
            }),
            fixed,
        )
    }
    /// 有向弧。端点和圆心 xyz（m），参数 `[0,1]`。建弧时检查端点及平面。
    #[wasm_bindgen(js_name=addCircularArc)]
    pub fn add_circular_arc(
        &mut self,
        center_m: &[f32],
        start_m: &[f32],
        end_m: &[f32],
        normal: &[f32],
        clockwise: bool,
        fixed: bool,
    ) -> Result<usize, JsValue> {
        let c = Curve::CircularArc {
            center: vector(center_m)?,
            start: vector(start_m)?,
            end: vector(end_m)?,
            normal: vector(normal)?,
            clockwise,
        };
        c.project_circular_arc(vector(start_m)?).map_err(error)?;
        self.insert(E::Curve(c), fixed)
    }
    /// 椭圆。中心和两半轴向量用 m，参数 rad。
    #[wasm_bindgen(js_name=addEllipse)]
    pub fn add_ellipse(
        &mut self,
        center_m: &[f32],
        major_m: &[f32],
        minor_m: &[f32],
        fixed: bool,
    ) -> Result<usize, JsValue> {
        self.insert(
            E::Curve(Curve::Ellipse {
                center: vector(center_m)?,
                major: vector(major_m)?,
                minor: vector(minor_m)?,
            }),
            fixed,
        )
    }
    /// 椭圆弧。中心和半轴向量用 m，起止角 rad，参数 `[0,1]`。
    #[wasm_bindgen(js_name=addEllipticArc)]
    pub fn add_elliptic_arc(
        &mut self,
        center_m: &[f32],
        major_m: &[f32],
        minor_m: &[f32],
        angles_rad: &[f32],
        clockwise: bool,
        fixed: bool,
    ) -> Result<usize, JsValue> {
        let [start_angle, end_angle] = angles_rad else {
            return Err(error("ExpectedAngles"));
        };
        self.insert(
            E::Curve(Curve::EllipticArc {
                center: vector(center_m)?,
                major: vector(major_m)?,
                minor: vector(minor_m)?,
                start_angle: *start_angle,
                end_angle: *end_angle,
                clockwise,
            }),
            fixed,
        )
    }
    /// 抛物线。顶点、二次和一次方向向量用 m，原生域 `[min,max]`。
    #[wasm_bindgen(js_name=addParabola)]
    pub fn add_parabola(
        &mut self,
        vertex_m: &[f32],
        axis_m: &[f32],
        lateral_m: &[f32],
        domain: &[f32],
        fixed: bool,
    ) -> Result<usize, JsValue> {
        let [lo, hi] = domain else {
            return Err(error("ExpectedDomain"));
        };
        self.insert(
            E::Curve(Curve::Parabola {
                vertex: vector(vertex_m)?,
                axis: vector(axis_m)?,
                lateral: vector(lateral_m)?,
                min_parameter: *lo,
                max_parameter: *hi,
            }),
            fixed,
        )
    }
    /// 双曲线。中心和半轴向量用 m，负分支为 -1。
    #[wasm_bindgen(js_name=addHyperbola)]
    pub fn add_hyperbola(
        &mut self,
        center_m: &[f32],
        major_m: &[f32],
        minor_m: &[f32],
        negative: bool,
        domain: &[f32],
        fixed: bool,
    ) -> Result<usize, JsValue> {
        let [lo, hi] = domain else {
            return Err(error("ExpectedDomain"));
        };
        self.insert(
            E::Curve(Curve::Hyperbola {
                center: vector(center_m)?,
                major: vector(major_m)?,
                minor: vector(minor_m)?,
                branch: if negative { -1 } else { 1 },
                min_parameter: *lo,
                max_parameter: *hi,
            }),
            fixed,
        )
    }
    /// 有理二次曲线。三个 xyz 点用 m，中间权重无量纲。
    #[wasm_bindgen(js_name=addRationalQuadratic)]
    pub fn add_rational_quadratic(
        &mut self,
        start_m: &[f32],
        control_m: &[f32],
        end_m: &[f32],
        weight: f32,
        fixed: bool,
    ) -> Result<usize, JsValue> {
        self.insert(
            E::Curve(Curve::RationalQuadratic {
                start: vector(start_m)?,
                control: vector(control_m)?,
                end: vector(end_m)?,
                weight,
            }),
            fixed,
        )
    }
    /// 贝塞尔，2–128 个控制点，xyz 交错，单位 m。
    #[wasm_bindgen(js_name=addBezier)]
    pub fn add_bezier(&mut self, xyz_m: &[f32], fixed: bool) -> Result<usize, JsValue> {
        self.insert(
            E::Curve(Curve::Bezier {
                control_points: controls(xyz_m)?,
            }),
            fixed,
        )
    }
    /// B 样条，2–128 个 xyz 控制点（m），保留节点域与正权。
    #[wasm_bindgen(js_name=addBSpline)]
    pub fn add_bspline(
        &mut self,
        degree: usize,
        xyz_m: &[f32],
        knots: &[f32],
        weights: &[f32],
        closed: bool,
        fixed: bool,
    ) -> Result<usize, JsValue> {
        let control_points = controls(xyz_m)?;
        if degree >= control_points.len()
            || weights.len() != control_points.len()
            || knots.len() != control_points.len() + degree + 1
        {
            return Err(error("InvalidSpline"));
        }
        self.insert(
            E::Curve(Curve::BSpline {
                degree,
                control_points,
                knots: knots.to_vec(),
                weights: weights.to_vec(),
                closed,
            }),
            fixed,
        )
    }
}
