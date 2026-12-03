//! 同一已验证周期面的双pcurve接缝分类；不改作者边，不按近点/平滑角猜身份。
use super::{
    BRepPCurve, BRepTopology, CurveGeometry, EdgeOrientation, FaceId, LoopId, ParametricCurve2D,
    SurfaceGeometry,
};
use alloc::{collections::BTreeMap, vec, vec::Vec};
use rcmg_scalar::Expansion64;

#[derive(Clone, Copy)]
struct Occurrence {
    face: FaceId,
    loop_id: LoopId,
    index: usize,
    orientation: EdgeOrientation,
}
#[derive(Clone, Copy, Default)]
struct Uses {
    first: Option<Occurrence>,
    second: Option<Occurrence>,
    extra: bool,
}

impl BRepTopology {
    /// 分类已通过几何/原生/拓扑准入的同版BRep之U周期参数缝，结果槽位与原edges一一对应。
    ///
    /// 只认同Face同Loop恰两个反向use、两条原生Line pcurve在U严格相差一整周期。
    /// 不验证整个BRep，不授予删边/合面资格；无证或未知周期返回false，消费者仍需保护显式作者根。
    /// 原边/折线/拾取索引不删除；此只读分类应与不可变拓扑同寿命冷缓存。
    /// NURBS的近似闭合不证明光滑周期，CurveRevolution的V周期本片也不冒充U周期。
    pub fn periodic_seam_edges(&self) -> Vec<bool> {
        let mut result = vec![false; self.edges.len()];
        let mut uses = vec![Uses::default(); self.edges.len()];
        for face in &self.faces {
            for id in core::iter::once(&face.outer_loop).chain(&face.inner_loops) {
                let Some(loop_item) = self.loops.get(id.0) else {
                    return result;
                };
                for (index, edge) in loop_item.edges.iter().enumerate() {
                    let Some(pair) = uses.get_mut(edge.edge_id.0) else {
                        return result;
                    };
                    let occurrence = Occurrence {
                        face: face.id,
                        loop_id: *id,
                        index,
                        orientation: edge.orientation,
                    };
                    if pair.first.is_none() {
                        pair.first = Some(occurrence);
                    } else if pair.second.is_none() {
                        pair.second = Some(occurrence);
                    } else {
                        pair.extra = true;
                    }
                }
            }
        }
        // 原pcurve访问器是线性find；冷分类一次索引全部occurrence，重复行不任选第一份。
        let mut curves = BTreeMap::new();
        for row in &self.pcurves {
            let key = (row.face_id, row.loop_id, row.edge_index);
            if curves.insert(key, Some(row)).is_some() {
                curves.insert(key, None);
            }
        }
        for (index, pair) in uses.iter().enumerate() {
            let (Some(a), Some(b)) = (pair.first, pair.second) else {
                continue;
            };
            if pair.extra
                || a.face != b.face
                || a.loop_id != b.loop_id
                || a.orientation == b.orientation
            {
                continue;
            }
            let Some(face) = self.faces.get(a.face.0) else {
                continue;
            };
            // 这里只接原Owner已有角度U周期的解析支撑，不把C0闭合当光滑接缝。
            if !matches!(
                &face.surface,
                SurfaceGeometry::Cylinder(_)
                    | SurfaceGeometry::Cone(_)
                    | SurfaceGeometry::Sphere(_)
                    | SurfaceGeometry::Torus(_)
                    | SurfaceGeometry::CurveExtrusion {
                        profile: CurveGeometry::Arc { .. } | CurveGeometry::CircularArc { .. },
                        ..
                    }
            ) {
                continue;
            }
            let (Some(Some(first)), Some(Some(second))) = (
                curves.get(&(a.face, a.loop_id, a.index)),
                curves.get(&(b.face, b.loop_id, b.index)),
            ) else {
                continue;
            };
            let edge = &self.edges[index];
            if first.edge_id != edge.id
                || second.edge_id != edge.id
                || first.parameter_range != edge.parameter_range
                || second.parameter_range != edge.parameter_range
                || ![edge.parameter_range.0, edge.parameter_range.1]
                    .into_iter()
                    .all(f32::is_finite)
                || edge.parameter_range.0 == edge.parameter_range.1
            {
                continue;
            }
            result[index] = translated_lines(first, second, crate::surface_u_period(&face.surface));
        }
        result
    }
}

fn translated_lines(a: &BRepPCurve, b: &BRepPCurve, period: f32) -> bool {
    let (
        ParametricCurve2D::Line {
            origin: x,
            direction: dx,
        },
        ParametricCurve2D::Line {
            origin: y,
            direction: dy,
        },
    ) = (&a.curve, &b.curve)
    else {
        return false;
    };
    if !period.is_finite()
        || period <= 0.
        || !x
            .iter()
            .chain(y)
            .chain(dx)
            .chain(dy)
            .all(|value| value.is_finite())
        || dx != dy
        || dx[0] != 0.
        || dx[1] == 0.
        || x[1] != y[1]
    {
        return false;
    }
    // TAU-minsub在f64减法也可舍入成TAU；复用原精确展开核，不用差值容差伪证整周期。
    let difference =
        Expansion64::scalar(f64::from(x[0])).sub(&Expansion64::scalar(f64::from(y[0])));
    let period = Expansion64::scalar(f64::from(period));
    difference.sub(&period).sign() == 0 || difference.add(&period).sign() == 0
}

#[cfg(test)]
mod tests;
