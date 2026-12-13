//! 正式偏移/笔划选项只转换原Topo/Curve合同，无第二套连接规则。
use super::super::limits::count;
use super::PlanarFillRule;
use rcmg_curve::offset::stroke::{OffsetCap, OffsetJoin, StrokeOptions};
use rcmg_topo::polygon::PolygonOptions;
use wasm_bindgen::prelude::*;
/// 外角连接，尖角超过限制沿原Owner改用Square，不静默改为Bevel。
#[wasm_bindgen]
#[derive(Clone, Copy)]
pub enum PlanarJoin {
    /// 有尖长比限制。
    Miter,
    /// 两等距边端点连线。
    Bevel,
    /// 角平分线处截角。
    Square,
    /// 按显式弦高离散。
    Round,
}
/// 开放端帽，闭线/闭材料不使用。
#[wasm_bindgen]
#[derive(Clone, Copy)]
pub enum PlanarCap {
    /// 不延长端点。
    Butt,
    /// 延长半宽。
    Square,
    /// 按弦高离散半圆。
    Round,
}
/// 偏移/笔划JS选项；数量先保留原Number再校验有限u32整数。
#[wasm_bindgen(js_name = PlanarOffsetOptions)]
pub struct PlanarOffsetOptions {
    /// 材料绝对焊接容差，m。
    pub tolerance_m: f64,
    /// 闭材料输入填充；stroke只合并生成带，不使用作者填充规则。
    pub fill_rule: PlanarFillRule,
    /// 外角连接。
    pub join: PlanarJoin,
    /// Miter尖长/半宽上限，无量纲，有限且至少1；其它join不使用。
    pub miter_limit: f64,
    /// 开放端帽。
    pub cap: PlanarCap,
    /// 圆连接/端帽最大弦高，m；不是固定分段数。
    pub arc_tolerance_m: f64,
    /// 全部作者顶点数上限，重复点仍计数。
    pub max_input_vertices: f64,
    /// 全部生成轮廓顶点上限，非净材料顶点数。
    pub max_generated_vertices: f64,
    /// 每张中间工作表记录上限。
    pub max_intermediate_records: f64,
    /// 同一Owner全阶段累计高层工作项，非指令/毫秒。
    pub max_work: f64,
    /// 最终/规范材料和全部生成来源数组的总字节上限，不含临时内存/getter副本。
    pub max_output_bytes: f64,
}
#[wasm_bindgen]
impl PlanarOffsetOptions {
    /// 原Owner默认连接/弦高与数量预算，返回数组默认16MiB。
    #[wasm_bindgen(constructor)]
    pub fn new(tolerance_m: f64) -> Self {
        let p = PolygonOptions::default();
        let s = StrokeOptions::default();
        Self {
            tolerance_m,
            fill_rule: PlanarFillRule::EvenOdd,
            join: PlanarJoin::Miter,
            miter_limit: 2.,
            cap: PlanarCap::Butt,
            arc_tolerance_m: s.arc_tolerance_m,
            max_input_vertices: p.max_input_vertices as f64,
            max_generated_vertices: s.max_generated_vertices as f64,
            max_intermediate_records: p.max_intermediate_records as f64,
            max_work: p.max_work as f64,
            max_output_bytes: 16777216.,
        }
    }
}
impl PlanarOffsetOptions {
    pub(super) fn owner_options(&self) -> Result<(PolygonOptions, StrokeOptions, u32), String> {
        let p = PolygonOptions {
            tolerance_m: self.tolerance_m,
            subject_fill: self.fill_rule.into(),
            max_input_vertices: count(self.max_input_vertices)? as usize,
            max_intermediate_records: count(self.max_intermediate_records)? as usize,
            max_work: count(self.max_work)? as usize,
            ..Default::default()
        };
        let s = StrokeOptions {
            join: match self.join {
                PlanarJoin::Miter => OffsetJoin::Miter {
                    limit: self.miter_limit,
                },
                PlanarJoin::Bevel => OffsetJoin::Bevel,
                PlanarJoin::Square => OffsetJoin::Square,
                PlanarJoin::Round => OffsetJoin::Round,
            },
            cap: match self.cap {
                PlanarCap::Butt => OffsetCap::Butt,
                PlanarCap::Square => OffsetCap::Square,
                PlanarCap::Round => OffsetCap::Round,
            },
            arc_tolerance_m: self.arc_tolerance_m,
            max_input_vertices: p.max_input_vertices,
            max_generated_vertices: count(self.max_generated_vertices)? as usize,
            max_work: p.max_work,
        };
        Ok((p, s, count(self.max_output_bytes)?))
    }
}
