//! 原Face/Sew/RootLine组成多参数架真实作者；不复制Codec或生产参数变换。
use rcmg_cad::api::kernel::topology::{
    ExactBRepSewingInput, ExactBRepSewingOptions, sew_brep_faces,
};
use rcmg_cad::api::modeling::direct::*;
use rcmg_core::XYZ;
use rcmg_topo::FaceId;

pub(super) struct Case {
    pub name: String,
    pub base: DirectBodyPlane,
    right: DirectBodyPlane,
    outer: Vec<[f32; 2]>,
    pub area_scale: f64,
}
pub(super) struct Fixture {
    pub source: DirectBodySource,
    pub left: String,
    pub remote: String,
}
pub(super) fn allocate(prefix: &str) -> impl FnMut() -> String + '_ {
    let mut n = 0;
    move || {
        n += 1;
        format!("{prefix}_{n}")
    }
}
pub(super) fn xyz(p: [f32; 3]) -> XYZ<f32> {
    XYZ::new(p[0], p[1], p[2])
}
fn array(p: XYZ<f32>) -> [f32; 3] {
    [p.x, p.y, p.z]
}
pub(super) fn world(p: DirectBodyPlane, uv: [f32; 2]) -> [f32; 3] {
    array(xyz(p.origin) + xyz(p.u_axis) * uv[0] + xyz(p.v_axis) * uv[1])
}
pub(super) fn xy() -> DirectBodyPlane {
    DirectBodyPlane {
        origin: [0.; 3],
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
    }
}
pub(super) fn quad(plane: DirectBodyPlane, outer: &[[f32; 2]], label: &str) -> DirectBodySource {
    create_planar_face(
        PlanarFaceRequest {
            plane,
            outer,
            holes: &[],
            tolerance: 1e-5,
        },
        &mut allocate(label),
    )
    .unwrap()
}
pub(super) const UNIT: [[f32; 2]; 4] = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];

pub(super) fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    for (name, base, area_scale) in [
        ("xy", xy(), 1.),
        (
            "oblique",
            DirectBodyPlane {
                origin: [3., 5., 7.],
                u_axis: [1., 0., 0.5],
                v_axis: [0., 1., 0.25],
            },
            1.3125_f64.sqrt(),
        ),
    ] {
        let u = xyz(base.u_axis);
        let v = xyz(base.v_axis);
        for label in [
            "translated",
            "quarter_turn",
            "nonunit",
            "sheared",
            "mirrored",
        ] {
            let mut right = DirectBodyPlane {
                origin: world(base, [1., 0.]),
                ..base
            };
            let mut outer = UNIT.to_vec();
            match label {
                "quarter_turn" => {
                    right.origin = world(base, [2., 0.]);
                    right.u_axis = array(v);
                    right.v_axis = array(-u);
                }
                "nonunit" => {
                    right.u_axis = array(u * 2.);
                    right.v_axis = array(v * 0.5);
                    outer = vec![[0., 0.], [0.5, 0.], [0.5, 2.], [0., 2.]];
                }
                "sheared" => {
                    right.v_axis = array(u * 0.5 + v);
                    outer = vec![[0., 0.], [1., 0.], [0.5, 1.], [-0.5, 1.]];
                }
                "mirrored" => {
                    right.origin = world(base, [2., 0.]);
                    right.u_axis = array(-u);
                }
                _ => {}
            }
            out.push(Case {
                name: format!("{name}_{label}"),
                base,
                right,
                outer,
                area_scale,
            });
        }
    }
    out
}

pub(super) fn fixture(case: &Case) -> Fixture {
    fixture_with_order(case, false)
}
pub(super) fn fixture_with_order(case: &Case, mirror_first: bool) -> Fixture {
    let distant = DirectBodyPlane {
        origin: world(case.base, [4., 0.]),
        u_axis: array(xyz(case.base.u_axis) * 2.),
        v_axis: array(xyz(case.base.v_axis) * 0.5),
    };
    let pieces = [
        quad(case.base, &UNIT, "left"),
        quad(case.right, &case.outer, "right"),
        quad(
            distant,
            &[[0., 0.], [0.5, 0.], [0.5, 2.], [0., 2.]],
            "remote",
        ),
    ];
    let mut decoded = pieces
        .iter()
        .map(|p| p.to_brep().unwrap())
        .collect::<Vec<_>>();
    // Sew保留各连通分量首面的朝向；镜像Frame必须显式配反sense，
    // 才是在交换dense顺序，而非同时翻转一整片壳的真实物理朝向。
    let expected = xyz(case.base.u_axis).cross(xyz(case.base.v_axis));
    if xyz(case.right.u_axis)
        .cross(xyz(case.right.v_axis))
        .dot(expected)
        < 0.
    {
        decoded[1].topology.faces[0].reverse_orientation();
    }
    let order = if mirror_first { [1, 0, 2] } else { [0, 1, 2] };
    let names = ["left", "right", "remote"];
    let inputs = order
        .iter()
        .map(|&at| ExactBRepSewingInput {
            source_name: names[at],
            topology: &decoded[at].topology,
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
    for face in &sewn.topology.faces {
        let rcmg_topo::SurfaceGeometry::Plane(plane) = face.surface else {
            panic!()
        };
        let sense = if face.orientation == rcmg_topo::FaceOrientation::Forward {
            1.
        } else {
            -1.
        };
        assert!(plane.u_axis.cross(plane.v_axis).dot(expected) * sense > 0.);
    }
    assert_eq!(sewn.shells.len(), 2, "{}", case.name);
    assert_eq!(
        (sewn.topology.vertices.len(), sewn.topology.edges.len()),
        (10, 11)
    );
    let left = sewn.input_maps[usize::from(mirror_first)].faces[0].1;
    let remote = sewn.input_maps[2].faces[0].1;
    let source =
        DirectBodySource::from_brep(&sewn.topology, 1e-5, &mut allocate("joined")).unwrap();
    let left = source.faces[left.0].id.clone();
    let remote = source.faces[remote.0].id.clone();
    // 经原真正修改升级v4；此平行但不同支撑Plane不触及三个旧面域。
    let mut other = case.base;
    other.origin[2] += 1.;
    let result = insert_planar_root_line(
        &source,
        DirectBodyRootLineRequest {
            plane: other,
            start: [-2., -2.],
            end: [-1., -2.],
            endpoint_vertices: [None, None],
        },
        Default::default(),
        &mut allocate("other_plane"),
    )
    .unwrap();
    let DirectBodyLineEditResult::Changed(change) = result else {
        panic!()
    };
    assert_eq!(
        change.source.version,
        NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION
    );
    assert_eq!(
        (
            change.source.vertices.len(),
            change.source.edges.len(),
            change.source.faces.len()
        ),
        (12, 12, 3)
    );
    change.source.to_brep().unwrap();
    Fixture {
        source: change.source,
        left,
        remote,
    }
}
