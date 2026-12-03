//! 四边 NURBS 边界面到单面开放壳 B-Rep 的精确构造。

extern crate alloc;

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt;

use rcmg_curve::NurbsCurve;
use rcmg_surface::{NurbsSurface, evaluate_nurbs_surface_jet};
use rcmg_topo::{
    BRepPCurve, BRepTopology, CurveGeometry, EdgeId, FaceId, OrientedEdge, ParametricCurve2D,
    ShellId, SurfaceGeometry,
};

/// 边界面构造产生的稳定拓扑元素。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactBoundarySurfaceElement {
    /// 下、右、上、左之一的边。
    Edge(EdgeId),
    /// NURBS 曲面面片。
    Face(FaceId),
    /// 单面开放壳。
    Shell(ShellId),
}

/// 边界面拓扑来源记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactBoundarySurfaceProvenance {
    /// 稳定来源名称。
    pub source_name: String,
    /// 元素在曲面特征中的角色。
    pub role: String,
    /// 对应拓扑元素。
    pub element: ExactBoundarySurfaceElement,
}

/// 单面开放壳及其主要拓扑引用。
#[derive(Debug, Clone)]
pub struct ExactBoundarySurfaceBRep {
    /// 完整开放壳拓扑，不包含实体。
    pub topology: BRepTopology,
    /// NURBS 面 ID。
    pub face: FaceId,
    /// 开放壳 ID。
    pub shell: ShellId,
    /// 下、右、上、左四条边 ID。
    pub boundary_edges: [EdgeId; 4],
    /// 稳定来源记录。
    pub provenance: Vec<ExactBoundarySurfaceProvenance>,
}

/// 边界面 B-Rep 构造错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactBoundarySurfaceBRepError {
    /// 稳定来源前缀为空。
    MissingSource,
    /// NURBS 曲面布局、参数域或角点无效。
    InvalidSurface,
    /// 构造后的拓扑引用或 p-curve 不一致。
    InvalidTopology,
}

impl fmt::Display for ExactBoundarySurfaceBRepError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::MissingSource => "边界面稳定来源前缀为空",
            Self::InvalidSurface => "边界面 NURBS 曲面布局或参数域无效",
            Self::InvalidTopology => "边界面开放壳拓扑或 p-curve 无效",
        })
    }
}

impl std::error::Error for ExactBoundarySurfaceBRepError {}

