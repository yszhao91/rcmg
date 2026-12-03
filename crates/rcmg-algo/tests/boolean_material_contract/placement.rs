//! 非轴对齐刚体变换与尺度回归；在还原到解析盒坐标后核对材料域。
use super::*;

#[test]
fn transformed_nested_xor_preserves_cavity_and_material_occupancy() {
    let outer = BoxSolid {
        low: [-2.0; 3],
        high: [2.0; 3],
    };
    let inner = BoxSolid {
        low: [-1.0; 3],
        high: [1.0; 3],
    };
    for scale in [0.5_f32, 2.0] {
        let forward = |p: XYZ<f32>| {
            XYZ::new(
                (0.6 * p.x - 0.8 * p.y) * scale + 8.0,
                (0.8 * p.x + 0.6 * p.y) * scale - 4.0,
                p.z * scale + 2.0,
            )
        };
        let inverse = |p: XYZ<f32>| {
            let x = (p.x - 8.0) / scale;
            let y = (p.y + 4.0) / scale;
            XYZ::new(0.6 * x + 0.8 * y, -0.8 * x + 0.6 * y, (p.z - 2.0) / scale)
        };
        let transform = |solid: BoxSolid| {
            solid
                .triangles()
                .into_iter()
                .map(|triangle| {
                    let [a, b, c] = triangle.vertices.map(forward);
                    Triangle::new(a, b, c)
                })
                .collect()
        };
        let result = BooleanEngine::new(1e-5 * scale)
            .execute(
                transform(outer),
                transform(inner),
                BooleanOp::SymmetricDifference,
            )
            .unwrap();
        let restored: Vec<_> = result
            .triangles
            .into_iter()
            .map(|triangle| {
                let [a, b, c] = triangle.vertices.map(inverse);
                Triangle::new(a, b, c)
            })
            .collect();
        winding::verify(&restored, |point| {
            outer.contains(point) != inner.contains(point)
        });
        let volume: f64 = restored
            .iter()
            .map(|triangle| {
                let [a, b, c] = triangle
                    .vertices
                    .map(|p| XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z)));
                a.dot(b.cross(c)) / 6.0
            })
            .sum();
        assert!(
            (volume - 56.0).abs() < 2e-4,
            "scale={scale}, volume={volume}"
        );
    }
}
