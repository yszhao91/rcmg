//! IGES Type 126/128 NURBS 参数记录解析。

use alloc::vec::Vec;
use rcmg_core::{RcmgError, Result, XYZ};

use super::{IgesEntity, IgesFile};

impl IgesFile {
    /// 解析 NURBS 曲线
    pub(super) fn parse_nurbs_curve(&mut self, sequence: i32, params: &[&str]) -> Result<()> {
        if params.len() < 5 {
            return Err(RcmgError::ParseError(
                "Invalid NURBS curve parameters".into(),
            ));
        }

        let num_control_points = Self::parse_int(params[1])? + 1;
        let degree = Self::parse_int(params[2])?;
        let _planar = Self::parse_int(params[3])?;
        let _closed = Self::parse_int(params[4])?;
        let _rational = Self::parse_int(params[5])?;
        let _periodic = Self::parse_int(params[6])?;

        let num_knots = num_control_points + degree + 1;
        let mut idx = 7;

        // 读取节点向量
        let mut knots = Vec::new();
        for _ in 0..num_knots {
            if idx < params.len() {
                knots.push(Self::parse_float(params[idx])?);
                idx += 1;
            }
        }

        // 读取权重
        let mut weights = Vec::new();
        for _ in 0..num_control_points {
            if idx < params.len() {
                weights.push(Self::parse_float(params[idx])?);
                idx += 1;
            }
        }

        // 读取控制点
        let mut control_points = Vec::new();
        for _ in 0..num_control_points {
            if idx + 2 < params.len() {
                control_points.push(XYZ::new(
                    Self::parse_float(params[idx])?,
                    Self::parse_float(params[idx + 1])?,
                    Self::parse_float(params[idx + 2])?,
                ));
                idx += 3;
            }
        }

        // 读取参数范围
        let u_min = if idx < params.len() {
            Self::parse_float(params[idx])?
        } else {
            0.0
        };
        idx += 1;

        let u_max = if idx < params.len() {
            Self::parse_float(params[idx])?
        } else {
            1.0
        };

        self.entities.insert(
            sequence,
            IgesEntity::NurbsCurve {
                sequence,
                degree,
                num_control_points,
                control_points,
                weights,
                knots,
                u_min,
                u_max,
            },
        );

        Ok(())
    }

    /// 解析 NURBS 曲面
    pub(super) fn parse_nurbs_surface(&mut self, sequence: i32, params: &[&str]) -> Result<()> {
        if params.len() < 6 {
            return Err(RcmgError::ParseError(
                "Invalid NURBS surface parameters".into(),
            ));
        }

        let num_u_control_points = Self::parse_int(params[1])? + 1;
        let num_v_control_points = Self::parse_int(params[2])? + 1;
        let u_degree = Self::parse_int(params[3])?;
        let v_degree = Self::parse_int(params[4])?;
        let _closed_u = Self::parse_int(params[5])?;
        let _closed_v = Self::parse_int(params[6])?;
        let _rational = Self::parse_int(params[7])?;
        let _periodic_u = Self::parse_int(params[8])?;
        let _periodic_v = Self::parse_int(params[9])?;

        let num_u_knots = num_u_control_points + u_degree + 1;
        let num_v_knots = num_v_control_points + v_degree + 1;
        let mut idx = 10;

        // 读取 U 方向节点向量
        let mut u_knots = Vec::new();
        for _ in 0..num_u_knots {
            if idx < params.len() {
                u_knots.push(Self::parse_float(params[idx])?);
                idx += 1;
            }
        }

        // 读取 V 方向节点向量
        let mut v_knots = Vec::new();
        for _ in 0..num_v_knots {
            if idx < params.len() {
                v_knots.push(Self::parse_float(params[idx])?);
                idx += 1;
            }
        }

        // 读取权重网格
        let mut weights = Vec::new();
        for _ in 0..num_u_control_points {
            let mut row = Vec::new();
            for _ in 0..num_v_control_points {
                if idx < params.len() {
                    row.push(Self::parse_float(params[idx])?);
                    idx += 1;
                }
            }
            weights.push(row);
        }

        // 读取控制点网格
        let mut control_points = Vec::new();
        for _ in 0..num_u_control_points {
            let mut row = Vec::new();
            for _ in 0..num_v_control_points {
                if idx + 2 < params.len() {
                    row.push(XYZ::new(
                        Self::parse_float(params[idx])?,
                        Self::parse_float(params[idx + 1])?,
                        Self::parse_float(params[idx + 2])?,
                    ));
                    idx += 3;
                }
            }
            control_points.push(row);
        }

        // 读取参数范围
        let u_min = if idx < params.len() {
            Self::parse_float(params[idx])?
        } else {
            0.0
        };
        idx += 1;

        let u_max = if idx < params.len() {
            Self::parse_float(params[idx])?
        } else {
            1.0
        };
        idx += 1;

        let v_min = if idx < params.len() {
            Self::parse_float(params[idx])?
        } else {
            0.0
        };
        idx += 1;

        let v_max = if idx < params.len() {
            Self::parse_float(params[idx])?
        } else {
            1.0
        };

        self.entities.insert(
            sequence,
            IgesEntity::NurbsSurface {
                sequence,
                u_degree,
                v_degree,
                num_u_control_points,
                num_v_control_points,
                control_points,
                weights,
                u_knots,
                v_knots,
                u_range: (u_min, u_max),
                v_range: (v_min, v_max),
            },
        );

        Ok(())
    }
}
