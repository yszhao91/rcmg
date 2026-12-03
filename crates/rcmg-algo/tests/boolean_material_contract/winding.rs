//! 固定空间探点的独立立体角积分，与被测平面BSP分类无关。
use rcmg_algo::boolean::Triangle;
use rcmg_core::XYZ;

pub(super) fn verify(triangles: &[Triangle], occupied: impl Fn(XYZ<f32>) -> bool) {
    // 刻意避开测试盒的所有坐标面，包含内腔、仅A、仅B、重叠与外部区域。
    let coordinates = [-2.37, -1.37, -0.37, 0.13, 0.71, 1.31, 2.71, 3.71];
    for x in coordinates {
        for y in coordinates {
            for z in coordinates {
                let point = XYZ::new(x, y, z);
                let mut angle = 0.0_f64;
                for triangle in triangles {
                    let vectors = triangle.vertices.map(|vertex| {
                        XYZ::new(
                            f64::from(vertex.x) - f64::from(x),
                            f64::from(vertex.y) - f64::from(y),
                            f64::from(vertex.z) - f64::from(z),
                        )
                    });
                    let [a, b, c] = vectors;
                    let [la, lb, lc] = vectors.map(|vector| vector.length());
                    let determinant = a.dot(b.cross(c));
                    let denominator = la * lb * lc + a.dot(b) * lc + b.dot(c) * la + c.dot(a) * lb;
                    angle += 2.0 * determinant.atan2(denominator);
                }
                let winding = angle / (4.0 * core::f64::consts::PI);
                let expected = if occupied(point) { 1.0 } else { 0.0 };
                assert!(
                    (winding - expected).abs() < 1e-5,
                    "point={point:?}, winding={winding}, expected={expected}"
                );
            }
        }
    }
}
