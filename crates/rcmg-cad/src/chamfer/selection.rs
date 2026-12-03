//! 显式角点选择和兼容边邻接解析。

use alloc::{collections::{BTreeMap, BTreeSet}, vec::Vec};
use rcmg_core::{RcmgError, Result, XYZ};

use super::{ChamferParams, chamfer_edge};

/// 一个有序倒角角点引用。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChamferCorner {
    /// 前驱顶点索引。
    pub previous: usize,
    /// 角点顶点索引。
    pub corner: usize,
    /// 后继顶点索引。
    pub next: usize,
}

/// 带来源引用的倒角结果。
#[derive(Debug, Clone, PartialEq)]
pub struct ChamferedCorner {
    /// 来源角点。
    pub source: ChamferCorner,
    /// 从前驱点到后继点的离散轮廓。
    pub profile: Vec<XYZ<f32>>,
}

/// 对显式有序角点集合执行批量倒角。
pub fn chamfer_corners(
    vertices: &[XYZ<f32>],
    corners: &[ChamferCorner],
    params: &ChamferParams,
) -> Result<Vec<ChamferedCorner>> {
    corners
        .iter()
        .copied()
        .map(|source| {
            if [source.previous, source.corner, source.next]
                .into_iter()
                .any(|index| index >= vertices.len())
            {
                return Err(RcmgError::InvalidReference);
            }
            if source.previous == source.corner
                || source.corner == source.next
                || source.previous == source.next
            {
                return Err(RcmgError::InvalidGeometry("倒角角点引用必须互不相同".into()));
            }
            Ok(ChamferedCorner {
                source,
                profile: chamfer_edge(
                    vertices[source.previous],
                    vertices[source.corner],
                    vertices[source.next],
                    params,
                )?,
            })
        })
        .collect()
}

/// 从无向边邻接图解析度为二的角点并执行倒角。
///
/// 新代码应优先使用 [`chamfer_corners`] 提供明确方向。该兼容入口拒绝分支顶点和无法
/// 构成角点的孤立边，不再使用虚假的重复第三点。
pub fn chamfer_edges(
    vertices: &[XYZ<f32>],
    edges: &[(usize, usize)],
    params: &ChamferParams,
) -> Result<Vec<XYZ<f32>>> {
    if edges.is_empty() {
        return Ok(Vec::new());
    }
    let mut adjacency = BTreeMap::<usize, BTreeSet<usize>>::new();
    for &(first, second) in edges {
        if first >= vertices.len() || second >= vertices.len() {
            return Err(RcmgError::InvalidReference);
        }
        if first == second {
            return Err(RcmgError::InvalidGeometry("倒角边不能是自环".into()));
        }
        adjacency.entry(first).or_default().insert(second);
        adjacency.entry(second).or_default().insert(first);
    }
    if adjacency.values().any(|neighbors| neighbors.len() > 2) {
        return Err(RcmgError::InvalidGeometry("分支边选择无法确定唯一倒角方向".into()));
    }
    let corners = adjacency
        .iter()
        .filter_map(|(&corner, neighbors)| {
            let mut neighbors = neighbors.iter().copied();
            let previous = neighbors.next()?;
            let next = neighbors.next()?;
            Some(ChamferCorner { previous, corner, next })
        })
        .collect::<Vec<_>>();
    if corners.is_empty() {
        return Err(RcmgError::InvalidGeometry("所选边不能形成任何倒角角点".into()));
    }
    Ok(chamfer_corners(vertices, &corners, params)?
        .into_iter()
        .flat_map(|corner| corner.profile)
        .collect())
}
