//! 独立 Rust 消费者：同一 facade 在 native 与 wasm 上使用原距离/多孔三角化内核。
use rcmg::{
    core::XYZ,
    geometry::{
        mesh::{PlanarPolygonVertex, PolygonTriangulationOptions, triangulate_planar_polygon},
        primitives::segment_pair::closest_segment_pair_checked,
    },
    numerics::scalar::Tolerance,
};

/// 示例使用无量纲坐标；业务应统一坐标和长度容差的单位。
#[derive(Debug)]
pub struct ConsumerReport {
    /// 两条平行线段的真实平方距离区间。
    pub squared_distance: [f64; 2],
    /// 带一个孔的方形材料域输出三角形数。
    pub triangles: usize,
    /// 独立面积 oracle 的结果，应为 16 - 4 = 12。
    pub area: f64,
}

/// 调用已存在的公共核；不包含平台 IO 或宿主状态。
pub fn run_contract() -> Result<ConsumerReport, String> {
    let tolerance =
        Tolerance::new(1e-6, 1e-12, 1e-8, 1e-10).map_err(|error| format!("{error:?}"))?;
    let pair = closest_segment_pair_checked(
        XYZ::new(0., 0., 0.),
        XYZ::new(1., 0., 0.),
        XYZ::new(0., 2., 0.),
        XYZ::new(1., 2., 0.),
        tolerance,
    )
    .map_err(|error| error.to_string())?;
    let points = [
        [0., 0.],
        [4., 0.],
        [4., 4.],
        [0., 4.],
        [1., 1.],
        [1., 3.],
        [3., 3.],
        [3., 1.],
    ];
    let vertices: Vec<_> = points
        .iter()
        .enumerate()
        .map(|(payload, &point)| PlanarPolygonVertex { point, payload })
        .collect();
    let triangles = triangulate_planar_polygon(
        &vertices[..4],
        &[vertices[4..].to_vec()],
        PolygonTriangulationOptions {
            distance_tolerance: 1e-9,
        },
    )
    .map_err(|error| error.to_string())?;
    // 消费者用解析面积核对结果，不重写三角化算法。
    let mut area = 0.0;
    for triangle in &triangles {
        let [a, b, c] = triangle.map(|index| points[index]);
        let signed = ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / 2.;
        if signed <= 0.0 {
            return Err("三角形绕序不正确".into());
        }
        area += signed;
    }
    let range = [
        pair.minimum_squared_distance.lower(),
        pair.minimum_squared_distance.upper(),
    ];
    if !(range[0] <= 4.0 && range[1] >= 4.0 && triangles.len() == 8 && area == 12.0) {
        return Err("距离或材料域未通过解析核对".into());
    }
    Ok(ConsumerReport {
        squared_distance: range,
        triangles: triangles.len(),
        area,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn external_consumer_uses_algorithm_feature() {
        super::run_contract().unwrap();
    }
}
