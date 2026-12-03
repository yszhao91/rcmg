//! Line/Plane限定域的代数一致性：两个端点即可确证整条仿射曲线对应。
use super::super::DirectBodySourceError as Error;
use alloc::collections::BTreeSet;
use rcmg_topo::{
    BRepTopology, CurveGeometry, ExactParameterFaceDomain, PCurveDomainOptions, SurfaceGeometry,
    evaluate_curve,
};

pub(super) fn line_plane(topology: &BRepTopology, tolerance: f32) -> Result<(), Error> {
    for edge in &topology.edges {
        if edge.degenerate {
            return Err(Error::UnsupportedGeometry("Line来源不接受退化边"));
        }
        let CurveGeometry::Line { start, end } = edge.curve else {
            return Err(Error::UnsupportedGeometry("边不是Line"));
        };
        let first = evaluate_curve(&edge.curve, edge.parameter_range.0);
        let last = evaluate_curve(&edge.curve, edge.parameter_range.1);
        // 仅拒实际零支撑/零轨迹；不用长度容差或平方范数误删极短线及Z向线。
        if start == end
            || first == last
            || topology.vertices[edge.start_vertex.0].point
                == topology.vertices[edge.end_vertex.0].point
        {
            return Err(Error::InvalidTopology("非退化Line边不能具有零支撑或零轨迹"));
        }
        for (parameter, vertex) in [
            (edge.parameter_range.0, edge.start_vertex),
            (edge.parameter_range.1, edge.end_vertex),
        ] {
            close(
                evaluate_curve(&edge.curve, parameter),
                topology.vertices[vertex.0].point,
                tolerance,
            )?;
        }
    }
    for pcurve in &topology.pcurves {
        let SurfaceGeometry::Plane(plane) = topology.faces[pcurve.face_id.0].surface else {
            return Err(Error::UnsupportedGeometry("来源不是Plane"));
        };
        for parameter in [pcurve.parameter_range.0, pcurve.parameter_range.1] {
            let uv = pcurve
                .curve
                .evaluate(parameter)
                .map_err(|_| Error::InvalidTopology("参数曲线求值失败"))?;
            close(
                plane.evaluate(uv[0], uv[1]),
                evaluate_curve(&topology.edges[pcurve.edge_id.0].curve, parameter),
                tolerance,
            )?;
        }
    }
    for face in &topology.faces {
        let SurfaceGeometry::Plane(plane) = face.surface else {
            return Err(Error::UnsupportedGeometry("来源不是Plane"));
        };
        let parameter_tolerance =
            crate::exact_planar_pcurve::PlanarCoordinates::try_new(plane, tolerance)
                .map_err(Error::PlanarCoordinates)?
                .parameter_tolerance()
                .map_err(Error::PlanarCoordinates)?;
        let options = PCurveDomainOptions {
            tolerance: parameter_tolerance,
            max_depth: 12,
        };
        let domain = ExactParameterFaceDomain::from_topology(topology, face.id)
            .map_err(|_| Error::InvalidTopology("参数环不闭合"))?;
        // 使用原面域的线段相交查询拒绝自交，不复制方向谓词/线段求交算法。
        for ring in core::iter::once(&domain.outer).chain(domain.holes.iter()) {
            let points = ring
                .tessellate(options)
                .map_err(|_| Error::InvalidTopology("参数环不闭合"))?;
            let mut seen = BTreeSet::new();
            if points
                .iter()
                .any(|point| !seen.insert(point.map(|v| if v == 0.0 { 0 } else { v.to_bits() })))
            {
                return Err(Error::InvalidTopology("参数环重复非相邻顶点"));
            }
            let boundary = rcmg_topo::ExactParameterFaceDomain {
                outer: ring.clone(),
                holes: alloc::vec![],
            }
            .tessellate(options)
            .map_err(|_| Error::InvalidTopology("参数环无效"))?;
            for index in 0..points.len() {
                let start = points[index];
                let end = points[(index + 1) % points.len()];
                let length = libm::hypotf(end[0] - start[0], end[1] - start[1]);
                let endpoint_band = (parameter_tolerance / length).min(0.25);
                if boundary
                    .segment_crossings(start, end, 0.0)
                    .iter()
                    .any(|t| *t > endpoint_band && *t < 1.0 - endpoint_band)
                {
                    return Err(Error::InvalidTopology("参数环发生自交"));
                }
            }
        }
    }
    Ok(())
}

fn close(
    first: rcmg_core::XYZ<f32>,
    second: rcmg_core::XYZ<f32>,
    tolerance: f32,
) -> Result<(), Error> {
    let delta = first - second;
    let distance = libm::hypotf(libm::hypotf(delta.x, delta.y), delta.z);
    if !distance.is_finite() || distance > tolerance {
        Err(Error::InvalidTopology(
            "拓扑顶点、支撑曲线或p-curve/曲面不一致",
        ))
    } else {
        Ok(())
    }
}
