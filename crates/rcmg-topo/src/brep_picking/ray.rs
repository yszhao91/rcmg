//! 按语义调度原射线拾取；全元素与纯Face复用唯一校验/归一化/精筛/排序。
use super::element_key;
use super::geometry::{FaceRay, point_ray, segment_ray};
use super::{
    BRepPickElement, BRepPickError, BRepPickHit, BRepPickIndex, BRepPickOptions, BRepRayPickQuery,
};
use crate::{EdgeId, FaceId, VertexId};
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

enum RayDomain {
    All,
    Faces,
}

impl BRepPickIndex {
    /// 返回索引支持的派生误差和最大选择容差。
    pub const fn options(&self) -> BRepPickOptions {
        self.options
    }

    /// 返回覆盖全部拾取派生几何的保守模型空间包围盒。
    pub const fn model_bounds(&self) -> Option<AABB> {
        self.model_bounds
    }

    /// 执行宽相候选查询和局部精确几何复核。
    pub fn query_ray(&self, query: BRepRayPickQuery) -> Result<Vec<BRepPickHit>, BRepPickError> {
        self.query_ray_in(query, RayDomain::All)
    }

    /// 只遍历面索引并复核原面三角，不访问顶点/边树或点段距离核。
    /// 为保持原调用合同，射线及两类选择容差仍按query_ray相同顺序校验。
    pub fn query_face_ray(
        &self,
        query: BRepRayPickQuery,
    ) -> Result<Vec<BRepPickHit>, BRepPickError> {
        self.query_ray_in(query, RayDomain::Faces)
    }

    fn query_ray_in(
        &self,
        query: BRepRayPickQuery,
        domain: RayDomain,
    ) -> Result<Vec<BRepPickHit>, BRepPickError> {
        let direction_length = query.direction.length();
        if !direction_length.is_finite()
            || direction_length <= 1.0e-12
            || !query.maximum_distance.is_finite()
            || query.maximum_distance <= 0.0
            || !valid_tolerance(
                query.vertex_tolerance,
                self.options.maximum_vertex_tolerance,
            )
            || !valid_tolerance(query.edge_tolerance, self.options.maximum_edge_tolerance)
        {
            return Err(BRepPickError::InvalidInput("B-Rep 射线或选择容差非法"));
        }
        let direction = query.direction / direction_length;
        let mut hits = Vec::new();
        if matches!(domain, RayDomain::All) {
            self.pick_vertices(query, direction, &mut hits)?;
            self.pick_edges(query, direction, &mut hits)?;
        }
        self.pick_faces(query, direction, &mut hits)?;
        hits.sort_by(|left, right| {
            left.ray_distance
                .total_cmp(&right.ray_distance)
                .then_with(|| element_key(left.element).cmp(&element_key(right.element)))
        });
        Ok(hits)
    }

    fn pick_vertices(
        &self,
        query: BRepRayPickQuery,
        direction: XYZ<f32>,
        output: &mut Vec<BRepPickHit>,
    ) -> Result<(), BRepPickError> {
        let Some(index) = &self.vertex_index else {
            return Ok(());
        };
        for id in index
            .query_ray(query.origin, direction, query.maximum_distance)
            .map_err(BRepPickError::Spatial)?
        {
            let (distance, deviation, point) = point_ray(
                self.vertices[*id],
                query.origin,
                direction,
                query.maximum_distance,
            );
            if deviation <= query.vertex_tolerance {
                output.push(BRepPickHit {
                    element: BRepPickElement::Vertex(VertexId(*id)),
                    ray_distance: distance,
                    point,
                    deviation,
                });
            }
        }
        Ok(())
    }

    fn pick_edges(
        &self,
        query: BRepRayPickQuery,
        direction: XYZ<f32>,
        output: &mut Vec<BRepPickHit>,
    ) -> Result<(), BRepPickError> {
        let Some(index) = &self.edge_index else {
            return Ok(());
        };
        for id in index
            .query_ray(query.origin, direction, query.maximum_distance)
            .map_err(BRepPickError::Spatial)?
        {
            let nearest = self.edge_polylines[*id]
                .windows(2)
                .map(|pair| {
                    segment_ray(
                        pair[0],
                        pair[1],
                        query.origin,
                        direction,
                        query.maximum_distance,
                    )
                })
                .min_by(|left, right| left.1.total_cmp(&right.1));
            if let Some((distance, deviation, point)) = nearest
                && deviation <= query.edge_tolerance
            {
                output.push(BRepPickHit {
                    element: BRepPickElement::Edge(EdgeId(*id)),
                    ray_distance: distance,
                    point,
                    deviation,
                });
            }
        }
        Ok(())
    }

