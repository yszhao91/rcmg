//! 原公共BRep与持久稳定表之间的编解码及错源负控。

use super::*;
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, FaceId, ParametricCurve2D, SurfaceGeometry};

#[test]
fn line_plane_codec_preserves_non_unit_curve_ranges_pcurves_and_plane_frames() {
    let mut allocate = allocator();
    let original = face(&[hole()], &mut allocate);
    let mut topology = original.to_brep().unwrap().topology;
    let edge = &mut topology.edges[0];
    let CurveGeometry::Line { start, end } = &mut edge.curve else {
        unreachable!()
    };
    *start -= *end - *start;
    edge.parameter_range = (0.5, 1.0);
    let SurfaceGeometry::Plane(surface) = topology.faces[0].surface else {
        unreachable!()
    };
    topology.pcurves.clear();
    crate::populate_planar_face_pcurves(
        &mut topology,
        FaceId(0),
        surface.origin,
        surface.u_axis,
        surface.v_axis,
        1.0e-5,
    )
    .unwrap();
    let encoded = DirectBodySource::from_brep(&topology, 1.0e-5, &mut allocate).unwrap();
    assert_eq!(encoded.edges[0].parameter_range, [0.5, 1.0]);
    let decoded = encoded.to_brep().unwrap();
    assert_eq!(decoded.topology.edges[0].parameter_range, (0.5, 1.0));
    assert_eq!(decoded.topology.pcurves, topology.pcurves);
    let SurfaceGeometry::Plane(result) = decoded.topology.faces[0].surface else {
        unreachable!()
    };
    assert_eq!(result, surface);
    assert!(matches!(
        decoded.topology.pcurves[0].curve,
        ParametricCurve2D::Line { .. }
    ));
    for item in &encoded.vertices {
        assert!(decoded.index.contains_key(&item.id));
    }
}

#[cfg(feature = "std")]
#[test]
fn serialized_source_has_only_author_tables_and_roundtrips_stable_ids() {
    let source = face(&[hole()], &mut allocator());
    let json = serde_json::to_value(&source).unwrap();
    assert!(json.get("triangles").is_none());
    assert!(json.get("indices").is_none());
    assert!(json.get("features").is_none());
    let decoded: DirectBodySource = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(decoded, source);
    decoded.to_brep().unwrap();
    let mut bad = json;
    bad["render_mesh"] = serde_json::json!([]);
    assert!(serde_json::from_value::<DirectBodySource>(bad).is_err());
}

#[test]
fn reordering_dense_source_tables_preserves_references_and_geometric_identity() {
    let mut source = face(&[hole()], &mut allocator());
    let original = source.clone();
    source.vertices.reverse();
    source.edges.reverse();
    source.loops.reverse();
    let decoded = source.to_brep().unwrap();
    for vertex in &original.vertices {
        let location = decoded.index[&vertex.id];
        assert_eq!(
            coordinates(decoded.topology.vertices[location.index].point),
            vertex.position
        );
    }
    for edge in &original.edges {
        let current = &decoded.topology.edges[decoded.index[&edge.id].index];
        assert_eq!(
            current.start_vertex.0,
            decoded.index[&edge.start_vertex].index
        );
    }
    assert_eq!(source.faces[0].id, original.faces[0].id);
}

#[test]
fn future_duplicate_missing_nonfinite_and_unsupported_sources_fail_explicitly() {
    let original = face(&[], &mut allocator());
    let mut source = original.clone();
    source.version = NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION + 1;
    assert!(matches!(
        source.to_brep(),
        Err(DirectBodySourceError::UnsupportedVersion(5))
    ));
    source = original.clone();
    source.vertices[1].id = source.vertices[0].id.clone();
    assert!(matches!(
        source.to_brep(),
        Err(DirectBodySourceError::InvalidStableId(_))
    ));
    source = original.clone();
    source.edges[0].start_vertex = "missing".into();
    assert!(matches!(
        source.to_brep(),
        Err(DirectBodySourceError::MissingReference(_))
    ));
    source = original.clone();
    source.vertices[0].position[0] = f32::NAN;
    assert!(source.to_brep().is_err());
    let mut topology = original.to_brep().unwrap().topology;
    topology.edges[0].curve = CurveGeometry::Arc {
        center: XYZ::new(0.0, 0.0, 0.0),
        radius: 1.0,
        start_angle: 0.0,
        end_angle: 1.0,
    };
    assert!(DirectBodySource::from_brep(&topology, 1.0e-5, &mut allocator()).is_err());
    let topology = original.to_brep().unwrap().topology;
    assert!(matches!(
        DirectBodySource::from_brep(&topology, 1.0e-5, &mut || "same".into()),
        Err(DirectBodySourceError::InvalidStableId(_))
    ));
}

#[test]
fn primitive_cuboid_import_proves_plane_canonicalization_and_same_call_face_mapping() {
    use crate::exact_primitives::{
        ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
    };
    let frame = ExactPrimitiveFrame::from_xy(
        XYZ::new(-2.0, -1.0, -1.5),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
    .unwrap();
    let topology =
        ExactPrimitiveFactory::cuboid(frame, [4.0, 2.0, 3.0], ExactPrimitiveOptions::default())
            .unwrap();
    let surfaces = topology
        .faces
        .iter()
        .map(|face| cuboid_surface_fields(&face.surface))
        .collect::<Vec<_>>();
    let source = DirectBodySource::from_planar_brep(&topology, 1.0e-5, &mut allocator()).unwrap();
    assert_eq!(source.faces.len(), 6);
    near(volume(&source), 24.0);
    let decoded = source.to_brep().unwrap();
    for (index, face) in source.faces.iter().enumerate() {
        assert_eq!(decoded.index[&face.id].index, index);
        assert!(matches!(
            decoded.topology.faces[index].surface,
            SurfaceGeometry::Plane(_)
        ));
    }
    assert_eq!(
        surfaces,
        topology
            .faces
            .iter()
            .map(|face| cuboid_surface_fields(&face.surface))
            .collect::<Vec<_>>()
    );
}

// 公共SurfaceGeometry不承诺通用PartialEq；本primitive的全部原生支撑字段可独立逐项比对。
fn cuboid_surface_fields(surface: &SurfaceGeometry) -> (u8, [[f32; 3]; 3]) {
    match surface {
        SurfaceGeometry::Plane(plane) => (
            0,
            [
                coordinates(plane.origin),
                coordinates(plane.u_axis),
                coordinates(plane.v_axis),
            ],
        ),
        SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::Line { start, end },
            direction,
        } => (
            1,
            [
                coordinates(*start),
                coordinates(*end),
                coordinates(*direction),
            ],
        ),
        _ => panic!("此Cuboid工厂的精确支撑只应为Plane或Line拉伸"),
    }
}
