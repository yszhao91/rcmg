//! 凸半平面逐次裁剪，临时顶点保原约束交点证明，避免舍入反馈。
use super::clip_types::*;
use alloc::{vec, vec::Vec};
use rcmg_core::XY;
use rcmg_geometry::{
    Polygon2,
    certified_predicates::{
        HalfPlane2 as H, HalfPlaneIntersection as Intersection, PredicateSign as S,
    },
};

struct Vertex {
    proof: Intersection,
    incoming: usize,
}
struct Budget<F> {
    count: usize,
    options: HalfPlaneClipOptions,
    control: F,
}
impl<F: FnMut(usize) -> bool> Budget<F> {
    fn add(&mut self, n: usize) -> Result<(), HalfPlaneClipError> {
        self.count = self
            .count
            .checked_add(n)
            .ok_or(HalfPlaneClipError::BudgetExceeded)?;
        if self.count > self.options.max_work {
            return Err(HalfPlaneClipError::BudgetExceeded);
        }
        if !(self.control)(self.count) {
            return Err(HalfPlaneClipError::Cancelled);
        }
        Ok(())
    }
    fn push(&mut self, output: &mut Vec<Vertex>, v: Vertex) -> Result<(), HalfPlaneClipError> {
        self.add(1)?;
        if output.len() >= self.options.max_vertices {
            return Err(HalfPlaneClipError::BudgetExceeded);
        }
        output.push(v);
        Ok(())
    }
}
/// 初始轴对齐框与全部闭半平面的正面积交集。bounds为[min,max]，m；
/// 零宽/高框为空材料，倒置/非有限拒绝。输出为带包围的舍入轮廓。
/// 全程按原约束判侧；取消/预算/构造失败不返回部分结果。
/// 复杂度O(各轮实际顶点总数)，非凸/孔域继续使用同Owner的polygon_boolean。
pub fn clip_halfplanes_to_box(
    bounds: [XY<f64>; 2],
    planes: &[H],
    options: HalfPlaneClipOptions,
    control: impl FnMut(usize) -> bool,
) -> Result<HalfPlaneClip, HalfPlaneClipError> {
    let [min, max] = bounds;
    if ![min.x, min.y, max.x, max.y].iter().all(|v| v.is_finite()) || min.x > max.x || min.y > max.y
    {
        return Err(HalfPlaneClipError::InvalidBounds);
    }
    if planes.len() > options.max_planes || options.max_vertices < 4 {
        return Err(HalfPlaneClipError::BudgetExceeded);
    }
    let mut work = Budget {
        count: 0,
        options,
        control,
    };
    work.add(planes.len())?;
    if min.x == max.x || min.y == max.y {
        return Ok(empty(work.count));
    }
    let points = [min, XY::new(max.x, min.y), max, XY::new(min.x, max.y)];
    let mut constraints = Vec::with_capacity(
        planes
            .len()
            .checked_add(4)
            .ok_or(HalfPlaneClipError::BudgetExceeded)?,
    );
    for i in 0..4 {
        constraints.push(H::left_of_line(points[i], points[(i + 1) % 4])?)
    }
    constraints.extend_from_slice(planes);
    let mut vertices = vec![];
    for i in 0..4 {
        let incoming = (i + 3) % 4;
        let proof = constraints[incoming]
            .boundary_intersection(&constraints[i])?
            .ok_or(HalfPlaneClipError::NumericResolution)?;
        work.push(&mut vertices, Vertex { proof, incoming })?;
    }
    for cut in 4..constraints.len() {
        work.add(1)?;
        if vertices.len() < 3 {
            return Ok(empty(work.count));
        }
        let mut output = Vec::with_capacity(vertices.len());
        let mut previous_sign = vertices[vertices.len() - 1]
            .proof
            .classify_against(&constraints[cut])?;
        work.add(1)?;
        for current in &vertices {
            work.add(1)?;
            let sign = current.proof.classify_against(&constraints[cut])?;
            if sign != S::Positive {
                if previous_sign == S::Positive && sign != S::Zero {
                    let proof = constraints[current.incoming]
                        .boundary_intersection(&constraints[cut])?
                        .ok_or(HalfPlaneClipError::NumericResolution)?;
                    work.push(
                        &mut output,
                        Vertex {
                            proof,
                            incoming: cut,
                        },
                    )?;
                }
                work.push(
                    &mut output,
                    Vertex {
                        proof: current.proof,
                        incoming: if previous_sign == S::Positive {
                            cut
                        } else {
                            current.incoming
                        },
                    },
                )?;
                // 入边在新交点以后恢复原边，不把整条边都误标为切线。
                if previous_sign == S::Positive && sign != S::Zero {
                    output.last_mut().expect("刚写入").incoming = current.incoming;
                }
            } else if previous_sign == S::Negative {
                let proof = constraints[current.incoming]
                    .boundary_intersection(&constraints[cut])?
                    .ok_or(HalfPlaneClipError::NumericResolution)?;
                work.push(
                    &mut output,
                    Vertex {
                        proof,
                        incoming: current.incoming,
                    },
                )?;
            }
            previous_sign = sign;
        }
        vertices = output;
    }
    if vertices.len() < 3 {
        return Ok(empty(work.count));
    }
    let mut result = empty(work.count);
    for v in vertices {
        work.add(1)?;
        let c = v.proof.construction();
        result.polygon.vertices.push(c.point_m);
        result.vertex_bounds_m.push(c.bounds_m);
        result.incoming_constraints.push(if v.incoming < 4 {
            ClipConstraint::BoxEdge(v.incoming as u8)
        } else {
            ClipConstraint::HalfPlane(v.incoming - 4)
        });
    }
    // 相邻舍入点合并会破坏精确材料边界，明确拒绝，不能焊接后假装原拓扑。
    for i in 0..result.polygon.vertices.len() {
        if result.polygon.vertices[i]
            == result.polygon.vertices[(i + 1) % result.polygon.vertices.len()]
        {
            return Err(HalfPlaneClipError::NumericResolution);
        }
    }
    work.add(result.polygon.vertices.len())?;
    if super::classify::area(&result.polygon.vertices)
        .map_err(|_| HalfPlaneClipError::NumericResolution)?
        <= 0.
    {
        return Err(HalfPlaneClipError::NumericResolution);
    }
    result.work_units = work.count;
    Ok(result)
}
fn empty(work_units: usize) -> HalfPlaneClip {
    HalfPlaneClip {
        polygon: Polygon2::new(vec![]),
        vertex_bounds_m: vec![],
        incoming_constraints: vec![],
        work_units,
    }
}
