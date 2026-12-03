use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::ExactBRepCounts;
use crate::{
    BRepPCurve, BRepTopology, CurveGeometry, EdgeId, ExactBRepValidationOptions,
    ExactBRepValidationReport, ExactTopologyEntity, FaceId, FaceOrientation, LoopId, OrientedEdge,
    ShellId, SurfaceGeometry, VertexId, validate_exact_brep,
};

/// UI、CLI、AI 和历史回放共享的精确 B-Rep 结构命令。
#[derive(Debug, Clone)]
pub enum ExactBRepCommand {
    /// 追加顶点。
    AddVertex {
        /// 预期追加身份。
        expected: VertexId,
        /// 三维坐标。
        point: XYZ<f32>,
        /// 顶点容差。
        tolerance: f32,
    },
    /// 追加解析边。
    AddEdge {
        /// 预期追加身份。
        expected: EdgeId,
        /// 起点。
        start: VertexId,
        /// 终点。
        end: VertexId,
        /// 精确曲线。
        curve: CurveGeometry,
        /// 原生参数域。
        parameter_range: (f32, f32),
        /// 是否为退化边。
        degenerate: bool,
    },
    /// 追加边界环。
    AddLoop {
        /// 预期追加身份。
        expected: LoopId,
        /// 是否为外环。
        is_outer: bool,
        /// 有序有向边。
        edges: Vec<OrientedEdge>,
    },
    /// 追加修剪面。
    AddFace {
        /// 预期追加身份。
        expected: FaceId,
        /// 精确曲面。
        surface: SurfaceGeometry,
        /// 外环。
        outer_loop: LoopId,
        /// 孔环。
        inner_loops: Vec<LoopId>,
        /// 面方向。
        orientation: FaceOrientation,
    },
    /// 追加壳体。
    AddShell {
        /// 预期追加身份。
        expected: ShellId,
        /// 闭合声明。
        closed: bool,
        /// 壳体面集合。
        faces: Vec<FaceId>,
    },
    /// 追加实体。
    AddSolid {
        /// 预期实体索引。
        expected: usize,
        /// 外壳。
        outer_shell: ShellId,
        /// 空腔内壳。
        inner_shells: Vec<ShellId>,
    },
    /// 追加面边 p-curve。
    AddPCurve {
        /// 预期关联索引。
        expected: usize,
        /// 面边参数曲线。
        pcurve: BRepPCurve,
    },
    /// 替换顶点几何和容差。
    SetVertex {
        /// 顶点身份。
        id: VertexId,
        /// 新坐标。
        point: XYZ<f32>,
        /// 新容差。
        tolerance: f32,
    },
    /// 替换边的完整几何和端点。
    SetEdge {
        /// 边身份。
        id: EdgeId,
        /// 新起点。
        start: VertexId,
        /// 新终点。
        end: VertexId,
        /// 新曲线。
        curve: CurveGeometry,
        /// 新参数域。
        parameter_range: (f32, f32),
        /// 新退化标记。
        degenerate: bool,
    },
    /// 替换环的全部有向边和角色。
    SetLoop {
        /// 环身份。
        id: LoopId,
        /// 新角色。
        is_outer: bool,
        /// 新有向边序列。
        edges: Vec<OrientedEdge>,
    },
    /// 替换面的曲面、边界和方向。
    SetFace {
        /// 面身份。
        id: FaceId,
        /// 新曲面。
        surface: SurfaceGeometry,
        /// 新外环。
        outer_loop: LoopId,
        /// 新孔环。
        inner_loops: Vec<LoopId>,
        /// 新方向。
        orientation: FaceOrientation,
    },
    /// 替换壳体的面集合和 closed 声明。
    SetShell {
        /// 壳体身份。
        id: ShellId,
        /// 新闭合声明。
        closed: bool,
        /// 新面集合。
        faces: Vec<FaceId>,
    },
}

/// 单条精确 B-Rep 命令错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactBRepCommandError {
    /// 实际追加身份与命令预期不一致。
    UnexpectedIdentity {
        /// 命令预期身份。
        expected: ExactTopologyEntity,
        /// 实际追加身份。
        actual: ExactTopologyEntity,
    },
    /// 被编辑元素不存在。
    MissingEntity(ExactTopologyEntity),
}

