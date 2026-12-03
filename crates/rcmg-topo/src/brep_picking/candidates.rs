//! 只查询原空间后端的AABB候选；不把包围盒相交当成几何或像素命中。
use super::{BRepPickElement, BRepPickError, BRepPickIndex, element_key};
use crate::{EdgeId, FaceId, VertexId};
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

impl BRepPickIndex {
    /// 返回派生数组长度，顺序为顶点、边、面；空边或空面仍占稠密ID位置。
    pub fn geometry_counts(&self) -> [usize; 3] {
        [
            self.vertices.len(),
            self.edge_polylines.len(),
            self.face_triangles.len(),
        ]
    }

    /// 借用同一索引的真实顶点；越界返回None，不创建另一份几何缓存。
    pub fn vertex_point(&self, id: VertexId) -> Option<&XYZ<f32>> {
        self.vertices.get(id.0)
    }

    /// 借用同一索引中按原生参数范围离散的边，不以支撑曲线端点替代。
    pub fn edge_polyline(&self, id: EdgeId) -> Option<&[XYZ<f32>]> {
        self.edge_polylines.get(id.0).map(Vec::as_slice)
    }

    /// 借用同一索引的面三角；保留原FaceId，不产生三角边选择语义。
    pub fn face_triangles(&self, id: FaceId) -> Option<&[[XYZ<f32>; 3]]> {
        self.face_triangles.get(id.0).map(Vec::as_slice)
    }

    /// 查询有限、有序、闭AABB的宽相候选，按顶点/边/面及稠密ID稳定排序。
    /// expected_counts必须来自同次解码的原拓扑，顺序为V/E/F；只检查覆盖数量，
    /// 不证明源身份、修订、变换或像素正确性，调用者仍须绑定同一源/索引。
    /// maximum_work限制三类输入数组长度总和，查询/结果分配前检查；即使查询框
    /// 很小也不能越过该预算。候选可能有包围盒误报，不执行容差或几何精筛。
    pub fn query_aabb_candidates(
        &self,
        bounds: &AABB,
        expected_counts: [usize; 3],
        maximum_work: usize,
    ) -> Result<Vec<BRepPickElement>, BRepPickError> {
        let low = [bounds.min.x, bounds.min.y, bounds.min.z];
        let high = [bounds.max.x, bounds.max.y, bounds.max.z];
        if !(0..3)
            .all(|axis| low[axis].is_finite() && high[axis].is_finite() && low[axis] <= high[axis])
        {
            return Err(BRepPickError::InvalidInput("B-Rep候选包围盒必须有限且有序"));
        }
        if self.geometry_counts() != expected_counts {
            return Err(BRepPickError::InvalidInput(
                "B-Rep候选索引覆盖与原拓扑数量不一致",
            ));
        }
        let count = expected_counts
            .into_iter()
            .try_fold(0_usize, usize::checked_add);
        if count.is_none_or(|count| count > maximum_work) {
            return Err(BRepPickError::InvalidInput("B-Rep候选输入超出工作预算"));
        }
        let mut output = Vec::new();
        for (kind, index) in [&self.vertex_index, &self.edge_index, &self.face_index]
            .into_iter()
            .enumerate()
        {
            let Some(index) = index else { continue };
            for id in index.query_aabb(bounds).map_err(BRepPickError::Spatial)? {
                output.push(match kind {
                    0 => BRepPickElement::Vertex(VertexId(*id)),
                    1 => BRepPickElement::Edge(EdgeId(*id)),
                    _ => BRepPickElement::Face(FaceId(*id)),
                });
            }
        }
        output.sort_by_key(|element| element_key(*element));
        output.dedup();
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BRepPickGeometry, BRepPickOptions};

    fn index(scale: f32) -> BRepPickIndex {
        let p = |x, y, z| XYZ::new(x * scale, y * scale, z * scale);
        BRepPickIndex::build_from_geometry(
            BRepPickGeometry {
                vertices: vec![p(0., 0., 0.), p(5., 5., 5.)],
                edge_polylines: vec![
                    vec![p(0., 0., 0.), p(1., 1., 0.)],
                    vec![],
                    vec![p(2., 0., 0.), p(3., 0., 0.)],
                ],
                face_triangles: vec![vec![], vec![[p(0., 0., 0.), p(1., 0., 0.), p(0., 1., 0.)]]],
            },
            BRepPickOptions {
                maximum_vertex_tolerance: 0.,
                maximum_edge_tolerance: 0.,
                ..Default::default()
            },
        )
        .unwrap()
    }

