use rcmg_core::XYZ;

use super::*;

fn options() -> ExactPrimitiveOptions {
    ExactPrimitiveOptions::default()
}

fn frame() -> ExactPrimitiveFrame {
    ExactPrimitiveFrame::from_xy(
        XYZ::new(-5.0, -4.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
    .unwrap()
}

fn assert_solid(label: &str, topology: rcmg_topo::BRepTopology) {
    topology.validate().unwrap();
    assert_eq!(topology.solids.len(), 1);
    let mesh = rcmg_topo::tessellate_brep(
        &topology,
        rcmg_topo::TessellationOptions::for_viewport_extent(30.0),
    )
    .unwrap();
    assert!(!mesh.triangles.is_empty());
    let signed_volume = mesh
        .triangles
        .iter()
        .map(|triangle| {
            let a = mesh.vertices[triangle[0]];
            let b = mesh.vertices[triangle[1]];
            let c = mesh.vertices[triangle[2]];
            f64::from(a.dot(b.cross(c))) / 6.0
        })
        .sum::<f64>();
    let mut face_volumes = std::collections::BTreeMap::<usize, f64>::new();
    for (index, triangle) in mesh.triangles.iter().enumerate() {
        let a = mesh.vertices[triangle[0]];
        let b = mesh.vertices[triangle[1]];
        let c = mesh.vertices[triangle[2]];
        *face_volumes
            .entry(mesh.triangle_faces[index].0)
            .or_default() += f64::from(a.dot(b.cross(c))) / 6.0;
    }
    let face_descriptors = topology
        .faces
        .iter()
        .map(|face| {
            let surface = match &face.surface {
                rcmg_topo::SurfaceGeometry::Plane(_) => "plane".to_owned(),
                rcmg_topo::SurfaceGeometry::Cylinder(_) => "cylinder".to_owned(),
                rcmg_topo::SurfaceGeometry::CurveRevolution {
                    profile_parameter_range,
                    ..
                } => format!("curve_revolution:{profile_parameter_range:?}"),
                _ => "other".to_owned(),
            };
            (face.id.0, face.orientation, surface)
        })
        .collect::<Vec<_>>();
    assert!(
        signed_volume > 0.0,
        "{label} 必须输出朝外闭壳，signed_volume={signed_volume}, face_volumes={face_volumes:?}, faces={face_descriptors:?}"
    );
}

#[test]
fn prismatic_family_builds_closed_exact_solids() {
    assert_solid(
        "cuboid",
        ExactPrimitiveFactory::cuboid(frame(), [10.0, 8.0, 6.0], options()).unwrap(),
    );
    assert_solid(
        "rectangular_tube",
        ExactPrimitiveFactory::rectangular_tube(frame(), [10.0, 8.0], [1.0, 1.0], 6.0, options())
            .unwrap(),
    );
}

#[test]
fn revolved_family_builds_closed_exact_solids() {
    let origin = XYZ::new(0.0, 0.0, 0.0);
    let axis = XYZ::new(1.0, 0.0, 0.0);
    assert_solid(
        "cylinder",
        ExactPrimitiveFactory::cylinder(origin, axis, 5.0, 12.0, options()).unwrap(),
    );
    assert_solid(
        "hollow_cylinder",
        ExactPrimitiveFactory::hollow_cylinder(origin, axis, 3.0, 5.0, 12.0, options()).unwrap(),
    );
    assert_solid(
        "frustum",
        ExactPrimitiveFactory::frustum(origin, axis, 5.0, 2.0, 12.0, options()).unwrap(),
    );
    assert_solid(
        "cone",
        ExactPrimitiveFactory::frustum(origin, axis, 5.0, 0.0, 12.0, options()).unwrap(),
    );
    assert_solid(
        "sphere",
        ExactPrimitiveFactory::sphere(origin, axis, 5.0, options()).unwrap(),
    );
    assert_solid(
        "torus",
        ExactPrimitiveFactory::torus(origin, axis, 8.0, 2.0, options()).unwrap(),
    );
}

#[test]
fn invalid_frames_and_dimensions_are_rejected_before_kernel_entry() {
    assert!(
        ExactPrimitiveFrame::from_xy(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(2.0, 0.0, 0.0),
        )
        .is_err()
    );
    assert!(
        ExactPrimitiveFactory::cylinder(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            -1.0,
            2.0,
            options(),
        )
        .is_err()
    );
}
