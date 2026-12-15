//! 正式 JS 平面草图。约束定义、求解、诊断与局部回滚统一使用 rcmg-cad。
mod relations;
mod result;
use rcmg_cad::constraints::{
    AngleBranch, Constraint as C, ConstraintAxis, ConstraintSolver, EntityId as Id,
    GeometricEntity as E, TangentMode, solver::ConstraintSolveWorkspace,
};
use rcmg_core::XYZ;
pub use result::SketchSolveResult;
use wasm_bindgen::prelude::*;

const POINT_LIMIT: usize = 128;
const CONSTRAINT_LIMIT: usize = 512;

fn branch(clockwise: bool) -> AngleBranch {
    if clockwise {
        AngleBranch::Clockwise
    } else {
        AngleBranch::CounterClockwise
    }
}
fn error(e: impl core::fmt::Debug) -> JsValue {
    JsValue::from_str(&format!("{e:?}"))
}

/// XY 平面草图，长度 m、角度 rad。最多 128 个点、512 条约束（含自由点的 Z 锁定）。
#[wasm_bindgen]
#[derive(Default)]
pub struct ConstraintSketch {
    owner: ConstraintSolver,
    workspace: ConstraintSolveWorkspace,
    solved: bool,
}

impl ConstraintSketch {
    fn add(&mut self, c: C) -> Result<usize, JsValue> {
        let index = self.owner.constraint_count();
        if index >= CONSTRAINT_LIMIT {
            return Err(JsValue::from_str("ConstraintLimit"));
        }
        self.owner.add_constraint(c).map_err(error)?;
        self.solved = false;
        Ok(index)
    }
}

#[wasm_bindgen]
impl ConstraintSketch {
    /// 新建拥有型草图。用完须调用 free。
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    /// 独立分支，可用于尝试新增约束或保存撤销检查点。数值工作区按需重建。
    pub fn fork(&self) -> Self {
        Self {
            owner: self.owner.clone(),
            workspace: Default::default(),
            solved: self.solved,
        }
    }

    /// 添加平面点并返回稳定索引。坐标 m，固定点同时锁定三个分量。
    #[wasm_bindgen(js_name=addPoint)]
    pub fn add_point(&mut self, x_m: f32, y_m: f32, fixed: bool) -> Result<usize, JsValue> {
        if !x_m.is_finite() || !y_m.is_finite() {
            return Err(JsValue::from_str("NonFinitePoint"));
        }
        if self.owner.entity_count() >= POINT_LIMIT {
            return Err(JsValue::from_str("PointLimit"));
        }
        if !fixed && self.owner.constraint_count() >= CONSTRAINT_LIMIT {
            return Err(JsValue::from_str("ConstraintLimit"));
        }
        let id = self.owner.add_entity(E::Point(XYZ::new(x_m, y_m, 0.)));
        if fixed {
            self.owner.fix_entity(id);
        } else {
            self.add(C::LockCoordinate {
                entity: id,
                axis: ConstraintAxis::Z,
                value: 0.,
            })?;
        }
        self.solved = false;
        Ok(id.0)
    }

    /// 原索引顺序的 XY 副本，单位 m。
    #[wasm_bindgen(js_name=pointsM)]
    pub fn points_m(&self) -> Vec<f32> {
        (0..self.owner.entity_count())
            .flat_map(|i| match self.owner.get_entity(Id(i)) {
                Some(E::Point(p)) => [p.x, p.y],
                _ => unreachable!("绑定只能创建点"),
            })
            .collect()
    }

    /// 完整求解。未收敛时保留草图原始点，仍返回失败诊断。
    pub fn solve(&mut self) -> Result<SketchSolveResult, JsValue> {
        let mut candidate = self.owner.clone();
        let result = candidate.solve().map_err(error)?;
        if result.converged {
            self.owner = candidate;
            self.solved = true;
            self.workspace = Default::default();
        }
        Ok(SketchSolveResult(result))
    }

    /// 对上次求解成功的图按全局索引原子修改长度。局部回执只覆盖受影响区域。
    #[wasm_bindgen(js_name=editLengths)]
    pub fn edit_lengths(
        &mut self,
        indices: &[u32],
        values_m: &[f32],
    ) -> Result<SketchSolveResult, JsValue> {
        if !self.solved {
            return Err(JsValue::from_str("SolveRequired"));
        }
        if indices.len() != values_m.len() || indices.len() > CONSTRAINT_LIMIT {
            return Err(JsValue::from_str("InvalidLengthBatch"));
        }
        let edits = indices
            .iter()
            .zip(values_m)
            .map(|(&i, &v)| (i as usize, v))
            .collect::<Vec<_>>();
        self.owner
            .solve_length_edits(&edits, &mut self.workspace)
            .map(SketchSolveResult)
            .map_err(error)
    }
}