/// 将一张四边 NURBS 曲面构造成带完整 p-curve 的开放壳。
pub fn build_exact_boundary_surface_brep(
    source_prefix: &str,
    surface: &NurbsSurface,
) -> Result<ExactBoundarySurfaceBRep, ExactBoundarySurfaceBRepError> {
    if source_prefix.trim().is_empty() {
        return Err(ExactBoundarySurfaceBRepError::MissingSource);
    }
    let u_count = surface.control_points.len();
    let v_count = surface.control_points.first().map(Vec::len).unwrap_or(0);
    if u_count < 2
        || v_count < 2
        || u_count <= surface.u_degree
        || v_count <= surface.v_degree
        || surface
            .control_points
            .iter()
            .any(|row| row.len() != v_count)
        || surface.weights.len() != u_count
        || surface.weights.iter().any(|row| row.len() != v_count)
        || surface.u_knots.len() != u_count + surface.u_degree + 1
        || surface.v_knots.len() != v_count + surface.v_degree + 1
    {
        return Err(ExactBoundarySurfaceBRepError::InvalidSurface);
    }
    if evaluate_nurbs_surface_jet(
        surface,
        surface.u_knots[surface.u_degree],
        surface.v_knots[surface.v_degree],
    )
    .is_err()
    {
        return Err(ExactBoundarySurfaceBRepError::InvalidSurface);
    }
    let u_range = (surface.u_knots[surface.u_degree], surface.u_knots[u_count]);
    let v_range = (surface.v_knots[surface.v_degree], surface.v_knots[v_count]);
    let points = [
        surface.evaluate(u_range.0, v_range.0),
        surface.evaluate(u_range.1, v_range.0),
        surface.evaluate(u_range.1, v_range.1),
        surface.evaluate(u_range.0, v_range.1),
    ];
    let mut topology = BRepTopology::new();
    let vertices = points.map(|point| topology.add_vertex(point));
    let curves = boundary_curves(surface);
    let bottom = topology.add_edge(
        vertices[0],
        vertices[1],
        CurveGeometry::Nurbs(curves[0].clone()),
        u_range,
    );
    let right = topology.add_edge(
        vertices[1],
        vertices[2],
        CurveGeometry::Nurbs(curves[1].clone()),
        v_range,
    );
    let top = topology.add_edge(
        vertices[3],
        vertices[2],
        CurveGeometry::Nurbs(curves[2].clone()),
        u_range,
    );
    let left = topology.add_edge(
        vertices[0],
        vertices[3],
        CurveGeometry::Nurbs(curves[3].clone()),
        v_range,
    );
    let edges = [bottom, right, top, left];
    let loop_id = topology.add_loop(true);
    topology.loops[loop_id.0].edges.extend([
        OrientedEdge::forward(bottom),
        OrientedEdge::forward(right),
        OrientedEdge::reversed(top),
        OrientedEdge::reversed(left),
    ]);
    let face = topology.add_face(SurfaceGeometry::Nurbs(surface.clone()), loop_id);
    let pcurves = [
        ParametricCurve2D::Line {
            origin: [0.0, v_range.0],
            direction: [1.0, 0.0],
        },
        ParametricCurve2D::Line {
            origin: [u_range.1, 0.0],
            direction: [0.0, 1.0],
        },
        ParametricCurve2D::Line {
            origin: [0.0, v_range.1],
            direction: [1.0, 0.0],
        },
        ParametricCurve2D::Line {
            origin: [u_range.0, 0.0],
            direction: [0.0, 1.0],
        },
    ];
    for (edge_index, ((edge_id, curve), parameter_range)) in edges
        .into_iter()
        .zip(pcurves)
        .zip([u_range, v_range, u_range, v_range])
        .enumerate()
    {
        topology.add_pcurve(BRepPCurve {
            face_id: face,
            loop_id,
            edge_index,
            edge_id,
            curve,
            parameter_range,
        });
    }
    let shell = topology.add_shell(false);
    topology.shells[shell.0].add_face(face);
    topology
        .validate()
        .map_err(|_| ExactBoundarySurfaceBRepError::InvalidTopology)?;
    let mut provenance = edges
        .iter()
        .enumerate()
        .map(|(index, edge)| ExactBoundarySurfaceProvenance {
            source_name: format!("{source_prefix}/edge/{index}"),
            role: [
                "boundary_bottom",
                "boundary_right",
                "boundary_top",
                "boundary_left",
            ][index]
                .to_string(),
            element: ExactBoundarySurfaceElement::Edge(*edge),
        })
        .collect::<Vec<_>>();
    provenance.push(ExactBoundarySurfaceProvenance {
        source_name: format!("{source_prefix}/face"),
        role: "boundary_surface".to_string(),
        element: ExactBoundarySurfaceElement::Face(face),
    });
    provenance.push(ExactBoundarySurfaceProvenance {
        source_name: format!("{source_prefix}/shell"),
        role: "open_surface_shell".to_string(),
        element: ExactBoundarySurfaceElement::Shell(shell),
    });
    Ok(ExactBoundarySurfaceBRep {
        topology,
        face,
        shell,
        boundary_edges: edges,
        provenance,
    })
}

fn boundary_curves(surface: &NurbsSurface) -> [NurbsCurve<f32>; 4] {
    let u_count = surface.control_points.len();
    let v_count = surface.control_points[0].len();
    let bottom_points = (0..u_count).map(|u| surface.control_points[u][0]).collect();
    let bottom_weights = (0..u_count).map(|u| surface.weights[u][0]).collect();
    let top_points = (0..u_count)
        .map(|u| surface.control_points[u][v_count - 1])
        .collect();
    let top_weights = (0..u_count)
        .map(|u| surface.weights[u][v_count - 1])
        .collect();
    let right_points = surface.control_points[u_count - 1].clone();
    let right_weights = surface.weights[u_count - 1].clone();
    let left_points = surface.control_points[0].clone();
    let left_weights = surface.weights[0].clone();
    [
        NurbsCurve::new(
            bottom_points,
            bottom_weights,
            surface.u_knots.clone(),
            surface.u_degree,
        ),
        NurbsCurve::new(
            right_points,
            right_weights,
            surface.v_knots.clone(),
            surface.v_degree,
        ),
        NurbsCurve::new(
            top_points,
            top_weights,
            surface.u_knots.clone(),
            surface.u_degree,
        ),
        NurbsCurve::new(
            left_points,
            left_weights,
            surface.v_knots.clone(),
            surface.v_degree,
        ),
    ]
}
