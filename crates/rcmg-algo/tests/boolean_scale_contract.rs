//! 仅验证布尔输入、清理和真实BSP的尺度合同；关闭关联拓扑以隔离二次清理。
use rcmg_algo::boolean::{BooleanEngine, BooleanError, Triangle};
use rcmg_core::XYZ;
use rcmg_topo::BooleanOp;

#[test]
fn invalid_tolerance_is_not_silently_replaced_by_a_successful_configuration() {
    let source = Triangle::new(XYZ::ZERO, XYZ::new(1., 0., 0.), XYZ::new(0., 1., 0.));
    for tolerance in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1., 0.] {
        let engine = BooleanEngine::new(tolerance).with_topology_rebuild(false);
        assert!(matches!(
            engine.execute(vec![source], Vec::new(), BooleanOp::Union),
            Err(BooleanError::InvalidGeometry)
        ));
    }
    // 合法正值的旧下限保留；本片不静默扩大原产品支持的长度精度。
    assert_eq!(BooleanEngine::new(1e-10).tolerance, 1e-8);
}

#[derive(Clone, Copy)]
struct BoxSolid {
    origin: XYZ<f32>,
    side: f32,
}

impl BoxSolid {
    fn triangles(self) -> Vec<Triangle> {
        let points = [
            [0., 0., 0.],
            [1., 0., 0.],
            [1., 1., 0.],
            [0., 1., 0.],
            [0., 0., 1.],
            [1., 0., 1.],
            [1., 1., 1.],
            [0., 1., 1.],
        ]
        .map(|p| self.origin + XYZ::new(p[0], p[1], p[2]) * self.side);
        // 固定外向六面；不借用被测BSP或重建器生成oracle。
        [
            [0, 3, 2, 1],
            [4, 5, 6, 7],
            [0, 1, 5, 4],
            [3, 7, 6, 2],
            [0, 4, 7, 3],
            [1, 2, 6, 5],
        ]
        .into_iter()
        .flat_map(|[a, b, c, d]| {
            [
                Triangle::new(points[a], points[b], points[c]),
                Triangle::new(points[a], points[c], points[d]),
            ]
        })
        .collect()
    }

    fn contains(self, point: XYZ<f64>) -> bool {
        let origin = wide(self.origin);
        let side = f64::from(self.side);
        [point.x - origin.x, point.y - origin.y, point.z - origin.z]
            .into_iter()
            .all(|value| value > 0. && value < side)
    }
}

fn wide(point: XYZ<f32>) -> XYZ<f64> {
    XYZ::new(f64::from(point.x), f64::from(point.y), f64::from(point.z))
}

fn assert_identity(input: Vec<Triangle>, tolerance: f32) {
    for op in [
        BooleanOp::Union,
        BooleanOp::Difference,
        BooleanOp::SymmetricDifference,
    ] {
        let result = BooleanEngine::new(tolerance)
            .with_topology_rebuild(false)
            .execute(input.clone(), vec![], op)
            .unwrap_or_else(|error| {
                panic!("合法尺度的空集恒等失败：tol={tolerance}, {op:?}, {error}")
            });
        assert!(result.mesh.is_none(), "本片不测试Topo二次清理");
        assert_eq!(result.triangles.len(), input.len());
        for (actual, original) in result.triangles.iter().zip(&input) {
            assert_eq!(actual.vertices, original.vertices);
        }
        assert_eq!(result.diagnostics.removed_degenerate, 0);
        assert_eq!(result.diagnostics.removed_duplicate, 0);
        assert_eq!(result.diagnostics.removed_internal, 0);
    }
}

#[test]
fn legal_large_length_tolerance_does_not_reject_unit_normals() {
    // 模型边长远大于长度容差；单位法向与模型长度不可作平方比较。
    let solid = BoxSolid {
        origin: XYZ::new(4096., -2048., 1024.),
        side: 1024.,
    };
    for tolerance in [1., 8.] {
        assert_identity(solid.triangles(), tolerance);
    }
}

#[test]
fn tiny_nonzero_face_survives_empty_set_identity() {
    // 原公开入口支持单面的空集恒等；边长大于容差，无共线或焊接重合。
    let face = Triangle::new(XYZ::ZERO, XYZ::new(2e-7, 0., 0.), XYZ::new(0., 3e-7, 0.));
    assert_identity(vec![face], 1e-8);
}

fn occupied(a: BoxSolid, b: BoxSolid, op: BooleanOp, point: XYZ<f64>) -> bool {
    match op {
        BooleanOp::Union => a.contains(point) || b.contains(point),
        BooleanOp::Intersection => a.contains(point) && b.contains(point),
        BooleanOp::Difference => a.contains(point) && !b.contains(point),
        BooleanOp::SymmetricDifference => a.contains(point) != b.contains(point),
    }
}

fn verify_disjoint_bsp(side: f32, tolerance: f32) {
    let a = BoxSolid {
        origin: XYZ::ZERO,
        side,
    };
    let b = BoxSolid {
        origin: XYZ::new(3. * side, 0., 0.),
        side,
    };
    for (op, volume_factor) in [
        (BooleanOp::Union, 2.),
        (BooleanOp::Intersection, 0.),
        (BooleanOp::Difference, 1.),
        (BooleanOp::SymmetricDifference, 2.),
    ] {
        // 两个非空闭合体迫使公共入口构建并遍历双方BSP，不能走空集捷径。
        let result = BooleanEngine::new(tolerance)
            .with_topology_rebuild(false)
            .execute(a.triangles(), b.triangles(), op)
            .unwrap_or_else(|error| panic!("小闭合体BSP失败：side={side}, {op:?}, {error}"));
        let mut volume = 0.;
        for triangle in &result.triangles {
            let [p, q, r] = triangle.vertices.map(wide);
            assert!(
                [p, q, r]
                    .into_iter()
                    .all(|v| [v.x, v.y, v.z].into_iter().all(f64::is_finite))
            );
            volume += p.dot(q.cross(r)) / 6.;
            let raw = (q - p).cross(r - p);
            assert!(raw.length() > 0., "不应发布零面积片");
            let normal = raw / raw.length();
            let center = (p + q + r) / 3.;
            let offset = normal * (f64::from(side) * 0.05);
            assert!(occupied(a, b, op, center - offset), "{op:?}内侧必须有材料");
            assert!(!occupied(a, b, op, center + offset), "{op:?}外侧必须无材料");
        }
        let unit_volume = f64::from(side).powi(3);
        assert!(
            (volume - volume_factor * unit_volume).abs() <= unit_volume * 1e-5,
            "{op:?}体积错误：actual={volume}, side={side}"
        );
        assert_eq!(result.triangles.is_empty(), volume_factor == 0.);
    }
}

#[test]
fn ordinary_disjoint_closed_boxes_are_bsp_positive_control() {
    verify_disjoint_bsp(1., 1e-6);
}

#[test]
fn tiny_disjoint_closed_boxes_keep_material_through_real_bsp() {
    // 2^-18面面积仍过现cleanup门，但Spatial的固定cross²阈值会误删建树输入。
    verify_disjoint_bsp(2_f32.powi(-18), 1e-8);
}
