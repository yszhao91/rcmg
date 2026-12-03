//! 真实源逐笔→原分面→原推拉；不通过App专用构造器绕过准入。
use super::*;
mod boundary_chain;
mod closure;
mod context;
mod disjoint;
mod endpoint_receipts;
mod intersections;
mod overlap_regression;
mod patch;
#[cfg(feature = "std")]
mod persistence;
mod regions;
mod rejection;
mod representation;

fn unit(allocate: &mut impl FnMut() -> String) -> (DirectBodySource, String) {
    let face = unit_face(allocate);
    let body = extrude_open_face(&face, &face.faces[0].id, 1., allocate).unwrap();
    (body.source, body.primary_face)
}

fn unit_face(allocate: &mut impl FnMut() -> String) -> DirectBodySource {
    create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            outer: &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
            holes: &[],
            tolerance: 1.0e-5,
        },
        allocate,
    )
    .unwrap()
}

fn changed(result: DirectBodyLineEditResult) -> DirectBodyLineChange {
    match result {
        DirectBodyLineEditResult::Changed(change) => *change,
        DirectBodyLineEditResult::NoOp => panic!("本例必须有真实源变化"),
    }
}

fn draw(
    source: &DirectBodySource,
    face: &str,
    start: [f32; 2],
    end: [f32; 2],
    allocate: &mut impl FnMut() -> String,
) -> DirectBodyLineChange {
    changed(
        insert_planar_face_line(
            source,
            face,
            start,
            end,
            DirectBodyLineBudget::default(),
            allocate,
        )
        .unwrap(),
    )
}

fn area(source: &DirectBodySource, face: &str) -> f64 {
    let decoded = source.to_brep().unwrap();
    crate::exact_face_area::measure_face_area(
        &decoded.topology,
        rcmg_topo::FaceId(decoded.index[face].index),
        crate::exact_face_area::ExactFaceAreaOptions::default(),
    )
    .unwrap()
}

fn scalar_close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1.0e-6, "{actual} != {expected}");
}

// 紧原生trim夹具保持同一真实几何/UV；重参数化世界Line时同步其显式参数关系。
pub(in crate::direct_body_source::tests) fn reparameterize_line_two_to_four(
    source: &mut DirectBodySource,
    id: &str,
) {
    let edge = source.edges.iter_mut().find(|e| e.id == id).unwrap();
    let a = edge.line_mut().unwrap().start;
    let b = edge.line_mut().unwrap().end;
    edge.line_mut().unwrap().start = core::array::from_fn(|i| a[i] - (b[i] - a[i]));
    edge.line_mut().unwrap().end =
        core::array::from_fn(|i| edge.line_mut().unwrap().start[i] + (b[i] - a[i]) * 0.5);
    edge.parameter_range = [2., 4.];
    // 同一真实Face出现也共享原Edge trim；受控夹具必须同步原生Face参数关系。
    for row in source.pcurves.iter_mut().filter(|p| p.edge_id == id) {
        let DirectBodyPCurveGeometry::Line { origin, direction } = &mut row.geometry else {
            panic!("夹具仅原生Line")
        };
        *origin = core::array::from_fn(|i| origin[i] - direction[i]);
        *direction = direction.map(|v| v * 0.5);
        row.parameter_range = [2., 4.];
    }
    for row in source
        .planar_edge_parameters
        .iter_mut()
        .flatten()
        .filter(|r| r.edge_id == id)
    {
        let DirectBodyPCurveGeometry::Line { origin, direction } = &mut row.geometry else {
            panic!()
        };
        *origin = core::array::from_fn(|i| origin[i] - direction[i]);
        *direction = direction.map(|v| v * 0.5);
        row.parameter_range = [2., 4.];
    }
    source.to_brep().unwrap();
}
