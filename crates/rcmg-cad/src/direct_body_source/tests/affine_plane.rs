//! 原生仿射参数域的端点/面积/体积独立解析Oracle，不能先把轴归一化。
use super::*;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{FaceId, SurfaceGeometry};

fn affine_plane() -> DirectBodyPlane {
    DirectBodyPlane {
        origin: [10.0, 20.0, 30.0],
        u_axis: [2.0, 0.0, 0.0],
        v_axis: [1.0, 3.0, 0.0],
    }
}
fn ring() -> Vec<[f32; 2]> {
    vec![[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]]
}
fn affine_face(allocate: &mut impl FnMut() -> String) -> DirectBodySource {
    create_planar_face(
        PlanarFaceRequest {
            plane: affine_plane(),
            outer: &ring(),
            holes: &[],
            tolerance: 1.0e-5,
        },
        allocate,
    )
    .unwrap()
}
fn measured_area(source: &DirectBodySource, face: &str) -> f64 {
    let decoded = source.to_brep().unwrap();
    crate::exact_face_area::measure_face_area(
        &decoded.topology,
        FaceId(decoded.index[face].index),
        crate::exact_face_area::ExactFaceAreaOptions::default(),
    )
    .unwrap()
}
fn assert_reopens_exactly(source: &DirectBodySource) {
    #[cfg(feature = "std")]
    {
        let bytes = serde_json::to_vec(source).unwrap();
        let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(&reopened, source);
        reopened.to_brep().unwrap();
    }
    #[cfg(not(feature = "std"))]
    let _ = source;
}

#[test]
fn creating_nonunit_skew_native_face_preserves_axes_uv_endpoints_and_analytical_area() {
    let mut allocate = allocator();
    let source = affine_face(&mut allocate);
    assert_eq!(*source.faces[0].plane().unwrap(), affine_plane());
    // |U×V|=6，参数矩形2×2，世界面积24，世界角点由两条独立线性方程给出。
    let expected = [
        [10.0, 20.0, 30.0],
        [14.0, 20.0, 30.0],
        [16.0, 26.0, 30.0],
        [12.0, 26.0, 30.0],
    ];
    assert_eq!(
        source
            .vertices
            .iter()
            .map(|vertex| vertex.position)
            .collect::<Vec<_>>(),
        expected
    );
    near(measured_area(&source, &source.faces[0].id), 24.0);
    let body = source.to_brep().unwrap();
    for (index, pcurve) in body.topology.pcurves.iter().enumerate() {
        let actual = pcurve.curve.evaluate(0.0).unwrap();
        near(actual[0], ring()[index][0]);
        near(actual[1], ring()[index][1]);
    }
    assert_reopens_exactly(&source);
    let extruded = extrude_open_face(&source, &source.faces[0].id, 4.0, &mut allocate).unwrap();
    near(volume(&extruded.source), 96.0);
    assert_eq!(
        *source.faces[0].plane().unwrap(),
        affine_plane(),
        "首次拉伸不能修改旧快照参数架"
    );
}

#[test]
fn native_skew_solid_face_imprint_and_pull_keep_correct_metric_and_source_coordinates() {
    let mut allocate = allocator();
    let open = affine_face(&mut allocate);
    let extruded = extrude_open_face(&open, &open.faces[0].id, 4.0, &mut allocate).unwrap();
    let mut decoded = extruded.source.to_brep().unwrap();
    let face = FaceId(decoded.index[&extruded.primary_face].index);
    // 对已有实体顶面合法重参数化，几何端点未动；原UV不许被normalize/dot替代。
    let native = PlaneSurface {
        origin: XYZ::new(10.0, 20.0, 34.0),
        u_axis: XYZ::new(2.0, 0.0, 0.0),
        v_axis: XYZ::new(1.0, 3.0, 0.0),
    };
    decoded.topology.faces[face.0].surface = SurfaceGeometry::Plane(native);
    decoded
        .topology
        .pcurves
        .retain(|curve| curve.face_id != face);
    crate::populate_planar_face_pcurves(
        &mut decoded.topology,
        face,
        native.origin,
        native.u_axis,
        native.v_axis,
        1.0e-5,
    )
    .unwrap();
    let source = DirectBodySource::from_brep(&decoded.topology, 1.0e-5, &mut allocate).unwrap();
    let before = source.clone();
    near(volume(&source), 96.0);
    let original = &source.faces[face.0];
    let contour = [[0.5, 0.5], [1.0, 0.5], [1.0, 1.0], [0.5, 1.0]];
    let painted = imprint_planar_face(&source, &original.id, &contour, &[], &mut allocate).unwrap();
    let patch = painted
        .source
        .faces
        .iter()
        .find(|item| item.id == painted.primary_face)
        .unwrap();
    assert_eq!(patch.plane(), original.plane());
    let expected = [
        [11.5, 21.5, 34.0],
        [12.5, 21.5, 34.0],
        [13.0, 23.0, 34.0],
        [12.0, 23.0, 34.0],
    ];
    assert_eq!(
        painted.source.vertices[source.vertices.len()..]
            .iter()
            .map(|vertex| vertex.position)
            .collect::<Vec<_>>(),
        expected
    );
    // 参数面积1/4，世界面积6/4=1.5。正负推拉半单位后体积分别96±.75。
    near(measured_area(&painted.source, &painted.primary_face), 1.5);
    for distance in [0.5, -0.5] {
        let pulled = pull_solid_face(
            &painted.source,
            &painted.primary_face,
            distance,
            &mut allocate,
        )
        .unwrap();
        near(volume(&pulled.source), 96.0 + 1.5 * f64::from(distance));
        assert_eq!(pulled.source.solids.len(), 1);
        assert_reopens_exactly(&pulled.source);
    }
    assert_reopens_exactly(&painted.source);
    assert_eq!(source, before);
}
