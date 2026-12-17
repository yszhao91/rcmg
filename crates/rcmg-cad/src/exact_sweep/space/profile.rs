//! 截面贯穿全部拐点。按每个拐点的轴线切边，跨角仍使用统一的边号和顶点。
use super::*;
use alloc::vec;

pub(super) struct Section {
    pub points: Vec<Local>,
    pub next: Vec<usize>,
    pub rings: Vec<core::ops::Range<usize>>,
}
pub(super) fn prepare(input: &[Polygon2<f64>], plan: &plan::Plan, tol: f64) -> ResultOf<Section> {
    if input.is_empty() || input.iter().any(|p| p.vertex_count() < 3) {
        return Err("轮廓缺失或退化");
    }
    let count = plan.bends.len() + 1;
    let max = 100_000 / count;
    if input.iter().map(Polygon2::vertex_count).sum::<usize>() > max {
        return Err("截面路径组合超出站点预算");
    }
    let ring = crate::sweep::normalized(input, crate::sweep::JoinedSweepError::InvalidProfile)
        .map_err(|_| "截面须为无自交与接触、无嵌套岛的单个材料域")?;
    let mut section = Section {
        points: Vec::new(),
        next: Vec::new(),
        rings: Vec::new(),
    };
    for contour in core::iter::once(&ring.outer).chain(&ring.holes) {
        let first = section.points.len();
        let v = &contour.polygon.vertices;
        for (&a, &b) in v.iter().zip(v.iter().cycle().skip(1)) {
            let length = (b - a).length_squared().sqrt();
            if !length.is_finite() || length <= tol {
                return Err("截面边小于建模容差");
            }
            let mut splits = vec![0.];
            for bend in plan.bends.iter().filter(|b| b.split()) {
                let (x, y) = (a.dot(bend.radial), b.dot(bend.radial));
                if (x > tol && y < -tol) || (x < -tol && y > tol) {
                    splits.push(x / (x - y));
                }
            }
            splits.sort_by(f64::total_cmp);
            splits.dedup_by(|x, y| (*x - *y).abs() * length <= tol);
            for t in splits {
                if section.points.len() >= max {
                    return Err("空间折线展开超出站点预算");
                }
                section.points.push(a + (b - a) * t);
                section.next.push(section.points.len());
            }
        }
        let last = section.points.len();
        section.next[last - 1] = first;
        section.rings.push(first..last);
    }
    Ok(section)
}