/// 原子命令批次错误。
#[derive(Debug, Clone)]
pub enum ExactBRepCommandBatchError {
    /// 单条命令未通过稳定身份前置条件。
    Command {
        /// 从零开始的命令位置。
        index: usize,
        /// 局部失败原因。
        source: ExactBRepCommandError,
    },
    /// 完整批次未通过专业拓扑验证。
    InvalidTopology(ExactBRepValidationReport),
}

/// 成功命令批次报告。
#[derive(Debug, Clone)]
pub struct ExactBRepCommandBatchReport {
    /// 应用命令数量。
    pub applied_commands: usize,
    /// 修改前元素数量。
    pub before: ExactBRepCounts,
    /// 修改后元素数量。
    pub after: ExactBRepCounts,
    /// 最终验证报告。
    pub validation: ExactBRepValidationReport,
}

/// 在隔离副本执行命令，并在完整验证后原子提交。
pub fn apply_exact_brep_commands(
    target: &mut BRepTopology,
    commands: impl IntoIterator<Item = ExactBRepCommand>,
    options: ExactBRepValidationOptions,
) -> Result<ExactBRepCommandBatchReport, ExactBRepCommandBatchError> {
    let before = ExactBRepCounts::from_topology(target);
    let mut working = target.clone();
    let mut applied_commands = 0;
    for (index, command) in commands.into_iter().enumerate() {
        apply_command(&mut working, command)
            .map_err(|source| ExactBRepCommandBatchError::Command { index, source })?;
        applied_commands += 1;
    }
    let validation = validate_exact_brep(&working, options);
    if !validation.is_valid() {
        return Err(ExactBRepCommandBatchError::InvalidTopology(validation));
    }
    let after = ExactBRepCounts::from_topology(&working);
    *target = working;
    Ok(ExactBRepCommandBatchReport {
        applied_commands,
        before,
        after,
        validation,
    })
}

fn apply_command(
    topology: &mut BRepTopology,
    command: ExactBRepCommand,
) -> Result<(), ExactBRepCommandError> {
    match command {
        ExactBRepCommand::AddVertex {
            expected,
            point,
            tolerance,
        } => {
            let actual = topology.add_vertex(point);
            expect(EntityPair::vertex(expected, actual))?;
            topology
                .get_vertex_mut(actual)
                .expect("新顶点存在")
                .tolerance = tolerance;
        }
        ExactBRepCommand::AddEdge {
            expected,
            start,
            end,
            curve,
            parameter_range,
            degenerate,
        } => {
            let actual = topology.add_edge(start, end, curve, parameter_range);
            expect(EntityPair::edge(expected, actual))?;
            topology.get_edge_mut(actual).expect("新边存在").degenerate = degenerate;
        }
        ExactBRepCommand::AddLoop {
            expected,
            is_outer,
            edges,
        } => {
            let actual = topology.add_loop(is_outer);
            expect(EntityPair::loop_item(expected, actual))?;
            topology.get_loop_mut(actual).expect("新环存在").edges = edges;
        }
        ExactBRepCommand::AddFace {
            expected,
            surface,
            outer_loop,
            inner_loops,
            orientation,
        } => {
            let actual = topology.add_face(surface, outer_loop);
            expect(EntityPair::face(expected, actual))?;
            let face = topology.get_face_mut(actual).expect("新面存在");
            face.inner_loops = inner_loops;
            face.orientation = orientation;
        }
        ExactBRepCommand::AddShell {
            expected,
            closed,
            faces,
        } => {
            let actual = topology.add_shell(closed);
            expect(EntityPair::shell(expected, actual))?;
            topology.get_shell_mut(actual).expect("新壳存在").faces = faces;
        }
        ExactBRepCommand::AddSolid {
            expected,
            outer_shell,
            inner_shells,
        } => {
            let actual = topology.add_solid(outer_shell);
            expect(EntityPair::solid(expected, actual))?;
            topology
                .get_solid_mut(actual)
                .expect("新实体存在")
                .inner_shells = inner_shells;
        }
        ExactBRepCommand::AddPCurve { expected, pcurve } => {
            let actual = topology.add_pcurve(pcurve);
            expect(EntityPair::pcurve(expected, actual))?;
        }
        ExactBRepCommand::SetVertex {
            id,
            point,
            tolerance,
        } => {
            let vertex = topology
                .get_vertex_mut(id)
                .ok_or(missing(ExactTopologyEntity::Vertex(id)))?;
            vertex.point = point;
            vertex.tolerance = tolerance;
        }
        ExactBRepCommand::SetEdge {
            id,
            start,
            end,
            curve,
            parameter_range,
            degenerate,
        } => {
            let edge = topology
                .get_edge_mut(id)
                .ok_or(missing(ExactTopologyEntity::Edge(id)))?;
            edge.start_vertex = start;
            edge.end_vertex = end;
            edge.curve = curve;
            edge.parameter_range = parameter_range;
            edge.degenerate = degenerate;
        }
        ExactBRepCommand::SetLoop {
            id,
            is_outer,
            edges,
        } => {
            let loop_item = topology
                .get_loop_mut(id)
                .ok_or(missing(ExactTopologyEntity::Loop(id)))?;
            loop_item.is_outer = is_outer;
            loop_item.edges = edges;
        }
        ExactBRepCommand::SetFace {
            id,
            surface,
            outer_loop,
            inner_loops,
            orientation,
        } => {
            let face = topology
                .get_face_mut(id)
                .ok_or(missing(ExactTopologyEntity::Face(id)))?;
            face.surface = surface;
            face.outer_loop = outer_loop;
            face.inner_loops = inner_loops;
            face.orientation = orientation;
        }
        ExactBRepCommand::SetShell { id, closed, faces } => {
            let shell = topology
                .get_shell_mut(id)
                .ok_or(missing(ExactTopologyEntity::Shell(id)))?;
            shell.closed = closed;
            shell.faces = faces;
        }
    }
    Ok(())
}

