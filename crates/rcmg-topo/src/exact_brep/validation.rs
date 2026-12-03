//! 原拓扑一致性验证，保持检查顺序与错误。

use super::BRepTopology;
use rcmg_core::{RcmgError, Result};

impl BRepTopology {
    /// 验证拓扑一致性
    pub fn validate(&self) -> Result<()> {
        // 验证所有边的顶点引用有效
        for edge in &self.edges {
            if edge.start_vertex.0 >= self.vertices.len() {
                return Err(RcmgError::InvalidInput(
                    "Edge references invalid start vertex".into(),
                ));
            }
            if edge.end_vertex.0 >= self.vertices.len() {
                return Err(RcmgError::InvalidInput(
                    "Edge references invalid end vertex".into(),
                ));
            }
        }

        // 验证所有环的边引用有效
        for loop_item in &self.loops {
            for oriented_edge in &loop_item.edges {
                if oriented_edge.edge_id.0 >= self.edges.len() {
                    return Err(RcmgError::InvalidInput(
                        "Loop references invalid edge".into(),
                    ));
                }
            }
        }

        // 验证所有面的环引用有效
        for face in &self.faces {
            if face.outer_loop.0 >= self.loops.len() {
                return Err(RcmgError::InvalidInput(
                    "Face references invalid outer loop".into(),
                ));
            }
            for inner_loop in &face.inner_loops {
                if inner_loop.0 >= self.loops.len() {
                    return Err(RcmgError::InvalidInput(
                        "Face references invalid inner loop".into(),
                    ));
                }
            }
        }

        // 验证参数曲线的面、环、边出现位置和原生参数范围一致。
        for (index, pcurve) in self.pcurves.iter().enumerate() {
            let face = self
                .faces
                .get(pcurve.face_id.0)
                .ok_or_else(|| RcmgError::InvalidInput("P-curve references invalid face".into()))?;
            let loop_item = self
                .loops
                .get(pcurve.loop_id.0)
                .ok_or_else(|| RcmgError::InvalidInput("P-curve references invalid loop".into()))?;
            if face.outer_loop != pcurve.loop_id && !face.inner_loops.contains(&pcurve.loop_id) {
                return Err(RcmgError::InvalidInput(
                    "P-curve loop does not belong to face".into(),
                ));
            }
            let occurrence = loop_item.edges.get(pcurve.edge_index).ok_or_else(|| {
                RcmgError::InvalidInput("P-curve edge occurrence is out of range".into())
            })?;
            if occurrence.edge_id != pcurve.edge_id {
                return Err(RcmgError::InvalidInput(
                    "P-curve edge does not match loop occurrence".into(),
                ));
            }
            let edge = self
                .edges
                .get(pcurve.edge_id.0)
                .ok_or_else(|| RcmgError::InvalidInput("P-curve references invalid edge".into()))?;
            if pcurve.parameter_range != edge.parameter_range
                || !pcurve.parameter_range.0.is_finite()
                || !pcurve.parameter_range.1.is_finite()
            {
                return Err(RcmgError::InvalidInput(
                    "P-curve parameter range does not match edge".into(),
                ));
            }
            pcurve
                .curve
                .validate()
                .map_err(|_| RcmgError::InvalidInput("P-curve geometry is invalid".into()))?;
            if self.pcurves[..index].iter().any(|other| {
                other.face_id == pcurve.face_id
                    && other.loop_id == pcurve.loop_id
                    && other.edge_index == pcurve.edge_index
            }) {
                return Err(RcmgError::InvalidInput(
                    "Duplicate P-curve occurrence".into(),
                ));
            }
        }

        // 验证所有壳体的面引用有效
        for shell in &self.shells {
            for face_id in &shell.faces {
                if face_id.0 >= self.faces.len() {
                    return Err(RcmgError::InvalidInput(
                        "Shell references invalid face".into(),
                    ));
                }
            }
        }

        // 验证所有实体的壳体引用有效
        for solid in &self.solids {
            if solid.outer_shell.0 >= self.shells.len() {
                return Err(RcmgError::InvalidInput(
                    "Solid references invalid outer shell".into(),
                ));
            }
            for inner_shell in &solid.inner_shells {
                if inner_shell.0 >= self.shells.len() {
                    return Err(RcmgError::InvalidInput(
                        "Solid references invalid inner shell".into(),
                    ));
                }
            }
        }

        Ok(())
    }
}
