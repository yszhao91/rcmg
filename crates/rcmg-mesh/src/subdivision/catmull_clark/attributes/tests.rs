//! 线性面角 UV、接缝、离散标签及预算的独立数值回归。

use super::*;
use alloc::vec;

fn mesh() -> IndexedPolygonMesh {
    IndexedPolygonMesh {
        vertices: vec![
            [0., 0., 0.],
            [1., 0., 0.],
            [1., 1., 0.],
            [0., 1., 0.],
            [2., 0., 0.],
            [2., 1., 0.],
        ],
        faces: vec![vec![0, 1, 2, 3], vec![1, 4, 5, 2]],
    }
}

fn attributes() -> CatmullClarkAttributes {
    let first = vec![
        [0., 0.],
        [1., 0.],
        [1., 1.],
        [0., 1.],
        [10., 0.],
        [11., 0.],
        [11., 1.],
        [10., 1.],
    ];
    let second = first.iter().map(|uv| [uv[0] - 20.0, uv[1] + 3.0]).collect();
    CatmullClarkAttributes {
        face_materials: Some(vec![7, u32::MAX]),
        corner_uvs: vec![first, second],
    }
}

fn run(
    mesh: &IndexedPolygonMesh,
    attributes: &CatmullClarkAttributes,
    iterations: usize,
) -> Result<CatmullClarkAttributedResult, Error> {
    subdivide_catmull_clark_with_attributes(
        mesh,
        attributes,
        CatmullClarkOptions { iterations },
        Default::default(),
        Default::default(),
    )
}

#[test]
fn linear_uvs_preserve_seams_material_ids_and_the_original_geometry_kernel() {
    let input = mesh();
    let attributes = attributes();
    let before = attributes.clone();
    for iterations in [1, 2] {
        let result = run(&input, &attributes, iterations).unwrap();
        let bare = subdivide_catmull_clark(
            &input,
            CatmullClarkOptions { iterations },
            Default::default(),
        )
        .unwrap();
        assert_eq!(result.subdivision, bare);
        let children = 4usize.pow(iterations as u32);
        let materials = result.attributes.face_materials.as_ref().unwrap();
        assert_eq!(materials.len(), children * 2);
        assert!(materials[..children].iter().all(|material| *material == 7));
        assert!(
            materials[children..]
                .iter()
                .all(|material| *material == u32::MAX)
        );
        let values = &result.attributes.corner_uvs[0];
        let seam_offset = children * 4;
        assert_eq!(values[0], [0.0, 0.0]);
        assert_eq!(values[seam_offset], [10.0, 0.0]);
        assert!(values[..seam_offset].iter().all(|uv| uv[0] <= 1.0));
        assert!(values[seam_offset..].iter().all(|uv| uv[0] >= 10.0));
        for (first, second) in values.iter().zip(&result.attributes.corner_uvs[1]) {
            assert_eq!([first[0] - 20.0, first[1] + 3.0], *second);
        }
    }
    let result = run(&input, &attributes, 1).unwrap();
    assert_eq!(
        &result.attributes.corner_uvs[0][..4],
        &[[0., 0.], [0.5, 0.], [0.5, 0.5], [0., 0.5]]
    );
    assert_eq!(
        &result.attributes.corner_uvs[0][16..20],
        &[[10., 0.], [10.5, 0.], [10.5, 0.5], [10., 0.5]]
    );
    assert_eq!(attributes, before);
}

#[test]
fn polygon_face_centers_follow_linear_face_varying_weights() {
    let input = IndexedPolygonMesh {
        vertices: vec![
            [0., 0., 0.],
            [2., 0., 0.],
            [3., 1., 0.],
            [1.5, 3., 0.],
            [0., 1., 0.],
        ],
        faces: vec![vec![0, 1, 2, 3, 4]],
    };
    let attributes = CatmullClarkAttributes {
        face_materials: Some(vec![9]),
        corner_uvs: vec![
            input
                .vertices
                .iter()
                .map(|point| [point[0], point[1]])
                .collect(),
        ],
    };
    let result = run(&input, &attributes, 1).unwrap();
    assert_eq!(result.attributes.face_materials, Some(vec![9; 5]));
    assert_eq!(result.attributes.corner_uvs[0].len(), 20);
    assert_eq!(
        &result.attributes.corner_uvs[0][..4],
        &[[0., 0.], [1., 0.], [1.3, 1.], [0., 0.5]]
    );
}

