//! 顶点、边、环、面、壳和实体拓扑记录解析。

use alloc::string::ToString;
use rcmg_core::{RcmgError, Result};

use super::{StepEntity, StepFile};

impl StepFile {
    /// 解析 VERTEX_POINT
    pub(super) fn parse_vertex_point(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("VERTEX_POINT") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 2 {
            return Err(RcmgError::ParseError(
                "Invalid VERTEX_POINT format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let point = Self::parse_reference(&parts[1])?;

        Ok(Some(StepEntity::VertexPoint { name, point }))
    }

    /// 解析 EDGE_CURVE
    pub(super) fn parse_edge_curve(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("EDGE_CURVE") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 5 {
            return Err(RcmgError::ParseError(
                "Invalid EDGE_CURVE format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let start_vertex = Self::parse_reference(&parts[1])?;
        let end_vertex = Self::parse_reference(&parts[2])?;
        let curve = Self::parse_reference(&parts[3])?;
        let same_sense = Self::parse_bool(&parts[4])?;

        Ok(Some(StepEntity::EdgeCurve {
            name,
            start_vertex,
            end_vertex,
            curve,
            same_sense,
        }))
    }

    /// 解析 ORIENTED_EDGE
    pub(super) fn parse_oriented_edge(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("ORIENTED_EDGE") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 5 {
            return Err(RcmgError::ParseError(
                "Invalid ORIENTED_EDGE format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let edge = Self::parse_reference(&parts[3])?;
        let orientation = Self::parse_bool(&parts[4])?;

        Ok(Some(StepEntity::OrientedEdge {
            name,
            edge,
            orientation,
        }))
    }

    /// 解析 EDGE_LOOP
    pub(super) fn parse_edge_loop(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("EDGE_LOOP") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 2 {
            return Err(RcmgError::ParseError(
                "Invalid EDGE_LOOP format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let edges = Self::parse_reference_list(&parts[1])?;

        Ok(Some(StepEntity::EdgeLoop { name, edges }))
    }

    /// 解析 FACE_BOUND
    pub(super) fn parse_face_bound(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("FACE_BOUND") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 3 {
            return Err(RcmgError::ParseError(
                "Invalid FACE_BOUND format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let bound = Self::parse_reference(&parts[1])?;
        let orientation = Self::parse_bool(&parts[2])?;

        Ok(Some(StepEntity::FaceBound {
            name,
            bound,
            orientation,
        }))
    }

    /// 解析 FACE_OUTER_BOUND
    pub(super) fn parse_face_outer_bound(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("FACE_OUTER_BOUND") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 3 {
            return Err(RcmgError::ParseError(
                "Invalid FACE_OUTER_BOUND format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let bound = Self::parse_reference(&parts[1])?;
        let orientation = Self::parse_bool(&parts[2])?;

        Ok(Some(StepEntity::FaceOuterBound {
            name,
            bound,
            orientation,
        }))
    }

    /// 解析 ADVANCED_FACE
    pub(super) fn parse_advanced_face(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("ADVANCED_FACE") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 4 {
            return Err(RcmgError::ParseError(
                "Invalid ADVANCED_FACE format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let bounds = Self::parse_reference_list(&parts[1])?;
        let surface = Self::parse_reference(&parts[2])?;
        let same_sense = Self::parse_bool(&parts[3])?;

        Ok(Some(StepEntity::AdvancedFace {
            name,
            bounds,
            surface,
            same_sense,
        }))
    }

    /// 解析 CLOSED_SHELL
    pub(super) fn parse_closed_shell(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("CLOSED_SHELL") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 2 {
            return Err(RcmgError::ParseError(
                "Invalid CLOSED_SHELL format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let faces = Self::parse_reference_list(&parts[1])?;

        Ok(Some(StepEntity::ClosedShell { name, faces }))
    }

    /// 解析 OPEN_SHELL
    pub(super) fn parse_open_shell(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("OPEN_SHELL") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 2 {
            return Err(RcmgError::ParseError(
                "Invalid OPEN_SHELL format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let faces = Self::parse_reference_list(&parts[1])?;

        Ok(Some(StepEntity::OpenShell { name, faces }))
    }

    /// 解析 MANIFOLD_SOLID_BREP
    pub(super) fn parse_manifold_solid_brep(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("MANIFOLD_SOLID_BREP") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 2 {
            return Err(RcmgError::ParseError(
                "Invalid MANIFOLD_SOLID_BREP format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let outer = Self::parse_reference(&parts[1])?;

        Ok(Some(StepEntity::ManifoldSolidBrep { name, outer }))
    }
}
