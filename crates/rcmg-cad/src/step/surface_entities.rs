//! 解析曲面实体记录。

use alloc::string::ToString;
use rcmg_core::{RcmgError, Result};

use super::{StepEntity, StepFile};

impl StepFile {
    /// 解析 PLANE
    pub(super) fn parse_plane(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("PLANE") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 2 {
            return Err(RcmgError::ParseError("Invalid PLANE format".to_string()));
        }

        let name = Self::parse_string(&parts[0])?;
        let position = Self::parse_reference(&parts[1])?;

        Ok(Some(StepEntity::Plane { name, position }))
    }

    /// 解析 CYLINDRICAL_SURFACE
    pub(super) fn parse_cylindrical_surface(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("CYLINDRICAL_SURFACE") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 3 {
            return Err(RcmgError::ParseError(
                "Invalid CYLINDRICAL_SURFACE format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let position = Self::parse_reference(&parts[1])?;
        let radius = Self::parse_float(&parts[2])?;

        Ok(Some(StepEntity::CylindricalSurface {
            name,
            position,
            radius,
        }))
    }

    /// 解析 SPHERICAL_SURFACE
    pub(super) fn parse_spherical_surface(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("SPHERICAL_SURFACE") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 3 {
            return Err(RcmgError::ParseError(
                "Invalid SPHERICAL_SURFACE format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let position = Self::parse_reference(&parts[1])?;
        let radius = Self::parse_float(&parts[2])?;

        Ok(Some(StepEntity::SphericalSurface {
            name,
            position,
            radius,
        }))
    }

    /// 解析 CONICAL_SURFACE
    pub(super) fn parse_conical_surface(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("CONICAL_SURFACE") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 4 {
            return Err(RcmgError::ParseError(
                "Invalid CONICAL_SURFACE format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let position = Self::parse_reference(&parts[1])?;
        let radius = Self::parse_float(&parts[2])?;
        let semi_angle = Self::parse_float(&parts[3])?;

        Ok(Some(StepEntity::ConicalSurface {
            name,
            position,
            radius,
            semi_angle,
        }))
    }

    /// 解析 TOROIDAL_SURFACE
    pub(super) fn parse_toroidal_surface(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("TOROIDAL_SURFACE") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);
        if parts.len() != 4 {
            return Err(RcmgError::ParseError(
                "Invalid TOROIDAL_SURFACE format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let position = Self::parse_reference(&parts[1])?;
        let major_radius = Self::parse_float(&parts[2])?;
        let minor_radius = Self::parse_float(&parts[3])?;

        Ok(Some(StepEntity::ToroidalSurface {
            name,
            position,
            major_radius,
            minor_radius,
        }))
    }
}