    #[test]
    fn aabb_candidates_keep_dense_ids_closed_boundaries_and_borrowed_geometry() {
        let index = index(1.);
        assert_eq!(index.geometry_counts(), [2, 3, 2]);
        assert_eq!(index.vertex_point(VertexId(1)), Some(&XYZ::new(5., 5., 5.)));
        assert_eq!(index.edge_polyline(EdgeId(1)), Some(&[][..]));
        assert_eq!(index.face_triangles(FaceId(0)), Some(&[][..]));
        assert!(index.vertex_point(VertexId(2)).is_none());
        assert!(index.edge_polyline(EdgeId(3)).is_none());
        assert!(index.face_triangles(FaceId(2)).is_none());
        let point = AABB::from_min_max(XYZ::ZERO, XYZ::ZERO);
        let candidates = index.query_aabb_candidates(&point, [2, 3, 2], 7).unwrap();
        for required in [
            BRepPickElement::Vertex(VertexId(0)),
            BRepPickElement::Edge(EdgeId(0)),
            BRepPickElement::Face(FaceId(1)),
        ] {
            assert!(candidates.contains(&required));
        }
        // (.9,.8)不在三角或对角线内；宽相保留二者，不能伪称精确命中。
        let point = XYZ::new(0.9, 0.8, 0.);
        let candidates = index
            .query_aabb_candidates(&AABB::new(point, point), [2, 3, 2], 7)
            .unwrap();
        assert!(candidates.contains(&BRepPickElement::Edge(EdgeId(0))));
        assert!(candidates.contains(&BRepPickElement::Face(FaceId(1))));
    }

    #[test]
    fn aabb_candidates_reject_partial_coverage_bounds_and_budget_before_query() {
        let index = index(1.);
        let valid = AABB::new(XYZ::ZERO, XYZ::new(1., 1., 1.));
        for invalid in [
            AABB::EMPTY,
            AABB::new(XYZ::new(f32::NAN, 0., 0.), XYZ::ZERO),
            AABB::new(XYZ::new(1., 0., 0.), XYZ::ZERO),
        ] {
            assert!(matches!(
                index.query_aabb_candidates(&invalid, [2, 3, 2], 7),
                Err(BRepPickError::InvalidInput(_))
            ));
        }
        assert!(index.query_aabb_candidates(&valid, [2, 3, 2], 6).is_err());
        assert!(index.query_aabb_candidates(&valid, [2, 2, 2], 7).is_err());
        let partial = BRepPickIndex::build_from_geometry(
            BRepPickGeometry {
                face_triangles: vec![vec![[
                    XYZ::ZERO,
                    XYZ::new(1., 0., 0.),
                    XYZ::new(0., 1., 0.),
                ]]],
                ..Default::default()
            },
            BRepPickOptions::default(),
        )
        .unwrap();
        assert!(matches!(
            partial.query_aabb_candidates(&valid, [3, 3, 1], 7),
            Err(BRepPickError::InvalidInput(
                "B-Rep候选索引覆盖与原拓扑数量不一致"
            ))
        ));
        assert_eq!(
            partial.query_aabb_candidates(&valid, [0, 0, 1], 1).unwrap(),
            vec![BRepPickElement::Face(FaceId(0))]
        );
    }

    #[test]
    fn analytic_aabb_oracle_preserves_small_large_and_offset_coordinates() {
        for scale in [f32::from_bits(87 << 23), 1., f32::from_bits(167 << 23)] {
            let index = index(scale);
            let point = XYZ::new(3. * scale, 0., 0.);
            let candidates = index
                .query_aabb_candidates(&AABB::new(point, point), [2, 3, 2], 7)
                .unwrap();
            assert!(candidates.contains(&BRepPickElement::Edge(EdgeId(2))));
            // 原后端允许叶误报；空负控必须明确位于整个根包围盒之外。
            let point = XYZ::new(6. * scale, 6. * scale, 6. * scale);
            assert!(
                index
                    .query_aabb_candidates(&AABB::new(point, point), [2, 3, 2], 7)
                    .unwrap()
                    .is_empty()
            );
        }
        let a = XYZ::<f32>::new(1.0e8, -1.0e8, 0.);
        let b = XYZ::new(f32::from_bits(a.x.to_bits() + 1), a.y, 0.);
        let index = BRepPickIndex::build_from_geometry(
            BRepPickGeometry {
                vertices: vec![a, b],
                ..Default::default()
            },
            BRepPickOptions {
                maximum_vertex_tolerance: 0.,
                ..Default::default()
            },
        )
        .unwrap();
        let candidates = index
            .query_aabb_candidates(&AABB::new(b, b), [2, 0, 0], 2)
            .unwrap();
        assert!(candidates.contains(&BRepPickElement::Vertex(VertexId(1))));
    }
}
