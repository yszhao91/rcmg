//! 法兰实例的对称长圆槽。尺寸通过原约束求解器确定，实体保留直线和半圆的原生参数。
use crate::model::number;
use rcmg_cad::api::kernel::boolean::{ExactBrepBooleanResult, ExactFaceHistory};
use rcmg_cad::constraints::{
    Constraint as C, ConstraintAxis, ConstraintSolver, GeometricEntity as E, SolverParams,
};
use rcmg_cad::constraints::{EntityId, solver::ConstraintSolveWorkspace};
use rcmg_cad::{ExactExtrudeResult, ExtrudedEdgeProvenance};
use rcmg_cad::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion, extrude_exact_regions};
use rcmg_core::XYZ;
use rcmg_topo::CurveGeometry;
use serde_json::{Value, json};
use std::f32::consts::FRAC_PI_2;

pub(super) fn tool(input: &Value, height: f32) -> Result<(ExactExtrudeResult, Value), String> {
    // 最大半长 0.32 + 0.19 = 0.51 m，距最内侧螺栓孔边缘至少 0.06 m。
    let width = number(input, "slot_width_m", 0.12, 0.38)? as f32;
    let pitch = number(input, "slot_pitch_m", 0.24, 0.64)? as f32;
    let (half, radius, receipt) = SlotSketch::new()?.solve(width, pitch)?;
    Ok((extrude(half, radius, height)?, receipt))
}

/// 仅为长圆槽实例保存一次编辑期间的原生约束图和数值工作区，不缓存实体布尔。
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub struct SlotSketch {
    solver: ConstraintSolver,
    workspace: ConstraintSolveWorkspace,
    center: EntityId,
    top: EntityId,
    bottom: EntityId,
    drives: [usize; 2],
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
impl SlotSketch {
    /// 创建对称草图。驱动顺序由两条原生距离约束的登记顺序确定。
    #[cfg_attr(
        target_arch = "wasm32",
        wasm_bindgen::prelude::wasm_bindgen(constructor)
    )]
    pub fn new() -> Result<Self, String> {
        let mut solver = ConstraintSolver::new().with_params(SolverParams {
            tolerance: 1e-7,
            ..Default::default()
        });
        let origin = solver.add_entity(E::Point(XYZ::ZERO));
        solver.fix_entity(origin);
        let center = solver.add_entity(E::Point(XYZ::new(0.21, 0., 0.)));
        let top = solver.add_entity(E::Point(XYZ::new(0.21, 0.12, 0.)));
        let bottom = solver.add_entity(E::Point(XYZ::new(0.21, -0.12, 0.)));
        // 右侧直径的中点落在槽的水平轴线上。左侧由同一尺寸镜像构造。
        let mut drives = Vec::new();
        for constraint in [
            C::LockCoordinate {
                entity: center,
                axis: ConstraintAxis::Z,
                value: 0.,
            },
            C::LockCoordinate {
                entity: top,
                axis: ConstraintAxis::Z,
                value: 0.,
            },
            C::HorizontalPoints {
                point_a: origin,
                point_b: center,
            },
            C::Distance {
                entity_a: origin,
                entity_b: center,
                distance: 0.21,
            },
            C::MidpointPoints {
                point: center,
                start: bottom,
                end: top,
            },
            C::VerticalPoints {
                point_a: bottom,
                point_b: top,
            },
            C::Distance {
                entity_a: bottom,
                entity_b: top,
                distance: 0.24,
            },
        ] {
            if matches!(constraint, C::Distance { .. }) {
                drives.push(solver.constraint_count());
            }
            solver
                .add_constraint(constraint)
                .map_err(|e| format!("Slot constraint: {e:?}"))?;
        }
        Ok(Self {
            solver,
            workspace: ConstraintSolveWorkspace::default(),
            center,
            top,
            bottom,
            drives: drives.try_into().map_err(|_| "Slot drives unavailable")?,
        })
    }

    /// 按槽宽和两圆心距预览二维轮廓（m），不拉伸、不提交历史。
    pub fn preview(&mut self, width_m: f64, pitch_m: f64) -> Result<String, String> {
        if !(0.12..=0.38).contains(&width_m) {
            return Err("槽宽须在 0.12–0.38 m 之间".into());
        }
        if !(0.24..=0.64).contains(&pitch_m) {
            return Err("圆心距须在 0.24–0.64 m 之间".into());
        }
        let (_, _, receipt) = self.solve(width_m as f32, pitch_m as f32)?;
        Ok(receipt.to_string())
    }
}

