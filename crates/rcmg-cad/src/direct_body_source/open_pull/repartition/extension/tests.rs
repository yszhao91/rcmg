//! 真实连续推拉Source与额外规整资格；既有作者结果不手工拼新几何。
use super::*;
mod admission_tests;
pub(super) fn source() -> DirectBodySource {
    serde_json::from_str(include_str!("tests/step2.json")).unwrap()
}
pub(super) const CAP: &str = "live_pull_step_02_plus_quarter_32";
fn allocate() -> impl FnMut() -> String {
    let mut n = 0;
    move || {
        n += 1;
        alloc::format!("extended_{n}")
    }
}
fn inspect(
    source: &DirectBodySource,
    protected: &[String],
    f: impl FnOnce(&Request<'_>, &super::super::super::eligibility::Context<'_>),
) {
    let decoded = source.to_brep().unwrap();
    let selected = FaceId(decoded.index[CAP].index);
    let context =
        super::super::super::eligibility::prepare(&decoded.topology, selected, source.tolerance)
            .unwrap();
    let prepared =
        profile::from_face::<rcmg_mesh::CertifiedF32Boundary>(source, &decoded.topology, selected)
            .unwrap();
    let extruded = extrude::build::<rcmg_mesh::CertifiedF32Boundary>(
        &prepared,
        decoded.topology.faces[selected.0].orientation,
        -0.25,
        source.tolerance,
    )
    .unwrap();
    context.certify_sweep(&extruded.topology, -0.25).unwrap();
    f(
        &Request {
            source,
            decoded: &decoded,
            prepared: &prepared,
            extruded: &extruded,
            selected,
            protected,
        },
        &context,
    )
}
#[test]
fn actual38_third_pull_extends_existing_walls_without_an_extra_generated_layer() {
    let before = source();
    let frozen = before.clone();
    let result =
        super::super::super::pull_open_shell_face(&before, CAP, -0.25, &mut allocate()).unwrap();
    assert_eq!(
        (
            result.source.vertices.len(),
            result.source.edges.len(),
            result.source.faces.len()
        ),
        (38, 63, 26)
    );
    assert_eq!(before, frozen);
    result.source.to_brep().unwrap();
    let bytes = serde_json::to_vec(&result.source).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(reopened, result.source);
    reopened.to_brep().unwrap();
    // 与第一步cap相同的真实stored边界；身份可以按本笔合法演化改变。
    let first: DirectBodySource = serde_json::from_str(include_str!("tests/step1.json")).unwrap();
    let cap_points = |s: &DirectBodySource, face: &str| {
        let d = s.to_brep().unwrap();
        let face = &d.topology.faces[d.index[face].index];
        d.topology.loops[face.outer_loop.0]
            .edges
            .iter()
            .map(|u| {
                let e = &d.topology.edges[u.edge_id.0];
                let p = d.topology.vertices[e.start_vertex.0].point;
                [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]
            })
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(
        cap_points(&result.source, &result.primary_face),
        cap_points(&first, "live_pull_step_01_plus_quarter_32")
    );
    let modified = |kind, id: &str| {
        result
            .evolution
            .modified
            .iter()
            .any(|m| m.source.kind == kind && m.source.id == id)
    };
    for old in &before.vertices {
        if !modified(DirectBodyElementKind::Vertex, &old.id) {
            assert_eq!(
                result.source.vertices.iter().find(|v| v.id == old.id),
                Some(old)
            );
        }
    }
    for old in &before.edges {
        if !modified(DirectBodyElementKind::Edge, &old.id) {
            assert_eq!(
                result.source.edges.iter().find(|v| v.id == old.id),
                Some(old)
            );
        }
    }
    for old in &before.faces {
        if !modified(DirectBodyElementKind::Face, &old.id) {
            assert_eq!(
                result.source.faces.iter().find(|v| v.id == old.id),
                Some(old)
            );
        }
    }
    // 两条原loose根及其存储不是本笔材料延长的删线对象。
    for root in before
        .roots
        .as_ref()
        .unwrap()
        .iter()
        .filter(|r| r.kind == DirectBodyElementKind::Edge)
    {
        assert!(result.source.roots.as_ref().unwrap().contains(root));
    }
    assert_eq!(
        result.source.tolerance.to_bits(),
        before.tolerance.to_bits()
    );
    assert_eq!(result.source.version, before.version);
    assert_eq!(result.source.analytic_curves, before.analytic_curves);
}
#[test]
fn invalid_requests_keep_zero_ids_and_the_entire_source() {
    let source = source();
    let before = source.clone();
    for distance in [0., f32::NAN, f32::INFINITY] {
        let mut ids = 0;
        assert!(
            super::super::super::pull_open_shell_face(&source, CAP, distance, &mut || {
                ids += 1;
                alloc::format!("bad_{ids}")
            })
            .is_err()
        );
        assert_eq!(ids, 0);
        assert_eq!(source, before);
    }
}
