//! 仅映射求解器的原始回执，不重新判定可行性或秩。
use rcmg_cad::constraints::SolveResult;
use wasm_bindgen::prelude::*;

/// 独立拥有候选诊断，free 后不得继续使用。
#[wasm_bindgen]
pub struct SketchSolveResult(pub(super) SolveResult);
#[wasm_bindgen]
impl SketchSolveResult {
    /// 所有参与区域是否都已收敛。
    #[wasm_bindgen(getter)]
    pub fn converged(&self) -> bool {
        self.0.converged
    }
    /// 无量纲总残差。
    #[wasm_bindgen(getter)]
    pub fn residual(&self) -> f32 {
        self.0.residual
    }
    /// 剩余自由度。
    #[wasm_bindgen(getter,js_name=remainingDof)]
    pub fn remaining_dof(&self) -> usize {
        self.0.dof_analysis.remaining_dof
    }
    /// 超出数值秩的方程数。
    #[wasm_bindgen(getter,js_name=redundantEquations)]
    pub fn redundant_equations(&self) -> usize {
        self.0.dof_analysis.redundant_equations
    }
    /// 实际参与求解的区域数。
    #[wasm_bindgen(getter,js_name=regionCount)]
    pub fn region_count(&self) -> usize {
        self.0.region_count
    }
    /// 全局约束索引、区域索引、方程数、无量纲残差的四元组。
    pub fn diagnostics(&self) -> Vec<f64> {
        self.0
            .constraint_residuals
            .iter()
            .flat_map(|r| {
                [
                    r.constraint_index as f64,
                    r.region_id as f64,
                    r.equations as f64,
                    f64::from(r.residual),
                ]
            })
            .collect()
    }
    /// 参与的稳定实体索引和区域索引二元组。
    #[wasm_bindgen(js_name=pointRegions)]
    pub fn point_regions(&self) -> Vec<u32> {
        self.0
            .region_diagnostics
            .iter()
            .flat_map(|r| {
                r.entity_ids
                    .iter()
                    .map(|p| [p.0 as u32, r.region_id as u32])
            })
            .flatten()
            .collect()
    }
}
