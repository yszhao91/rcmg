//! 只构造可重放作者输入；室内墙面/地面与解析地标不是算法替身。
use rcmg_core::XYZ;
pub(super) fn cloud(shape: &str, scale: f64, layers: usize) -> Result<Vec<XYZ<f64>>, String> {
    if shape == "landmarks" {
        return Ok(landmarks(scale, layers));
    }
    if shape != "room" {
        return Err("Unknown point cloud shape".into());
    }
    let mut points = Vec::new();
    for i in 0..=layers {
        for j in 0..=layers {
            let u = i as f64 / layers as f64;
            let v = j as f64 / layers as f64;
            // 三个相交平面保留共同边点；原始采样身份不焊接。
            points.extend(
                [
                    XYZ::new(4. * u, 3. * v, 0.),
                    XYZ::new(4. * u, 3., 2.5 * v),
                    XYZ::new(0., 3. * u, 2.5 * v),
                ]
                .map(|p| p * scale),
            );
        }
    }
    Ok(points)
}
fn landmarks(scale: f64, layers: usize) -> Vec<XYZ<f64>> {
    let mut points = Vec::new();
    for center in [
        [0., 0., 0.],
        [3., 0., 0.],
        [0., 4., 0.],
        [0., 0., 5.],
        [3., 4., 2.],
    ] {
        for j in 1..=layers {
            for axis in 0..3 {
                for sign in [-1., 1.] {
                    let mut p = center;
                    p[axis] += sign * j as f64 * [0.013, 0.017, 0.021][axis];
                    points.push(XYZ::new(p[0], p[1], p[2]) * scale);
                }
            }
        }
    }
    points
}
