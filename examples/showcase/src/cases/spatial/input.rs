use crate::model::{Label, Output, Path, Point, line, xyz};
use rcmg_core::XYZ;
use rcmg_geometry::AABB;
use serde_json::{Value, json};

/// 有界显示输入，不推断或求解几何；空间内核继续使用原XYZ/AABB合同。
pub fn rows(v: &Value, key: &str, width: usize) -> Result<Vec<Vec<f64>>, String> {
    let rows = v[key].as_array().ok_or("Missing rows")?;
    if rows.is_empty() || rows.len() > 32 {
        return Err("Expected 1..32 rows".into());
    }
    rows.iter()
        .map(|row| crate::model::array64(&json!({"row":row}), "row", width))
        .collect()
}
pub fn point(v: &[f64]) -> XYZ<f32> {
    XYZ::new(v[0] as f32, v[1] as f32, v[2] as f32)
}
pub fn aabb(v: &[f64]) -> Result<AABB, String> {
    if (0..3).any(|i| v[i] > v[i + 3]) {
        return Err("Reversed bounds".into());
    }
    Ok(AABB::from_min_max(point(v), point(&v[3..])))
}
pub fn boxes(v: &Value) -> Result<Vec<(usize, AABB)>, String> {
    rows(v, "boxes", 6)?
        .iter()
        .enumerate()
        .map(|(i, row)| Ok((i, aabb(row)?)))
        .collect()
}
pub fn ids(ids: Vec<&usize>) -> Vec<usize> {
    let mut ids: Vec<_> = ids.into_iter().copied().collect();
    ids.sort_unstable();
    ids
}
pub fn marker(p: Point, color: &'static str) -> Vec<Path> {
    (0..3)
        .map(|axis| {
            let mut a = p;
            let mut b = p;
            a[axis] -= 0.06;
            b[axis] += 0.06;
            line(vec![a, b], color)
        })
        .collect()
}
pub fn box_lines(b: AABB, color: &'static str) -> Vec<Path> {
    let lo = xyz(b.min);
    let hi = xyz(b.max);
    let corners: Vec<_> = (0..8)
        .map(|mask| {
            std::array::from_fn(|axis| {
                if mask & (1 << axis) == 0 {
                    lo[axis]
                } else {
                    hi[axis]
                }
            })
        })
        .collect();
    (0..8)
        .flat_map(|i| {
            (0..3).filter_map(move |axis| (i & (1 << axis) == 0).then_some((i, i | (1 << axis))))
        })
        .map(|(a, b)| line(vec![corners[a], corners[b]], color))
        .collect()
}
pub fn scene(summary: Value, entries: &[(usize, AABB)], query: AABB, hits: &[usize]) -> Output {
    let mut paths = box_lines(query, "#e38a16");
    let mut labels = vec![];
    for (id, b) in entries {
        paths.extend(box_lines(
            *b,
            if hits.contains(id) {
                "#00a878"
            } else {
                "#7b8296"
            },
        ));
        labels.push(Label {
            point: xyz(b.min),
            text: id.to_string(),
        });
    }
    Output::mesh(summary, vec![], paths).with_labels(labels)
}
