//! 绑定层只处理单位、数组、容量与原始身份。曲线定义与检查复用原生类型。
use super::*;
use rcmg_cad::constraints::CurveParameter;
use rcmg_curve::ParametricCurve as Curve;

pub(super) fn vector(v: &[f32]) -> Result<XYZ<f32>, JsValue> {
    let [x, y, z] = v else {
        return Err(error("ExpectedXYZ"));
    };
    if v.iter().any(|v| !v.is_finite()) {
        return Err(error("NonFiniteVector"));
    }
    Ok(XYZ::new(*x, *y, *z))
}
pub(super) fn controls(coords: &[f32]) -> Result<Vec<XYZ<f32>>, JsValue> {
    if !(6..=384).contains(&coords.len()) || !coords.len().is_multiple_of(3) {
        return Err(error("InvalidControlCount"));
    }
    coords
        .as_chunks::<3>()
        .0
        .iter()
        .map(|xyz| vector(xyz))
        .collect()
}

impl ConstraintSketch {
    pub(super) fn insert(&mut self, e: E, fixed: bool) -> Result<usize, JsValue> {
        if !e.is_valid() {
            return Err(error("InvalidEntity"));
        }
        if self.owner.entity_count() >= 256 || self.variables + self.shape_columns + e.dof_count() > 768 {
            return Err(error("EntityLimit"));
        }
        if matches!(e, E::Point(_)) {
            if self.points.len() >= POINT_LIMIT {
                return Err(error("PointLimit"));
            }
            self.points.push(self.owner.entity_count() as u32);
        }
        self.variables += e.dof_count();
        let id = self.owner.add_entity(e);
        if fixed {
            self.owner.fix_entity(id);
        }
        self.solved = false;
        Ok(id.0)
    }
    fn curve(&self, id: usize) -> Result<&Curve, JsValue> {
        match self.owner.get_entity(Id(id)) {
            Some(E::Curve(c)) => Ok(c),
            _ => Err(error("ExpectedCurve")),
        }
    }
}

#[wasm_bindgen]
impl ConstraintSketch {
    /// 与 pointsM 中各 XY 对逐项对应的全局实体索引。
    #[wasm_bindgen(js_name=pointIds)]
    pub fn point_ids(&self) -> Vec<u32> {
        self.points.clone()
    }

    /// 复制原生展开状态。世界坐标和长度用 m，角度用 rad，参数保留原生单位。
    #[wasm_bindgen(js_name=entityState)]
    pub fn entity_state(&self, id: usize) -> Result<Vec<f32>, JsValue> {
        self.owner
            .get_entity(Id(id))
            .map(E::to_params)
            .ok_or_else(|| error("MissingEntity"))
    }

    /// 空间点 xyz（m），不自动锁定 Z。平面点仍用 addPoint。
    #[wasm_bindgen(js_name=addPoint3)]
    pub fn add_point3(&mut self, xyz_m: &[f32], fixed: bool) -> Result<usize, JsValue> {
        self.insert(E::Point(vector(xyz_m)?), fixed)
    }
    /// 直线实体的两端 xyz（m）。参数曲线用 addCurveLine。
    #[wasm_bindgen(js_name=addLine)]
    pub fn add_line(
        &mut self,
        start_m: &[f32],
        end_m: &[f32],
        fixed: bool,
    ) -> Result<usize, JsValue> {
        self.insert(
            E::Line {
                start: vector(start_m)?,
                end: vector(end_m)?,
            },
            fixed,
        )
    }
    /// 圆实体。圆心 xyz 和半径 m，法向无量纲。
    #[wasm_bindgen(js_name=addCircle)]
    pub fn add_circle(
        &mut self,
        center_m: &[f32],
        radius_m: f32,
        normal: &[f32],
        fixed: bool,
    ) -> Result<usize, JsValue> {
        self.insert(
            E::Circle {
                center: vector(center_m)?,
                radius: radius_m,
                normal: vector(normal)?,
            },
            fixed,
        )
    }
    /// 圆弧实体。圆心 xyz 和半径 m，角度 rad，法向无量纲。
    #[wasm_bindgen(js_name=addArc)]
    pub fn add_arc(
        &mut self,
        center_m: &[f32],
        radius_m: f32,
        start_rad: f32,
        end_rad: f32,
        normal: &[f32],
        fixed: bool,
    ) -> Result<usize, JsValue> {
        self.insert(
            E::Arc {
                center: vector(center_m)?,
                radius: radius_m,
                start_angle: start_rad,
                end_angle: end_rad,
                normal: vector(normal)?,
            },
            fixed,
        )
    }

    /// 原生参数实体。有限曲线拒绝越界输入，周期曲线允许绕回。
    #[wasm_bindgen(js_name=addParameter)]
    pub fn add_parameter(
        &mut self,
        curve: usize,
        value: f32,
        fixed: bool,
    ) -> Result<usize, JsValue> {
        let p = parameter(self.curve(curve)?, value)?;
        self.insert(E::Parameter(p), fixed)
    }
    /// 返回夹域或回绕后的原生参数。
    #[wasm_bindgen(js_name=parameterValue)]
    pub fn parameter_value(&self, id: usize) -> Result<f32, JsValue> {
        match self.owner.get_entity(Id(id)) {
            Some(E::Parameter(p)) => Ok(p.resolved()),
            _ => Err(error("ExpectedParameter")),
        }
    }
    /// 查询位置 m、单位切向、曲率向量 1/m，三个 xyz 依次排列。非正则点拒绝。
    #[wasm_bindgen(js_name=curveFrame)]
    pub fn curve_frame(&self, id: usize, value: f32) -> Result<Vec<f32>, JsValue> {
        let c = self.curve(id)?;
        let p = parameter(c, value)?;
        let jet = c.jet(p.resolved());
        let (t, k) = jet
            .differential_frame()
            .ok_or_else(|| error("SingularCurve"))?;
        Ok([jet.point, t, k]
            .into_iter()
            .flat_map(|v| [v.x, v.y, v.z])
            .collect())
    }
}

fn parameter(curve: &Curve, value: f32) -> Result<CurveParameter, JsValue> {
    let p = CurveParameter::for_curve(curve, value).ok_or_else(|| error("InvalidParameter"))?;
    if !p.periodic && !(p.minimum..=p.maximum).contains(&value) {
        return Err(error("OutsideCurve"));
    }
    Ok(p)
}
