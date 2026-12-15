//! 正式 JS 平面草图。约束定义、求解、诊断与局部回滚统一使用 rcmg-cad。
mod curve_entities;
mod curve_relations;
mod entities;
mod point_relations;
mod primitives;
mod relations;
mod result;
mod shape;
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

/// 几何草图，长度 m、角度 rad。最多 128 个点、256 个实体、768 个标量及 512 条约束。
#[wasm_bindgen]
#[derive(Default)]
pub struct ConstraintSketch {
    owner: ConstraintSolver,
    workspace: ConstraintSolveWorkspace,
    solved: bool,
    points: Vec<u32>,
    variables: usize,
    shape_columns: usize,
}

impl ConstraintSketch {
    fn add(&mut self, c: C) -> Result<usize, JsValue> {
        let index = self.owner.constraint_count();
        if index >= CONSTRAINT_LIMIT {
            return Err(JsValue::from_str("ConstraintLimit"));
        }
        // 相同极点被多个关系引用时只占一列。失败不改变已有草图的预算。
        let extra = if matches!(c, C::CurveWeight { .. } | C::NormalAxis { .. }) {
            self.owner.shape_columns_with(Some(&c))
        } else {
            self.shape_columns
        };
        if self.variables + extra > 768 {
            return Err(error("EntityLimit"));
        }
        self.owner.add_constraint(c).map_err(error)?;
        self.shape_columns = extra;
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
            points: self.points.clone(),
            variables: self.variables,
            shape_columns: self.shape_columns,
        }
    }

    /// 添加平面点并返回稳定索引。坐标 m，固定点同时锁定三个分量。
    #[wasm_bindgen(js_name=addPoint)]
    pub fn add_point(&mut self, x_m: f32, y_m: f32, fixed: bool) -> Result<usize, JsValue> {
        if !x_m.is_finite() || !y_m.is_finite() {
            return Err(JsValue::from_str("NonFinitePoint"));
        }
        if !fixed && self.owner.constraint_count() >= CONSTRAINT_LIMIT {
            return Err(JsValue::from_str("ConstraintLimit"));
        }
        let id = self.insert(E::Point(XYZ::new(x_m, y_m, 0.)), fixed)?;
        if !fixed {
            self.add(C::LockCoordinate {
                entity: Id(id),
                axis: ConstraintAxis::Z,
                value: 0.,
            })?;
        }
        Ok(id)
    }

    /// 所有点按 pointIds 顺序的 XY 副本，单位 m。三维点的 Z 可从 entityState 读取。
    #[wasm_bindgen(js_name=pointsM)]
    pub fn points_m(&self) -> Vec<f32> {
        self.points
            .iter()
            .flat_map(|&i| match self.owner.get_entity(Id(i as usize)) {
                Some(E::Point(p)) => [p.x, p.y],
                _ => unreachable!("点索引必须引用点"),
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