#[test]
fn omitted_channels_remain_omitted_and_large_finite_uvs_do_not_overflow_midpoints() {
    let input = mesh();
    let result = run(&input, &Default::default(), 1).unwrap();
    assert_eq!(result.attributes, CatmullClarkAttributes::default());
    let mut attributes = attributes();
    attributes.face_materials = None;
    attributes.corner_uvs = vec![vec![[f32::MAX, -f32::MAX]; 8]];
    let result = run(&input, &attributes, 2).unwrap();
    assert_eq!(result.attributes.face_materials, None);
    assert!(
        result.attributes.corner_uvs[0]
            .iter()
            .all(|uv| *uv == [f32::MAX, -f32::MAX])
    );
}

#[test]
fn malformed_channels_and_nonfinite_uvs_are_explicit_errors() {
    let input = mesh();
    let mut attributes = attributes();
    attributes.face_materials = Some(vec![7]);
    assert_eq!(
        run(&input, &attributes, 1).unwrap_err(),
        Error::MaterialCount {
            expected: 2,
            actual: 1
        }
    );
    attributes.face_materials = None;
    attributes.corner_uvs[1].pop();
    assert_eq!(
        run(&input, &attributes, 1).unwrap_err(),
        Error::UvCount {
            channel: 1,
            expected: 8,
            actual: 7
        }
    );
    attributes.corner_uvs.pop();
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        attributes.corner_uvs[0][3][1] = value;
        assert_eq!(
            run(&input, &attributes, 1).unwrap_err(),
            Error::NonFiniteUv {
                channel: 0,
                corner: 3
            }
        );
    }
}

#[test]
fn all_attribute_budgets_apply_before_output_allocation() {
    let input = mesh();
    let attributes = attributes();
    let before = attributes.clone();
    let cases = [
        (
            CatmullClarkAttributeLimits {
                max_uv_channels: 1,
                ..Default::default()
            },
            CatmullClarkAttributeBudget::UvChannels,
            2,
        ),
        (
            CatmullClarkAttributeLimits {
                max_input_uv_values: 15,
                ..Default::default()
            },
            CatmullClarkAttributeBudget::InputUvValues,
            16,
        ),
        (
            CatmullClarkAttributeLimits {
                max_output_uv_values: 63,
                ..Default::default()
            },
            CatmullClarkAttributeBudget::OutputUvValues,
            64,
        ),
        (
            CatmullClarkAttributeLimits {
                max_output_uv_values: 128,
                ..Default::default()
            },
            CatmullClarkAttributeBudget::OutputUvValues,
            256,
        ),
    ];
    for (limits, resource, requested) in cases {
        assert!(
            matches!(subdivide_catmull_clark_with_attributes(&input,&attributes,CatmullClarkOptions { iterations:2 },Default::default(),limits),
            Err(Error::BudgetExceeded { resource:r, requested:n, .. }) if r==resource && n==requested)
        );
    }
    assert_eq!(attributes, before);
}

#[test]
fn geometry_validation_is_never_bypassed_for_an_attributed_request() {
    let mut input = mesh();
    input.faces[0][1] = 0;
    assert!(matches!(
        run(&input, &attributes(), 1),
        Err(Error::Geometry(_))
    ));
    assert!(matches!(
        run(&mesh(), &attributes(), 0),
        Err(Error::Geometry(_))
    ));
    let invalid = CatmullClarkAttributeLimits {
        max_uv_channels: 0,
        ..Default::default()
    };
    assert_eq!(
        subdivide_catmull_clark_with_attributes(
            &mesh(),
            &attributes(),
            CatmullClarkOptions { iterations: 1 },
            Default::default(),
            invalid
        )
        .unwrap_err(),
        Error::InvalidLimits
    );
}

#[test]
fn material_only_and_empty_mesh_channels_preserve_their_declared_presence() {
    let attributes = CatmullClarkAttributes {
        face_materials: Some(vec![7, 11]),
        corner_uvs: vec![],
    };
    let result = run(&mesh(), &attributes, 1).unwrap();
    assert_eq!(
        result.attributes.face_materials,
        Some(vec![7, 7, 7, 7, 11, 11, 11, 11])
    );
    assert!(result.attributes.corner_uvs.is_empty());
    let empty = IndexedPolygonMesh {
        vertices: vec![],
        faces: vec![],
    };
    let attributes = CatmullClarkAttributes {
        face_materials: Some(vec![]),
        corner_uvs: vec![vec![]],
    };
    assert_eq!(run(&empty, &attributes, 1).unwrap().attributes, attributes);
}
