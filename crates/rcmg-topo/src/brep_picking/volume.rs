//! B-Rep 凸体框选的包含与交叉语义。

use alloc::vec::Vec;

use rcmg_core::XYZ;

use crate::{EdgeId, FaceId, VertexId};

use super::{
    BRepPickElement, BRepPickError, BRepPickIndex, BRepVolumePickHit, BRepVolumePickQuery,
    element_key, triangle_intersects_volume,
};

impl BRepPickIndex {
    /// 按窗口完全包含或交叉相交语义选择稳定子拓扑。
    pub fn query_volume(
        &self,
        query: &BRepVolumePickQuery,
    ) -> Result<Vec<BRepVolumePickHit>, BRepPickError> {
        let mut hits = Vec::new();
        self.select_vertices(query, &mut hits)?;
        self.select_edges(query, &mut hits)?;
        self.select_faces(query, &mut hits)?;
        hits.sort_by_key(|hit| element_key(hit.element));
        Ok(hits)
    }

    fn select_vertices(
        &self,
        query: &BRepVolumePickQuery,
        hits: &mut Vec<BRepVolumePickHit>,
    ) -> Result<(), BRepPickError> {
        let Some(index) = &self.vertex_index else {
            return Ok(());
        };
        for id in index
            .query_convex_volume(&query.volume)
            .map_err(BRepPickError::Spatial)?
        {
            let point = self.vertices[*id];
            if query.volume.contains_point(point, 1.0e-6) {
                hits.push(BRepVolumePickHit {
                    element: BRepPickElement::Vertex(VertexId(*id)),
                    point,
                });
            }
        }
        Ok(())
    }

    fn select_edges(
        &self,
        query: &BRepVolumePickQuery,
        hits: &mut Vec<BRepVolumePickHit>,
    ) -> Result<(), BRepPickError> {
        let Some(index) = &self.edge_index else {
            return Ok(());
        };
        for id in index
            .query_convex_volume(&query.volume)
            .map_err(BRepPickError::Spatial)?
        {
            let points = &self.edge_polylines[*id];
            let selected = if query.crossing {
                points
                    .windows(2)
                    .any(|pair| query.volume.intersects_segment(pair[0], pair[1], 1.0e-6))
            } else {
                !points.is_empty()
                    && points
                        .iter()
                        .all(|point| query.volume.contains_point(*point, 1.0e-6))
            };
            if selected {
                hits.push(BRepVolumePickHit {
                    element: BRepPickElement::Edge(EdgeId(*id)),
                    point: points.first().copied().unwrap_or(XYZ::ZERO),
                });
            }
        }
        Ok(())
    }

    fn select_faces(
        &self,
        query: &BRepVolumePickQuery,
        hits: &mut Vec<BRepVolumePickHit>,
    ) -> Result<(), BRepPickError> {
        let Some(index) = &self.face_index else {
            return Ok(());
        };
        for id in index
            .query_convex_volume(&query.volume)
            .map_err(BRepPickError::Spatial)?
        {
            let triangles = &self.face_triangles[*id];
            let selected = if query.crossing {
                triangles
                    .iter()
                    .any(|triangle| triangle_intersects_volume(*triangle, &query.volume))
            } else {
                !triangles.is_empty()
                    && triangles
                        .iter()
                        .flatten()
                        .all(|point| query.volume.contains_point(*point, 1.0e-6))
            };
            if selected {
                hits.push(BRepVolumePickHit {
                    element: BRepPickElement::Face(FaceId(*id)),
                    point: triangles
                        .first()
                        .map(|triangle| triangle[0])
                        .unwrap_or(XYZ::ZERO),
                });
            }
        }
        Ok(())
    }
}
