//! 随原唯一耳切传播边界来源；不从输出坐标反找边、不标孔桥或内部对角线。
use super::control::charge;
use super::{
    PlanarPolygonVertex, PolygonTriangulationError, PolygonTriangulationOptions, PolygonWorkError,
    triangulate_planar_polygon_with_work,
};
use alloc::vec::Vec;
use core::convert::Infallible;

/// 一条输入环段的确定性来源；环0为外环，1..为调用者原孔序。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PolygonBoundarySide {
    /// 原输入环编号，不受孔排序或桥接改变。
    pub ring: usize,
    /// 原环中从该顶点到下一顶点的段编号。
    pub segment: usize,
    /// 输出三角侧相对原输入环段反向。
    pub reversed: bool,
}

impl PolygonBoundarySide {
    /// 依据原输入环的连续序号识别有向边；跨环、内部对角线和非法序号均无来源。
    pub fn between(a_ring: usize, a: usize, b_ring: usize, b: usize, count: usize) -> Option<Self> {
        if a_ring != b_ring || a >= count || b >= count || count < 3 {
            return None;
        }
        if (a + 1) % count == b {
            Some(Self {
                ring: a_ring,
                segment: a,
                reversed: false,
            })
        } else if (b + 1) % count == a {
            Some(Self {
                ring: a_ring,
                segment: b,
                reversed: true,
            })
        } else {
            None
        }
    }
}

/// 原三角化的同次payload和边界来源；`side[i]`为与`corner[i]`相对的侧。
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonBoundaryTriangle<T> {
    /// 与旧入口完全同序的三个payload。
    pub corners: [T; 3],
    /// 原环段才有来源；孔桥、剖分对角和其它内部侧为None。
    pub sides: [Option<PolygonBoundarySide>; 3],
}

#[derive(Clone)]
struct Corner<T> {
    ring: usize,
    index: usize,
    value: T,
}

/// 三角化并保留环段身份；仍只调用原唯一二维三角化正文一次。
pub fn triangulate_planar_polygon_with_provenance<T: Clone>(
    outer: &[PlanarPolygonVertex<T>],
    holes: &[Vec<PlanarPolygonVertex<T>>],
    options: PolygonTriangulationOptions,
) -> Result<Vec<PolygonBoundaryTriangle<T>>, PolygonTriangulationError> {
    match triangulate_planar_polygon_with_provenance_and_work(outer, holes, options, &mut |_| {
        Ok::<(), Infallible>(())
    }) {
        Ok(result) => Ok(result),
        Err(PolygonWorkError::Geometry(error)) => Err(error),
        Err(PolygonWorkError::Stopped(error)) => match error {},
    }
}

/// 借同一工作回调收取来源封装/输出投影项；不拥有另一预算或几何容差。
pub fn triangulate_planar_polygon_with_provenance_and_work<T: Clone, E>(
    outer: &[PlanarPolygonVertex<T>],
    holes: &[Vec<PlanarPolygonVertex<T>>],
    options: PolygonTriangulationOptions,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<PolygonBoundaryTriangle<T>>, PolygonWorkError<E>> {
    let tag = |vertices: &[PlanarPolygonVertex<T>], ring, work: &mut _| {
        charge(work, vertices.len())?;
        Ok::<_, PolygonWorkError<E>>(
            vertices
                .iter()
                .enumerate()
                .map(|(index, vertex)| PlanarPolygonVertex {
                    point: vertex.point,
                    payload: Corner {
                        ring,
                        index,
                        value: vertex.payload.clone(),
                    },
                })
                .collect::<Vec<_>>(),
        )
    };
    let tagged_outer = tag(outer, 0, work)?;
    let tagged_holes = holes
        .iter()
        .enumerate()
        .map(|(index, ring)| tag(ring, index + 1, work))
        .collect::<Result<Vec<_>, _>>()?;
    let triangles =
        triangulate_planar_polygon_with_work(&tagged_outer, &tagged_holes, options, work)?;
    let lengths = core::iter::once(outer.len())
        .chain(holes.iter().map(Vec::len))
        .collect::<Vec<_>>();
    triangles
        .into_iter()
        .map(|triangle| {
            charge(work, 3)?;
            let sides = core::array::from_fn(|opposite| {
                let a = &triangle[(opposite + 1) % 3];
                let b = &triangle[(opposite + 2) % 3];
                PolygonBoundarySide::between(a.ring, a.index, b.ring, b.index, lengths[a.ring])
            });
            Ok(PolygonBoundaryTriangle {
                corners: triangle.map(|p| p.value),
                sides,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
