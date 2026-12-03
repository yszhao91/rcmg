//! 仅用原Face/Line/Sew公开Owner构造真实共享边，不手造稳定表或伪作者面。
use rcmg_cad::api::kernel::topology::{
    ExactBRepSewingInput, ExactBRepSewingOptions, sew_brep_faces,
};
use rcmg_cad::api::modeling::direct::*;
use rcmg_topo::{ExactParameterFaceDomain, FaceId, ParameterFaceLocation};

pub(super) fn allocate(prefix: &str) -> impl FnMut() -> String + '_ {
    let mut serial = 0;
    move || {
        serial += 1;
        format!("{prefix}_{serial}")
    }
}
fn xy() -> DirectBodyPlane {
    DirectBodyPlane {
        origin: [0.; 3],
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
    }
}
fn quad(plane: DirectBodyPlane, width: f32, height: f32, prefix: &str) -> DirectBodySource {
    create_planar_face(
        PlanarFaceRequest {
            plane,
            outer: &[[0., 0.], [width, 0.], [width, height], [0., height]],
            holes: &[],
            tolerance: 1e-5,
        },
        &mut allocate(prefix),
    )
    .unwrap()
}
fn at_uv(source: &DirectBodySource, point: [f32; 2]) -> String {
    let decoded = source.to_brep().unwrap();
    let matches = decoded
        .topology
        .faces
        .iter()
        .filter(|face| {
            ExactParameterFaceDomain::from_topology(&decoded.topology, face.id)
                .unwrap()
                .tessellate(Default::default())
                .unwrap()
                .classify(point)
                == ParameterFaceLocation::Inside
        })
        .collect::<Vec<_>>();
    assert_eq!(matches.len(), 1, "必须由原面域唯一选中真实面");
    source.faces[matches[0].id.0].id.clone()
}
pub(super) fn partitioned() -> (DirectBodySource, String, String) {
    let original = quad(xy(), 2., 1., "original");
    let result = insert_planar_face_line(
        &original,
        &original.faces[0].id,
        [1., 0.],
        [1., 1.],
        Default::default(),
        &mut allocate("divider"),
    )
    .unwrap();
    let DirectBodyLineEditResult::Changed(change) = result else {
        panic!("真实分面不能NoOp")
    };
    let source = change.source;
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.faces.len()
        ),
        (6, 7, 2)
    );
    assert_eq!(source.shells.len(), 1);
    assert!(!source.shells[0].closed);
    assert!(source.solids.is_empty());
    let left = at_uv(&source, [0.5, 0.5]);
    let right = at_uv(&source, [1.5, 0.5]);
    let decoded = source.to_brep().unwrap();
    let uses = |id: &str| {
        let face = &decoded.topology.faces[decoded.index[id].index];
        decoded.topology.loops[face.outer_loop.0]
            .edges
            .iter()
            .map(|u| u.edge_id)
            .collect::<Vec<_>>()
    };
    let left_edges = uses(&left);
    let right_edges = uses(&right);
    assert_eq!(
        left_edges
            .iter()
            .filter(|id| right_edges.contains(id))
            .count(),
        1
    );
    (source, left, right)
}

pub(super) fn obstructed() -> (DirectBodySource, String) {
    // 三个有正面积的真实面组成U形单一开放壳。下板整个在目标扫掠内部。
    let pieces = [
        quad(xy(), 1., 1., "top"),
        quad(
            DirectBodyPlane {
                origin: [1., 0., 0.],
                u_axis: [0., 1., 0.],
                v_axis: [0., 0., -1.],
            },
            1.,
            0.125,
            "connector",
        ),
        quad(
            DirectBodyPlane {
                origin: [0., 0., -0.125],
                ..xy()
            },
            1.,
            1.,
            "floor",
        ),
    ];
    let decoded = pieces
        .iter()
        .map(|p| p.to_brep().unwrap())
        .collect::<Vec<_>>();
    let inputs = decoded
        .iter()
        .zip(["top", "connector", "floor"])
        .map(|(source, name)| ExactBRepSewingInput {
            source_name: name,
            topology: &source.topology,
            faces: vec![FaceId(0)],
        })
        .collect::<Vec<_>>();
    let sewn = sew_brep_faces(
        &inputs,
        ExactBRepSewingOptions {
            tolerance: 1e-5,
            require_closed: false,
            create_solids: false,
        },
    )
    .unwrap();
    assert_eq!(sewn.shells.len(), 1);
    assert!(!sewn.shells[0].closed);
    assert!(sewn.topology.solids.is_empty());
    let top = sewn.input_maps[0]
        .faces
        .iter()
        .find(|(old, _)| *old == FaceId(0))
        .unwrap()
        .1;
    let source =
        DirectBodySource::from_brep(&sewn.topology, 1e-5, &mut allocate("blocked")).unwrap();
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.faces.len()
        ),
        (8, 10, 3)
    );
    let selected = source.faces[top.0].id.clone();
    source.to_brep().unwrap();
    (source, selected)
}