impl SlotSketch {
    fn solve(&mut self, width: f32, pitch: f32) -> Result<(f32, f32, Value), String> {
        let [pitch_index, width_index] = self.drives;
        let report = self
            .solver
            .solve_length_edits(
                &[(pitch_index, pitch * 0.5), (width_index, width)],
                &mut self.workspace,
            )
            .map_err(|e| format!("Slot solver: {e:?}"))?;
        if !report.converged || report.dof_analysis.remaining_dof != 0 {
            return Err(format!(
                "Slot solve: {:?}, residual {}",
                report.termination, report.residual
            ));
        }
        let point = |id| match self.solver.get_entity(id) {
            Some(E::Point(p)) => Ok(*p),
            _ => Err("Slot point unavailable"),
        };
        let half = point(self.center)?.x;
        let radius = (point(self.top)?.y - point(self.bottom)?.y) * 0.5;
        if !half.is_finite()
            || !radius.is_finite()
            || (2. * half - pitch).abs() > 1e-6
            || (2. * radius - width).abs() > 1e-6
        {
            return Err("Slot solution outside positive dimension branch".into());
        }
        let receipt = json!({"width_m":radius*2.,"pitch_m":half*2.,"length_m":2.*(half+radius),
        "remaining_dof":report.dof_analysis.remaining_dof,"normalized_residual":report.residual,
        "iterations":report.iterations,"edges":["bottom","right-low","right-high","top","left-high","left-low"]});
        Ok((half, radius, receipt))
    }
}

fn extrude(half: f32, radius: f32, height: f32) -> Result<ExactExtrudeResult, String> {
    let base = XYZ::Z * -0.12;
    let right = base + XYZ::X * half;
    let left = base - XYZ::X * half;
    let offset = XYZ::Y * radius;
    let segment = |name: &str, start, end| ExactProfileEdge {
        source_name: format!("slot/{name}"),
        start,
        end,
        curve: CurveGeometry::Line { start, end },
        parameter_range: (0., 1.),
    };
    // 在两个半圆的最外点显式分边，圆柱周期接缝与侧壁边界重合，保留精确四分之一弧。
    let arc = |name: &str, center: XYZ<f32>, direction: XYZ<f32>| ExactProfileEdge {
        source_name: format!("slot/{name}"),
        start: center + direction * radius,
        end: center + XYZ::Z.cross(direction) * radius,
        curve: CurveGeometry::CircularArc {
            center,
            normal: XYZ::Z,
            reference_direction: direction,
            radius,
            start_angle: 0.,
            end_angle: FRAC_PI_2,
        },
        parameter_range: (0., FRAC_PI_2),
    };
    let region = ExactProfileRegion {
        source_name: "slot".into(),
        holes: vec![],
        outer: ExactProfileLoop {
            source_name: "slot/rim".into(),
            edges: vec![
                segment("bottom", left - offset, right - offset),
                arc("right-low", right, -XYZ::Y),
                arc("right-high", right, XYZ::X),
                segment("top", right + offset, left + offset),
                arc("left-high", left, XYZ::Y),
                arc("left-low", left, -XYZ::X),
            ],
        },
    };
    extrude_exact_regions(
        &[region],
        base,
        XYZ::X,
        XYZ::Y,
        XYZ::Z * (height + 0.24),
        1e-6,
    )
    .map_err(String::from)
}

/// 从草图名称经本轮拉伸侧面追到布尔结果面。后续螺栓只追加到工具体，不改变槽面索引。
pub(super) fn references(
    blank: &rcmg_topo::BRepTopology,
    tools: &rcmg_topo::BRepTopology,
    edges: &[ExtrudedEdgeProvenance],
    result: &ExactBrepBooleanResult,
) -> Result<Value, String> {
    // 一次性追踪两侧命名来源，按本轮面源表预算限定展开量。
    let limit = 8192;
    let target = ExactFaceHistory::bind(blank, [], limit).map_err(|e| format!("{e:?}"))?;
    let tool = ExactFaceHistory::bind(
        tools,
        edges.iter().map(|e| (e.source_name.as_str(), e.side_face)),
        limit,
    )
    .map_err(|e| format!("{e:?}"))?;
    let history = result
        .trace_faces(&target, &tool, limit)
        .map_err(|e| format!("Face history: {e:?}"))?;
    let mut names = serde_json::Map::new();
    for edge in edges {
        let faces = history
            .resolve(&edge.source_name.as_str())
            .ok_or("Unknown slot edge")?
            .iter()
            .map(|id| id.0)
            .collect::<Vec<_>>();
        names.insert(
            edge.source_name.clone(),
            json!({
                "tool_face":edge.side_face.0,
                "status":match faces.len(){0=>"removed",1=>"unique",_=>"split"},
                "result_faces":faces
            }),
        );
    }
    Ok(Value::Object(names))
}
