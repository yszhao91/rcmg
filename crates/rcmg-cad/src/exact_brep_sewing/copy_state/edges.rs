//! 原缝合的点边复制与认证复用；未另建焊接实现。
use super::*;

impl<P: rcmg_mesh::PolygonBoundaryPolicy> CopyState<P> {
    pub(super) fn copy_edge(
        &mut self,
        source: &BRepTopology,
        source_edge_id: EdgeId,
        vertices: &mut BTreeMap<usize, VertexId>,
    ) -> Result<(EdgeId, bool), ExactBRepSewingError> {
        let source_edge = source
            .edges
            .get(source_edge_id.0)
            .ok_or(ExactBRepSewingError::InvalidReference)?;
        let source_start = source
            .vertices
            .get(source_edge.start_vertex.0)
            .ok_or(ExactBRepSewingError::InvalidReference)?;
        let source_end = source
            .vertices
            .get(source_edge.end_vertex.0)
            .ok_or(ExactBRepSewingError::InvalidReference)?;
        let locally_degenerate = source_edge.degenerate
            || (!P::CERTIFIED_F32
                && vertex_weld::certified_degenerate_edge(
                    source_edge,
                    source_start.point,
                    source_start.tolerance,
                    source_end.point,
                    source_end.tolerance,
                    self.tolerance,
                ));
        let start = self.copy_vertex(source, source_edge.start_vertex, vertices)?;
        let end = self.copy_vertex(source, source_edge.end_vertex, vertices)?;
        if locally_degenerate {
            let edge = self.topology.add_edge(
                start,
                end,
                source_edge.curve.clone(),
                source_edge.parameter_range,
            );
            self.topology.edges[edge.0].degenerate = true;
            self.provenance.push(BRepSewingProvenance {
                source_name: format!("edge/{}", source_edge_id.0),
                role: "sewn_edge".to_string(),
                element: BRepSewingElement::Edge(edge),
            });
            return Ok((edge, true));
        }
        let key = if start.0 <= end.0 {
            (start.0, end.0)
        } else {
            (end.0, start.0)
        };
        if P::CERTIFIED_F32
            && let Some(&(input, original, direction)) = self
                .seams
                .edges
                .get(&(self.input_maps.len(), source_edge_id))
        {
            let map = self
                .input_maps
                .get(input)
                .and_then(|m| m.edges.get(&original))
                .ok_or(ExactBRepSewingError::InvalidCorrespondence)?;
            let same_direction = direction == map.same_parameter_direction;
            let target = &self.topology.edges[map.target.0];
            let expected = if same_direction {
                (target.start_vertex, target.end_vertex)
            } else {
                (target.end_vertex, target.start_vertex)
            };
            if (start, end) != expected
                || !equivalent_edge(
                    source_edge,
                    target,
                    same_direction,
                    source_start
                        .tolerance
                        .max(source_end.tolerance)
                        .max(self.topology.vertices[target.start_vertex.0].tolerance)
                        .max(self.topology.vertices[target.end_vertex.0].tolerance),
                    self.tolerance,
                )
            {
                return Err(ExactBRepSewingError::InvalidCorrespondence);
            }
            return Ok((map.target, same_direction));
        }
        if !P::CERTIFIED_F32
            && let Some((edge, source_matches)) = self
                .edge_candidates
                .get(&key)
                .into_iter()
                .flatten()
                .copied()
                .find_map(|candidate| {
                    let target = &self.topology.edges[candidate.0];
                    let endpoint_direction =
                        target.start_vertex == start && target.end_vertex == end;
                    let endpoint_tolerance = self.topology.vertices[start.0]
                        .tolerance
                        .max(self.topology.vertices[end.0].tolerance);
                    matching_direction(
                        source_edge,
                        target,
                        endpoint_direction,
                        endpoint_tolerance,
                        self.tolerance,
                    )
                    .map(|source_matches| (candidate, source_matches))
                })
        {
            return Ok((edge, source_matches));
        }
        let edge = self.topology.add_edge(
            start,
            end,
            source_edge.curve.clone(),
            source_edge.parameter_range,
        );
        self.topology.edges[edge.0].degenerate = source_edge.degenerate;
        if !P::CERTIFIED_F32 {
            self.edge_candidates.entry(key).or_default().push(edge);
        }
        self.provenance.push(BRepSewingProvenance {
            source_name: format!("edge/{}", source_edge_id.0),
            role: "sewn_edge".to_string(),
            element: BRepSewingElement::Edge(edge),
        });
        Ok((edge, true))
    }

    fn copy_vertex(
        &mut self,
        source: &BRepTopology,
        source_id: VertexId,
        map: &mut BTreeMap<usize, VertexId>,
    ) -> Result<VertexId, ExactBRepSewingError> {
        if let Some(value) = map.get(&source_id.0) {
            return Ok(*value);
        }
        let vertex = source
            .vertices
            .get(source_id.0)
            .ok_or(ExactBRepSewingError::InvalidReference)?;
        let id = if P::CERTIFIED_F32 {
            if let Some(&(input, original)) =
                self.seams.vertices.get(&(self.input_maps.len(), source_id))
            {
                *self
                    .input_maps
                    .get(input)
                    .and_then(|m| m.vertices.get(&original))
                    .ok_or(ExactBRepSewingError::InvalidCorrespondence)?
            } else {
                let id = self.topology.add_vertex(vertex.point);
                self.topology.vertices[id.0].tolerance = vertex.tolerance;
                id
            }
        } else if let Some(candidate) = vertex_weld::nearest_compatible_vertex(
            &self.topology,
            vertex.point,
            vertex.tolerance,
            self.tolerance,
        ) {
            let target = &mut self.topology.vertices[candidate.id.0];
            target.tolerance = target
                .tolerance
                .max(vertex.tolerance)
                .max(self.tolerance)
                .max(candidate.residual);
            candidate.id
        } else {
            let id = self.topology.add_vertex(vertex.point);
            self.topology.vertices[id.0].tolerance = vertex.tolerance.max(self.tolerance);
            id
        };
        map.insert(source_id.0, id);
        Ok(id)
    }
}
