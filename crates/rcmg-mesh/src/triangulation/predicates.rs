//! 原方向、相交与绕数适配；数值正文逐字搬迁，不新增谓词。
use super::boundary::{MetricBoundary, PolygonBoundaryPolicy};
use super::{PlanarPolygonVertex, PolygonTriangulationError};
use rcmg_geometry::{PredicateError, PredicateSign, WindingError, orient2d_sign, winding_number};

// 桥与对角线共用同一四次方向证书；调用方分别保留既有端点政策。
fn segment_sides(
    a: [f64; 2],
    b: [f64; 2],
    c: [f64; 2],
    d: [f64; 2],
) -> Result<[i8; 4], PolygonTriangulationError> {
    Ok([
        orientation(a, b, c)?,
        orientation(a, b, d)?,
        orientation(c, d, a)?,
        orientation(c, d, b)?,
    ])
}

/// 桥不能沿已有边重叠，也不能穿过未作为桥端点的现有顶点。
/// 单点共享端点仍保留原距离容差豁免；先检查重叠，不能整条豁免共端点边。
pub(super) fn bridge_conflicts_with_edge(
    a: [f64; 2],
    b: [f64; 2],
    c: [f64; 2],
    d: [f64; 2],
    tolerance: f64,
) -> Result<bool, PolygonTriangulationError> {
    bridge_conflicts_with_edge_for::<MetricBoundary>(a, b, c, d, tolerance)
}

// 普通孔桥按P选择共享点身份；原ear/touch/diag继续走上方兼容入口，不改原策略。
pub(super) fn bridge_conflicts_with_edge_for<P: PolygonBoundaryPolicy>(
    a: [f64; 2],
    b: [f64; 2],
    c: [f64; 2],
    d: [f64; 2],
    tolerance: f64,
) -> Result<bool, PolygonTriangulationError> {
    // 精确区间证书不作差/乘除，不以近似距离豁免重叠；非有限值交回原谓词。
    if [a, b, c, d].into_iter().flatten().all(f64::is_finite)
        && boxes_separate_or_share_only_endpoint(a, b, c, d)
    {
        return Ok(false);
    }
    let [ab_c, ab_d, cd_a, cd_b] = segment_sides(a, b, c, d)?;
    if ab_c == 0 && ab_d == 0 {
        let axis = usize::from(a[0] == b[0]);
        let overlap_start = a[axis].min(b[axis]).max(c[axis].min(d[axis]));
        let overlap_end = a[axis].max(b[axis]).min(c[axis].max(d[axis]));
        if overlap_start < overlap_end {
            return Ok(true);
        }
    }
    let c_shared = if P::CERTIFIED_F32 {
        [a, b].contains(&c)
    } else {
        same_any(c, [a, b], tolerance)
    };
    let d_shared = if P::CERTIFIED_F32 {
        [a, b].contains(&d)
    } else {
        same_any(d, [a, b], tolerance)
    };
    if (!c_shared && ab_c == 0 && within_open_bounds(a, b, c))
        || (!d_shared && ab_d == 0 && within_open_bounds(a, b, d))
    {
        return Ok(true);
    }
    Ok(!c_shared && !d_shared && ab_c * ab_d < 0 && cd_a * cd_b < 0)
}

// 任一投影严格分离则线段不交。若某投影仅点交且至少一段在该轴非恒定，
// 该段上交点只能是唯一端点；存在精确共同端点时，因此只可能是该允许的端点。
fn boxes_separate_or_share_only_endpoint(
    a: [f64; 2],
    b: [f64; 2],
    c: [f64; 2],
    d: [f64; 2],
) -> bool {
    let shared_endpoint = a == c || a == d || b == c || b == d;
    let mut endpoint_only = false;
    for axis in 0..2 {
        let start = a[axis].min(b[axis]).max(c[axis].min(d[axis]));
        let end = a[axis].max(b[axis]).min(c[axis].max(d[axis]));
        if start > end {
            return true;
        }
        if shared_endpoint && start == end && (a[axis] != b[axis] || c[axis] != d[axis]) {
            endpoint_only = true;
        }
    }
    endpoint_only
}

fn within_open_bounds(a: [f64; 2], b: [f64; 2], point: [f64; 2]) -> bool {
    point != a
        && point != b
        && (0..2)
            .all(|axis| point[axis] >= a[axis].min(b[axis]) && point[axis] <= a[axis].max(b[axis]))
}

pub(super) fn point_in_polygon<T>(
    point: [f64; 2],
    ring: &[PlanarPolygonVertex<T>],
) -> Result<bool, PolygonTriangulationError> {
    winding_number(point, ring.iter().map(|vertex| vertex.point))
        .map(|result| result.count != 0)
        .map_err(map_winding_error)
}

pub(super) fn map_winding_error(error: WindingError) -> PolygonTriangulationError {
    match error {
        WindingError::Predicate(error) => map_predicate_error(error),
        WindingError::CountOverflow => PolygonTriangulationError::NumericalFailure,
    }
}

pub(super) fn map_predicate_error(error: PredicateError) -> PolygonTriangulationError {
    if error == PredicateError::NonFiniteInput {
        PolygonTriangulationError::NonFiniteInput
    } else {
        PolygonTriangulationError::NumericalFailure
    }
}

pub(super) fn orientation(
    a: [f64; 2],
    b: [f64; 2],
    c: [f64; 2],
) -> Result<i8, PolygonTriangulationError> {
    let result = orient2d_sign(a, b, c).map_err(map_predicate_error)?;
    Ok(match result.sign {
        PredicateSign::Negative => -1,
        PredicateSign::Zero => 0,
        PredicateSign::Positive => 1,
    })
}

pub(super) fn same_any<const N: usize>(
    point: [f64; 2],
    others: [[f64; 2]; N],
    tolerance: f64,
) -> bool {
    others
        .into_iter()
        .any(|other| distance2(point, other) <= tolerance * tolerance)
}

pub(super) fn distance2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}

#[cfg(test)]
#[path = "bridge_broadphase_tests.rs"]
mod bridge_broadphase_tests;
