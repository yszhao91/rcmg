//! 原生参数曲线关系。索引属于当前草图，不以位置推测曲线身份。
use super::*;
use rcmg_cad::constraints::{ContinuityOrder, TangentAlignment};
use rcmg_curve::CurveControl;
pub(super) fn direction(value: &str) -> Result<TangentAlignment, JsValue> {
    match value {
        "same" => Ok(TangentAlignment::Same),
        "opposite" => Ok(TangentAlignment::Opposite),
        "any" => Ok(TangentAlignment::Any),
        _ => Err(error("InvalidAlignment")),
    }
}
fn selector(control: &str, index: usize) -> Result<CurveControl, JsValue> {
    match (control, index) {
        ("start", 0) => Ok(CurveControl::Start),
        ("end", 0) => Ok(CurveControl::End),
        ("center", 0) => Ok(CurveControl::Center),
        ("rim", 0) => Ok(CurveControl::Rim),
        ("major", 0) => Ok(CurveControl::Major),
        ("minor", 0) => Ok(CurveControl::Minor),
        ("control", i) => Ok(CurveControl::Control(i)),
        _ => Err(error("InvalidControl")),
    }
}
#[wasm_bindgen]
impl ConstraintSketch {
    /// 点在曲线上，parameter 是原生参数实体索引。
    #[wasm_bindgen(js_name=pointOnCurve)]
    pub fn point_on_curve(
        &mut self,
        point: usize,
        curve: usize,
        parameter: usize,
    ) -> Result<usize, JsValue> {
        self.add(C::PointOnCurve {
            point: Id(point),
            curve: Id(curve),
            parameter: Id(parameter),
        })
    }
    /// 点到曲线法距 m，parameter 为实体索引。
    #[wasm_bindgen(js_name=pointCurveDistance)]
    pub fn point_curve_distance(
        &mut self,
        point: usize,
        curve: usize,
        parameter: usize,
        distance_m: f32,
    ) -> Result<usize, JsValue> {
        self.add(C::PointCurveDistance {
            point: Id(point),
            curve: Id(curve),
            parameter: Id(parameter),
            distance: distance_m,
        })
    }
    /// 两个原生参数位置重合。
    #[wasm_bindgen(js_name=curveCoincident)]
    pub fn curve_coincident(
        &mut self,
        curve_a: usize,
        parameter_a: usize,
        curve_b: usize,
        parameter_b: usize,
    ) -> Result<usize, JsValue> {
        self.add(C::CurveCoincident {
            curve_a: Id(curve_a),
            parameter_a: Id(parameter_a),
            curve_b: Id(curve_b),
            parameter_b: Id(parameter_b),
        })
    }
    /// 原生切向约束，alignment 取 same/opposite/any，可附加接点重合。
    #[wasm_bindgen(js_name=curveTangent)]
    pub fn curve_tangent(
        &mut self,
        curve_a: usize,
        parameter_a: usize,
        curve_b: usize,
        parameter_b: usize,
        alignment: &str,
        coincident: bool,
    ) -> Result<usize, JsValue> {
        self.add(C::CurveTangent {
            curve_a: Id(curve_a),
            parameter_a: Id(parameter_a),
            curve_b: Id(curve_b),
            parameter_b: Id(parameter_b),
            alignment: direction(alignment)?,
            coincident,
        })
    }
    /// G0/G1/G2 连续，alignment 取 same/opposite/any。
    #[wasm_bindgen(js_name=curveContinuity)]
    pub fn curve_continuity(
        &mut self,
        curve_a: usize,
        parameter_a: usize,
        curve_b: usize,
        parameter_b: usize,
        order: &str,
        alignment: &str,
    ) -> Result<usize, JsValue> {
        self.add(C::CurveContinuity {
            curve_a: Id(curve_a),
            parameter_a: Id(parameter_a),
            curve_b: Id(curve_b),
            parameter_b: Id(parameter_b),
            order: match order {
                "G0" => ContinuityOrder::G0,
                "G1" => ContinuityOrder::G1,
                "G2" => ContinuityOrder::G2,
                _ => return Err(error("InvalidContinuity")),
            },
            alignment: direction(alignment)?,
        })
    }
    /// 参数曲线长度 m。
    #[wasm_bindgen(js_name=curveLength)]
    pub fn curve_length(&mut self, curve: usize, length_m: f32) -> Result<usize, JsValue> {
        self.add(C::CurveLength {
            curve: Id(curve),
            length: length_m,
        })
    }
    /// 绑定 start/end/center/rim/major/minor 或 control 与零基索引，非 control 的索引为零。
    #[wasm_bindgen(js_name=curveControlPoint)]
    pub fn curve_control_point(
        &mut self,
        curve: usize,
        control: &str,
        index: usize,
        point: usize,
    ) -> Result<usize, JsValue> {
        self.add(C::CurveControlPoint {
            curve: Id(curve),
            control: selector(control, index)?,
            point: Id(point),
        })
    }
    /// 约束两条曲线的弧长。ratio 无量纲，offset_m 为带符号的 m。
    #[wasm_bindgen(js_name=curveLengthRelation)]
    pub fn curve_length_relation(
        &mut self,
        a: usize,
        b: usize,
        ratio: f32,
        offset_m: f32,
    ) -> Result<usize, JsValue> {
        self.add(C::CurveLengthRelation {
            curve_a: Id(a),
            curve_b: Id(b),
            ratio,
            offset_m,
        })
    }
}