struct EntityPair {
    expected: ExactTopologyEntity,
    actual: ExactTopologyEntity,
}

impl EntityPair {
    fn vertex(expected: VertexId, actual: VertexId) -> Self {
        Self {
            expected: ExactTopologyEntity::Vertex(expected),
            actual: ExactTopologyEntity::Vertex(actual),
        }
    }
    fn edge(expected: EdgeId, actual: EdgeId) -> Self {
        Self {
            expected: ExactTopologyEntity::Edge(expected),
            actual: ExactTopologyEntity::Edge(actual),
        }
    }
    fn loop_item(expected: LoopId, actual: LoopId) -> Self {
        Self {
            expected: ExactTopologyEntity::Loop(expected),
            actual: ExactTopologyEntity::Loop(actual),
        }
    }
    fn face(expected: FaceId, actual: FaceId) -> Self {
        Self {
            expected: ExactTopologyEntity::Face(expected),
            actual: ExactTopologyEntity::Face(actual),
        }
    }
    fn shell(expected: ShellId, actual: ShellId) -> Self {
        Self {
            expected: ExactTopologyEntity::Shell(expected),
            actual: ExactTopologyEntity::Shell(actual),
        }
    }
    fn solid(expected: usize, actual: usize) -> Self {
        Self {
            expected: ExactTopologyEntity::Solid(expected),
            actual: ExactTopologyEntity::Solid(actual),
        }
    }
    fn pcurve(expected: usize, actual: usize) -> Self {
        Self {
            expected: ExactTopologyEntity::PCurve(expected),
            actual: ExactTopologyEntity::PCurve(actual),
        }
    }
}

fn expect(pair: EntityPair) -> Result<(), ExactBRepCommandError> {
    if pair.expected != pair.actual {
        return Err(ExactBRepCommandError::UnexpectedIdentity {
            expected: pair.expected,
            actual: pair.actual,
        });
    }
    Ok(())
}

fn missing(entity: ExactTopologyEntity) -> ExactBRepCommandError {
    ExactBRepCommandError::MissingEntity(entity)
}
