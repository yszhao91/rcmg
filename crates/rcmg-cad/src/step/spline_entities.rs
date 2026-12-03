//! B 样条曲线与曲面实体记录解析。

use alloc::string::ToString;
use rcmg_core::{RcmgError, Result};

use super::{StepEntity, StepFile};

impl StepFile {
    /// 解析 B_SPLINE_CURVE_WITH_KNOTS
    pub(super) fn parse_bspline_curve(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("B_SPLINE_CURVE_WITH_KNOTS") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);

        // 格式：B_SPLINE_CURVE_WITH_KNOTS('name', degree, (#cp1, #cp2, ...),
        //       .UNSPECIFIED., .F., .F., (knot1, knot2, ...), (mult1, mult2, ...), .UNSPECIFIED.)
        // 最少需要 9 个参数
        if parts.len() < 9 {
            return Err(RcmgError::ParseError(
                "Invalid B_SPLINE_CURVE_WITH_KNOTS format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let degree = Self::parse_int(&parts[1])?;
        let control_points = Self::parse_reference_list(&parts[2])?;
        // parts[3]: curve_form (.UNSPECIFIED., etc.)
        // parts[4]: closed_curve (.T. or .F.)
        // parts[5]: self_intersect (.T. or .F.)
        let multiplicities = Self::parse_int_list(&parts[6])?;
        let knots = Self::parse_float_list(&parts[7])?;
        // parts[8]: knot_spec (.UNSPECIFIED., etc.)

        Ok(Some(StepEntity::BSplineCurve {
            name,
            degree,
            control_points,
            knots,
            multiplicities,
        }))
    }

    /// 解析 B_SPLINE_SURFACE_WITH_KNOTS
    pub(super) fn parse_bspline_surface(s: &str) -> Result<Option<StepEntity>> {
        if !s.starts_with("B_SPLINE_SURFACE_WITH_KNOTS") {
            return Ok(None);
        }

        let content = Self::extract_params(s)?;
        let parts = Self::split_params(&content);

        // 格式：B_SPLINE_SURFACE_WITH_KNOTS('name', u_degree, v_degree,
        //       ((#cp11, #cp12, ...), (#cp21, #cp22, ...), ...),
        //       .UNSPECIFIED., .F., .F., .F.,
        //       (u_knot1, u_knot2, ...), (v_knot1, v_knot2, ...),
        //       (u_mult1, u_mult2, ...), (v_mult1, v_mult2, ...), .UNSPECIFIED.)
        // 最少需要 13 个参数
        if parts.len() < 13 {
            return Err(RcmgError::ParseError(
                "Invalid B_SPLINE_SURFACE_WITH_KNOTS format".to_string(),
            ));
        }

        let name = Self::parse_string(&parts[0])?;
        let u_degree = Self::parse_int(&parts[1])?;
        let v_degree = Self::parse_int(&parts[2])?;
        let control_points = Self::parse_reference_list_2d(&parts[3])?;
        // parts[4]: surface_form (.UNSPECIFIED., etc.)
        // parts[5]: u_closed (.T. or .F.)
        // parts[6]: v_closed (.T. or .F.)
        // parts[7]: self_intersect (.T. or .F.)
        let u_multiplicities = Self::parse_int_list(&parts[8])?;
        let v_multiplicities = Self::parse_int_list(&parts[9])?;
        let u_knots = Self::parse_float_list(&parts[10])?;
        let v_knots = Self::parse_float_list(&parts[11])?;
        // parts[12]: knot_spec (.UNSPECIFIED., etc.)

        Ok(Some(StepEntity::BSplineSurface {
            name,
            u_degree,
            v_degree,
            control_points,
            u_knots,
            v_knots,
            u_multiplicities,
            v_multiplicities,
        }))
    }
}
