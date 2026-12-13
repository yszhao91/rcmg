//! 出站选项；填充、布尔和数值预算转换到原Owner，不在绑定实现规则。
use rcmg_topo::{
    BooleanOp,
    polygon::{PolygonFillRule, PolygonOptions},
};
use wasm_bindgen::prelude::*;

/// 材料布尔操作；差集固定为A减B。
#[wasm_bindgen]
#[derive(Clone, Copy)]
pub enum PlanarBooleanOperation {
    /// 并集。
    Union,
    /// 交集。
    Intersection,
    /// A减B。
    Difference,
    /// 对称差。
    Xor,
}
impl From<PlanarBooleanOperation> for BooleanOp {
    fn from(value: PlanarBooleanOperation) -> Self {
        match value {
            PlanarBooleanOperation::Union => Self::Union,
            PlanarBooleanOperation::Intersection => Self::Intersection,
            PlanarBooleanOperation::Difference => Self::Difference,
            PlanarBooleanOperation::Xor => Self::SymmetricDifference,
        }
    }
}

/// 对应Topo原填充规则；不自动翻转作者输入环。
#[wasm_bindgen]
#[derive(Clone, Copy)]
pub enum PlanarFillRule {
    /// 奇偶。
    EvenOdd,
    /// 非零绕数。
    NonZero,
    /// 正绕数。
    Positive,
    /// 负绕数。
    Negative,
}
impl From<PlanarFillRule> for PolygonFillRule {
    fn from(value: PlanarFillRule) -> Self {
        match value {
            PlanarFillRule::EvenOdd => Self::EvenOdd,
            PlanarFillRule::NonZero => Self::NonZero,
            PlanarFillRule::Positive => Self::Positive,
            PlanarFillRule::Negative => Self::Negative,
        }
    }
}

/// 米制布尔选项；计数须为0..=u32::MAX的有限整数，每次调用先校验后转原Topo预算。
/// 绑定用f64保留原JS number以拒绝负数/小数，数量预算不是内存/实时保证。
#[wasm_bindgen]
pub struct PlanarBooleanOptions {
    /// 绝对焊接容差m，小于它的细节不保证保真。
    pub tolerance_m: f64,
    /// 布尔操作，默认差集。
    pub operation: PlanarBooleanOperation,
    /// A的填充规则。
    pub subject_fill: PlanarFillRule,
    /// B的填充规则。
    pub clip_fill: PlanarFillRule,
    /// 两输入真实顶点总数上限。
    pub max_input_vertices: f64,
    /// 每张中间表记录上限，不是净顶点数。
    pub max_intermediate_records: f64,
    /// 内核累计工作项上限，不是毫秒/指令数。
    pub max_work: f64,
    /// 全部输出TypedArray的字节总数上限，不含内核临时内存及getter副本。
    pub max_output_bytes: f64,
}
#[wasm_bindgen]
impl PlanarBooleanOptions {
    /// 默认Topo数量预算和16MiB输出数组上限；每次调用都验证当前选项。
    #[wasm_bindgen(constructor)]
    pub fn new(tolerance_m: f64) -> Self {
        let defaults = PolygonOptions::default();
        Self {
            tolerance_m,
            operation: PlanarBooleanOperation::Difference,
            subject_fill: PlanarFillRule::EvenOdd,
            clip_fill: PlanarFillRule::EvenOdd,
            max_input_vertices: defaults.max_input_vertices as f64,
            max_intermediate_records: defaults.max_intermediate_records as f64,
            max_work: defaults.max_work as f64,
            max_output_bytes: 16. * 1024. * 1024.,
        }
    }
}
impl PlanarBooleanOptions {
    pub(super) fn owner_options(&self) -> Result<(PolygonOptions, u32), String> {
        // JS number先原样进f64，再校验；不能经u32 ABI静默截断小数/回绕负数。
        Ok((
            PolygonOptions {
                tolerance_m: self.tolerance_m,
                subject_fill: self.subject_fill.into(),
                clip_fill: self.clip_fill.into(),
                max_input_vertices: count(self.max_input_vertices)? as usize,
                max_intermediate_records: count(self.max_intermediate_records)? as usize,
                max_work: count(self.max_work)? as usize,
            },
            count(self.max_output_bytes)?,
        ))
    }
}
fn count(value: f64) -> Result<u32, String> {
    if !value.is_finite() || value.fract() != 0. || !(0. ..=u32::MAX as f64).contains(&value) {
        return Err("options: counts must be finite integers in 0..=u32::MAX".into());
    }
    Ok(value as u32)
}