    fn pick_faces(
        &self,
        query: BRepRayPickQuery,
        direction: XYZ<f32>,
        output: &mut Vec<BRepPickHit>,
    ) -> Result<(), BRepPickError> {
        let Some(index) = &self.face_index else {
            return Ok(());
        };
        let candidates = index
            .query_ray(query.origin, direction, query.maximum_distance)
            .map_err(BRepPickError::Spatial)?;
        // 原空间query先验，保持非有限origin等错误的原类型及先后；随后每query准备一次。
        let ray = FaceRay::new(query.origin, direction).ok_or(BRepPickError::InvalidInput(
            "B-Rep面射线无法扩宽到公共数值域",
        ))?;
        for id in candidates {
            if let Some((distance, point)) = self.face_triangles[*id]
                .iter()
                .filter_map(|triangle| ray.triangle(*triangle, query.maximum_distance))
                .min_by(|left, right| left.0.total_cmp(&right.0))
            {
                output.push(BRepPickHit {
                    element: BRepPickElement::Face(FaceId(*id)),
                    ray_distance: distance,
                    point,
                    deviation: 0.0,
                });
            }
        }
        Ok(())
    }
}

fn valid_tolerance(value: f32, maximum: f32) -> bool {
    value.is_finite() && value >= 0.0 && value <= maximum
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BRepPickGeometry;

    fn fixture() -> (BRepPickIndex, BRepRayPickQuery) {
        let triangle = |z| {
            [
                XYZ::new(-1., -1., z),
                XYZ::new(1., -1., z),
                XYZ::new(0., 1., z),
            ]
        };
        let index = BRepPickIndex::build_from_geometry(
            BRepPickGeometry {
                vertices: vec![XYZ::ZERO],
                edge_polylines: vec![vec![XYZ::new(-1., 0., 0.), XYZ::new(1., 0., 0.)]],
                face_triangles: vec![vec![triangle(2.)], vec![triangle(1.)]],
            },
            BRepPickOptions {
                maximum_vertex_tolerance: 0.25,
                maximum_edge_tolerance: 0.25,
                ..Default::default()
            },
        )
        .unwrap();
        (
            index,
            BRepRayPickQuery {
                origin: XYZ::new(0., 0., -2.),
                direction: XYZ::new(0., 0., 2.),
                maximum_distance: 5.,
                vertex_tolerance: 0.1,
                edge_tolerance: 0.1,
            },
        )
    }

    #[test]
    fn face_ray_uses_same_geometry_and_keeps_all_element_query_and_sorting_contract() {
        let (index, query) = fixture();
        let all = index.query_ray(query).unwrap();
        assert_eq!(
            all.iter()
                .map(|hit| (hit.element, hit.ray_distance))
                .collect::<Vec<_>>(),
            vec![
                (BRepPickElement::Vertex(VertexId(0)), 2.),
                (BRepPickElement::Edge(EdgeId(0)), 2.),
                (BRepPickElement::Face(FaceId(1)), 3.),
                (BRepPickElement::Face(FaceId(0)), 4.),
            ]
        );
        let faces = index.query_face_ray(query).unwrap();
        assert_eq!(faces.len(), 2);
        // 解析面z=1/2，非单位方向归一后距离3/4，不用被测求交生成预期。
        for (hit, (id, distance, z)) in faces.iter().zip([(1, 3., 1.), (0, 4., 2.)]) {
            assert_eq!(hit.element, BRepPickElement::Face(FaceId(id)));
            assert_eq!(hit.ray_distance, distance);
            assert_eq!(hit.point, XYZ::new(0., 0., z));
            assert_eq!(hit.deviation, 0.);
        }
        assert_eq!(
            all.iter()
                .filter(|hit| matches!(hit.element, BRepPickElement::Face(_)))
                .map(|hit| (hit.element, hit.ray_distance, hit.point))
                .collect::<Vec<_>>(),
            faces
                .iter()
                .map(|hit| (hit.element, hit.ray_distance, hit.point))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn face_ray_and_all_ray_keep_identical_invalid_query_policy_before_spatial_work() {
        let (index, query) = fixture();
        for invalid in [
            BRepRayPickQuery {
                direction: XYZ::ZERO,
                ..query
            },
            BRepRayPickQuery {
                direction: XYZ::new(f32::NAN, 0., 0.),
                ..query
            },
            BRepRayPickQuery {
                maximum_distance: 0.,
                ..query
            },
            BRepRayPickQuery {
                vertex_tolerance: 0.5,
                ..query
            },
            BRepRayPickQuery {
                edge_tolerance: f32::NAN,
                ..query
            },
        ] {
            for result in [index.query_ray(invalid), index.query_face_ray(invalid)] {
                assert!(matches!(
                    result,
                    Err(BRepPickError::InvalidInput("B-Rep 射线或选择容差非法"))
                ));
            }
        }
    }
}
