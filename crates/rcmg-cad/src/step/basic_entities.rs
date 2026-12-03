//! 点、方向、向量、直线、圆和轴放置实体解析。

use alloc::string::ToString;
use alloc::vec::Vec;
use rcmg_core::{RcmgError, Result};

use super::{StepEntity, StepFile};

impl StepFile {
    /// 解析 CARTESIAN_POINT
    pub(super) fn parse_cartesian_point(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("CARTESIAN_POINT") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts: Vec<&str> = content.splitn(2, ',').collect();
        if parts.len() != 2 {
            return Err(RcmgError::ParseError(
                "Invalid CARTESIAN_POINT format".to_string(),
            ));
        }

        let name = Self::parse_string(parts[0])?;
        let coords = Self::parse_coords(parts[1])?;

        Ok(Some(StepEntity::CartesianPoint { name, coords }))
    }

    /// 解析 DIRECTION
    pub(super) fn parse_direction(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("DIRECTION") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts: Vec<&str> = content.splitn(2, ',').collect();
        if parts.len() != 2 {
            return Err(RcmgError::ParseError(
                "Invalid DIRECTION format".to_string(),
            ));
        }

        let name = Self::parse_string(parts[0])?;
        let dir = Self::parse_coords(parts[1])?;

        Ok(Some(StepEntity::Direction { name, dir }))
    }

    /// 解析 VECTOR
    pub(super) fn parse_vector(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("VECTOR") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 3 {
            return Err(RcmgError::ParseError("Invalid VECTOR format".to_string()));
        }

        let name = Self::parse_string(&parts[0])?;
        let direction = Self::parse_reference(&parts[1])?;
        let magnitude = Self::parse_float(&parts[2])?;

        Ok(Some(StepEntity::Vector {
            name,
            direction,
            magnitude,
        }))
    }

    /// 解析 LINE
    pub(super) fn parse_line(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("LINE") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 3 {
            return Err(RcmgError::ParseError("Invalid LINE format".to_string()));
        }

        let name = Self::parse_string(&parts[0])?;
        let point = Self::parse_reference(&parts[1])?;
        let direction = Self::parse_reference(&parts[2])?;

        Ok(Some(StepEntity::Line {
            name,
            point,
            direction,
        }))
    }

    /// 解析 CIRCLE
    pub(super) fn parse_circle(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("CIRCLE") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 3 {
            return Err(RcmgError::ParseError("Invalid CIRCLE format".to_string()));
        }

        let name = Self::parse_string(&parts[0])?;
        let axis = Self::parse_reference(&parts[1])?;
        let radius = Self::parse_float(&parts[2])?;

        Ok(Some(StepEntity::Circle { name, axis, radius }))
    }

    /// 解析 AXIS2_PLACEMENT_3D
    pub(super) fn parse_axis2_placement_3d(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("AXIS2_PLACEMENT_3D") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() < 2 {
            return Err(RcmgError::ParseError(
                "Invalid AXIS2_PLACEMENT_3D format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let location = Self::parse_reference(&parts[1])?;
        let axis = if parts.len() > 2 {
            Self::parse_optional_reference(&parts[2])?
        } else {
            None
        };
        let ref_direction = if parts.len() > 3 {
            Self::parse_optional_reference(&parts[3])?
        } else {
            None
        };

        Ok(Some(StepEntity::Axis2Placement3D {
            name,
            location,
            axis,
            ref_direction,
        }))
    }
}
