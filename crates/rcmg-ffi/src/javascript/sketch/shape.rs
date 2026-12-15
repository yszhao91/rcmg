//! 曲线形状自由度。参数与实体索引沿用同一个草图，全部数值无量纲。
use super::*;
use rcmg_cad::constraints::CurveParameter;

#[wasm_bindgen]
impl ConstraintSketch {
    /// 正权重及其非周期区间。固定时驱动极点，释放时由几何条件反求。
    #[wasm_bindgen(js_name=addWeightParameter)]
    pub fn add_weight_parameter(
        &mut self,
        value: f32,
        minimum: f32,
        maximum: f32,
        fixed: bool,
    ) -> Result<usize, JsValue> {
        if !(minimum > 0.
            && minimum < maximum
            && (minimum..=maximum).contains(&value)
            && maximum.is_finite())
        {
            return Err(error("InvalidWeightRange"));
        }
        self.insert(
            E::Parameter(CurveParameter {
                value,
                minimum,
                maximum,
                periodic: false,
            }),
            fixed,
        )
    }
    /// 绑定有理二次中间极点（索引 1）或 NURBS 的零基极点权重。
    #[wasm_bindgen(js_name=curveWeight)]
    pub fn curve_weight(
        &mut self,
        curve: usize,
        index: usize,
        parameter: usize,
    ) -> Result<usize, JsValue> {
        self.add(C::CurveWeight {
            curve: Id(curve),
            index,
            parameter: Id(parameter),
        })
    }
    /// 有向直线的起点指向终点，决定圆或圆弧法向。
    #[wasm_bindgen(js_name=normalAxis)]
    pub fn normal_axis(&mut self, entity: usize, axis: usize) -> Result<usize, JsValue> {
        self.add(C::NormalAxis {
            entity: Id(entity),
            axis: Id(axis),
        })
    }
    /// 原生参数处的切向与有向直线对齐。可选 same、opposite 或 any。
    #[wasm_bindgen(js_name=curveDirection)]
    pub fn curve_direction(
        &mut self,
        curve: usize,
        parameter: usize,
        axis: usize,
        alignment: &str,
    ) -> Result<usize, JsValue> {
        self.add(C::CurveDirection {
            curve: Id(curve),
            parameter: Id(parameter),
            axis: Id(axis),
            alignment: curve_relations::direction(alignment)?,
        })
    }
    /// 读出实际极点权重。
    #[wasm_bindgen(js_name=curveWeightValue)]
    pub fn curve_weight_value(&self, curve: usize, index: usize) -> Result<f32, JsValue> {
        self.owner
            .get_entity(Id(curve))
            .and_then(|e| e.curve_weight(index))
            .ok_or_else(|| error("InvalidCurveWeight"))
    }
    /// 读出作者法向的 xyz 副本，未绑定的方向保留原长度。
    #[wasm_bindgen(js_name=curveNormal)]
    pub fn curve_normal(&self, entity: usize) -> Result<Vec<f32>, JsValue> {
        let n = self
            .owner
            .get_entity(Id(entity))
            .and_then(|e| e.curve_normal())
            .ok_or_else(|| error("InvalidCurveNormal"))?;
        Ok(vec![n.x, n.y, n.z])
    }
}
