//! IGES 解析、构造和写出回归测试。

use super::*;
use alloc::vec;
use rcmg_core::XYZ;

#[test]
fn test_iges_file_creation() {
    let file = IgesFile::new();
    assert_eq!(file.entities().len(), 0);
    assert_eq!(file.header(), "");
}

#[test]
fn test_add_point() {
    let mut file = IgesFile::new();
    file.add_point(1, XYZ::new(1.0, 2.0, 3.0));

    assert_eq!(file.entities().len(), 1);
    match file.get_entity(1) {
        Some(IgesEntity::Point { coords, .. }) => {
            assert_eq!(*coords, XYZ::new(1.0, 2.0, 3.0));
        }
        _ => panic!("Expected Point entity"),
    }
}

#[test]
fn test_add_line() {
    let mut file = IgesFile::new();
    file.add_line(1, XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));

    assert_eq!(file.entities().len(), 1);
    match file.get_entity(1) {
        Some(IgesEntity::Line { start, end, .. }) => {
            assert_eq!(*start, XYZ::new(0.0, 0.0, 0.0));
            assert_eq!(*end, XYZ::new(1.0, 1.0, 1.0));
        }
        _ => panic!("Expected Line entity"),
    }
}

#[test]
fn test_add_circular_arc() {
    let mut file = IgesFile::new();
    file.add_circular_arc(
        1,
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    );

    assert_eq!(file.entities().len(), 1);
    match file.get_entity(1) {
        Some(IgesEntity::CircularArc {
            center, start, end, ..
        }) => {
            assert_eq!(*center, XYZ::new(0.0, 0.0, 0.0));
            assert_eq!(*start, XYZ::new(1.0, 0.0, 0.0));
            assert_eq!(*end, XYZ::new(0.0, 1.0, 0.0));
        }
        _ => panic!("Expected CircularArc entity"),
    }
}

#[test]
fn test_parse_empty_file() {
    let iges = "T      1\n";
    let file = IgesFile::parse(iges).unwrap();
    assert_eq!(file.entities().len(), 0);
}

#[test]
fn test_get_nonexistent_entity() {
    let file = IgesFile::new();
    assert!(file.get_entity(999).is_none());
}

#[test]
fn test_iges_export_point() {
    let mut file = IgesFile::new();
    file.add_point(1, XYZ::new(1.0, 2.0, 3.0));

    let output = file.export();
    assert!(output.contains("116,1,2,3;"));
}

#[test]
fn test_iges_export_line() {
    let mut file = IgesFile::new();
    file.add_line(1, XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));

    let output = file.export();
    assert!(output.contains("110,0,0,0,1,1,1;"));
}

#[test]
fn test_iges_export_nurbs_curve() {
    let mut file = IgesFile::new();
    file.add_nurbs_curve(
        1,
        2,
        vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(2.0, 0.0, 0.0),
        ],
        vec![1.0, 1.0, 1.0],
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        0.0,
        1.0,
    );

    let output = file.export();
    assert!(output.contains("126,2,2,0,0,1,0,"));
}

#[test]
fn test_iges_export_nurbs_surface() {
    let mut file = IgesFile::new();
    file.add_nurbs_surface(
        1,
        1,
        1,
        vec![
            vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
            vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
        ],
        vec![vec![1.0, 1.0], vec![1.0, 1.0]],
        vec![0.0, 0.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        (0.0, 1.0),
        (0.0, 1.0),
    );

    let output = file.export();
    assert!(output.contains("128,1,1,1,1,0,0,1,0,0,"));
}

#[test]
fn test_iges_roundtrip_point() {
    let mut file1 = IgesFile::new();
    file1.add_point(1, XYZ::new(1.0, 2.0, 3.0));

    let iges_data = file1.export();
    println!("Exported IGES:\n{}", iges_data);

    let file2 = IgesFile::parse(&iges_data).unwrap();
    println!("Parsed {} entities", file2.entities().len());

    for (seq, entity) in &file2.entities {
        println!("Entity {}: {:?}", seq, entity);
    }

    assert_eq!(file2.entities().len(), 1);
    match file2.get_entity(1) {
        Some(IgesEntity::Point { coords, .. }) => {
            assert!((coords.x - 1.0).abs() < 1e-6);
            assert!((coords.y - 2.0).abs() < 1e-6);
            assert!((coords.z - 3.0).abs() < 1e-6);
        }
        _ => panic!("Expected Point entity"),
    }
}

#[test]
fn test_iges_roundtrip_line() {
    let mut file1 = IgesFile::new();
    file1.add_line(1, XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));

    let iges_data = file1.export();
    let file2 = IgesFile::parse(&iges_data).unwrap();

    assert_eq!(file2.entities().len(), 1);
    match file2.get_entity(1) {
        Some(IgesEntity::Line { start, end, .. }) => {
            assert_eq!(*start, XYZ::new(0.0, 0.0, 0.0));
            assert_eq!(*end, XYZ::new(1.0, 1.0, 1.0));
        }
        _ => panic!("Expected Line entity"),
    }
}

#[test]
fn test_iges_roundtrip_nurbs_curve() {
    let mut file1 = IgesFile::new();
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let weights = vec![1.0, 1.0, 1.0];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];

    file1.add_nurbs_curve(
        1,
        2,
        control_points.clone(),
        weights.clone(),
        knots.clone(),
        0.0,
        1.0,
    );

    let iges_data = file1.export();
    let file2 = IgesFile::parse(&iges_data).unwrap();

    assert_eq!(file2.entities().len(), 1);
    match file2.get_entity(1) {
        Some(IgesEntity::NurbsCurve {
            degree,
            num_control_points,
            control_points: cp,
            weights: w,
            knots: k,
            ..
        }) => {
            assert_eq!(*degree, 2);
            assert_eq!(*num_control_points, 3);
            assert_eq!(cp.len(), 3);
            assert_eq!(w.len(), 3);
            assert_eq!(k.len(), 6);
        }
        _ => panic!("Expected NurbsCurve entity"),
    }
}

#[test]
fn test_iges_multiple_entities() {
    let mut file = IgesFile::new();
    file.add_point(1, XYZ::new(0.0, 0.0, 0.0));
    file.add_line(2, XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0));
    file.add_circular_arc(
        3,
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    );

    let output = file.export();
    assert!(output.contains("116,"));
    assert!(output.contains("110,"));
    assert!(output.contains("100,"));

    let file2 = IgesFile::parse(&output).unwrap();
    assert_eq!(file2.entities().len(), 3);
}

#[test]
fn test_iges_export_plane() {
    let mut file = IgesFile::new();
    file.add_plane(1, 0.0, 0.0, 1.0, 0.0, None);

    let output = file.export();
    assert!(output.contains("108,0,0,1,0;"));
}

#[test]
fn test_iges_export_cylindrical_surface() {
    let mut file = IgesFile::new();
    file.add_cylindrical_surface(1, XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0), 5.0);

    let output = file.export();
    assert!(output.contains("192,"));
}

#[test]
fn test_iges_export_spherical_surface() {
    let mut file = IgesFile::new();
    file.add_spherical_surface(1, XYZ::new(0.0, 0.0, 0.0), 10.0);

    let output = file.export();
    assert!(output.contains("196,0,0,0,10;"));
}
