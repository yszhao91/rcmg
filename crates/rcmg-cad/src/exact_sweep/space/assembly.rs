//! 逐站复用截面边。固定的内轨和轴点没有零长轨道或重复的内封口。
use super::profile::Section;
use super::*;
use rcmg_surface::PlaneSurface;
use rcmg_topo::FaceOrientation;

struct Station {
    vertices: Vec<VertexId>,
    edges: Vec<EdgeId>,
}

pub(super) fn build(
    r: &ExactPolylineSweepRequest<'_>,
    section: &Section,
    pieces: &[plan::Piece],
) -> ResultOf<ExactSweepResult> {
    let mut top = BRepTopology::new();
    let mut provenance = Vec::new();
    let mut faces = Vec::new();
    let vertices = pieces[0]
        .from
        .iter()
        .map(|p| Ok(top.add_vertex(narrow(*p, r.tolerance_m)?)))
        .collect::<ResultOf<Vec<_>>>()?;
    let edges = section
        .next
        .iter()
        .enumerate()
        .map(|(i, &j)| line(&mut top, vertices[i], vertices[j]))
        .collect::<ResultOf<Vec<_>>>()?;
    let mut station = Station { vertices, edges };
    let path = r.path_source;
    let tol = r.tolerance_m as f32;
    let first = cap(&mut top, &station, section, true, tol)?;
    faces.push(first);
    provenance.push(source(
        path,
        "section_start_face",
        SweptElement::Face(first),
    ));
    for part in pieces {
        let tag = if part.corner { "corner" } else { "segment" };
        let id = format!("{path}/{tag}/{}", part.index);
        let mut next = Station {
            vertices: Vec::new(),
            edges: Vec::new(),
        };
        let mut rails = Vec::new();
        for (i, &a) in station.vertices.iter().enumerate() {
            if part.from[i] == part.to[i] {
                next.vertices.push(a);
                rails.push(None);
                continue;
            }
            let p = narrow(part.to[i], r.tolerance_m)?;
            let b = top.add_vertex(p);
            let edge = if let Some(orbit) = part.orbit {
                arc(&mut top, a, b, orbit, tol)?
            } else {
                line(&mut top, a, b)?
            };
            next.vertices.push(b);
            rails.push(Some(edge));
            provenance.push(source(
                &format!("{id}/vertex/{i}"),
                "sweep_rail",
                SweptElement::Edge(edge),
            ));
        }
        for (i, &j) in section.next.iter().enumerate() {
            let edge = station.edges[i];
            if rails[i].is_none() && rails[j].is_none() {
                next.edges.push(edge);
                continue;
            }
            let end = line(&mut top, next.vertices[i], next.vertices[j])?;
            next.edges.push(end);
            let face = patch::create(&mut top, edge, end, [rails[i], rails[j]], part.orbit, tol)?;
            faces.push(face);
            provenance.push(source(
                &format!("{id}/edge/{i}"),
                "swept_face",
                SweptElement::Face(face),
            ));
        }
        station = next;
    }
    let last = cap(&mut top, &station, section, false, tol)?;
    faces.push(last);
    provenance.push(source(path, "section_end_face", SweptElement::Face(last)));
    let shell = top.add_shell(true);
    for f in faces {
        top.shells[shell.0].add_face(f);
    }
    let solid = top.add_solid(shell);
    provenance.push(source(path, "result_shell", SweptElement::Shell(shell)));
    provenance.push(source(path, "result_solid", SweptElement::Solid(solid)));
    for vertex in &mut top.vertices {
        vertex.tolerance = tol;
    }
    top.validate().map_err(|_| "空间转角拓扑无效")?;
    Ok(ExactSweepResult {
        topology: top,
        provenance,
    })
}

fn line(top: &mut BRepTopology, a: VertexId, b: VertexId) -> ResultOf<EdgeId> {
    let (start, end) = (top.vertices[a.0].point, top.vertices[b.0].point);
    if start == end {
        return Err("直边在 B-Rep 精度下退化");
    }
    Ok(top.add_edge(a, b, CurveGeometry::Line { start, end }, (0., 1.)))
}
fn arc(
    top: &mut BRepTopology,
    a: VertexId,
    b: VertexId,
    o: plan::Orbit,
    tol: f32,
) -> ResultOf<EdgeId> {
    let start = top.vertices[a.0].point;
    let normal = narrow(o.axis, 1e-6)?.normalize();
    let origin = narrow(o.origin, tol.into())?;
    let center = origin + normal * (start - origin).dot(normal);
    let arm = start - center;
    let radius = arm.length();
    if radius <= tol || !radius.is_finite() {
        return Err("圆弧轨道半径小于精度");
    }
    let angle = o.angle as f32;
    let arc = CurveGeometry::CircularArc {
        center,
        normal,
        reference_direction: arm / radius,
        radius,
        start_angle: 0.,
        end_angle: angle,
    };
    if (rcmg_topo::evaluate_curve(&arc, angle) - top.vertices[b.0].point).length() > tol {
        return Err("圆弧终点超出 B-Rep 精度");
    }
    Ok(top.add_edge(a, b, arc, (0., angle)))
}
fn cap(
    top: &mut BRepTopology,
    station: &Station,
    section: &Section,
    first: bool,
    tol: f32,
) -> ResultOf<FaceId> {
    let mut loops = Vec::new();
    for (k, range) in section.rings.iter().enumerate() {
        let ring = top.add_loop(k == 0);
        for i in range.clone() {
            top.loops[ring.0].add_edge(OrientedEdge::forward(station.edges[i]));
        }
        loops.push(ring);
    }
    let point = |i: usize| top.vertices[station.vertices[i].0].point;
    let origin = point(0);
    let u = (point(1) - origin).normalize();
    // 外环允许凹角和共线分割点，以有向面积向量决定平面法向。
    let n = section.rings[0].clone().fold(P::new(0., 0., 0.), |sum, i| {
        sum + (point(i) - origin).cross(point(section.next[i]) - origin)
    });
    if n.length() <= tol * tol {
        return Err("端面面积退化");
    }
    let v = n.normalize().cross(u).normalize();
    let face = top.add_face(
        SurfaceGeometry::Plane(PlaneSurface::new(origin, u, v)),
        loops[0],
    );
    if first {
        top.faces[face.0].orientation = FaceOrientation::Reversed;
    }
    for ring in loops.into_iter().skip(1) {
        top.faces[face.0].add_inner_loop(ring);
    }
    crate::populate_planar_face_pcurves(top, face, origin, u, v, tol)
        .map_err(|_| "端面参数曲线失败")?;
    Ok(face)
}
