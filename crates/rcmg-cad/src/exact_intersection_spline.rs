//! 一般曲面交线使用的分段三次 Bézier/NURBS 曲线协议。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;

/// 一条带调用方声明偏差的分段三次空间交线。
///
/// 控制点和偏差均使用m；构造器只核对有限性与连接/闭合，
/// 不验证连续曲面偏差，调用方的采样误差也不能当成连续数学证书。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactIntersectionSpline3 {
    segments: Vec<[XYZ<f32>; 4]>,
    closed: bool,
    max_deviation: f32,
}

impl ExactIntersectionSpline3 {
    /// 从按顺序连接的三次 Bézier 段构造交线。
    pub fn new(
        segments: Vec<[XYZ<f32>; 4]>,
        closed: bool,
        max_deviation: f32,
    ) -> Result<Self, ExactIntersectionSplineError> {
        if segments.is_empty()
            || !max_deviation.is_finite()
            || max_deviation <= 0.0
            || segments.iter().flatten().any(|point| !finite(*point))
        {
            return Err(ExactIntersectionSplineError::InvalidInput);
        }
        for pair in segments.windows(2) {
            if (pair[0][3] - pair[1][0]).length() > max_deviation {
                return Err(ExactIntersectionSplineError::DisconnectedSegments);
            }
        }
        if closed && (segments[0][0] - segments[segments.len() - 1][3]).length() > max_deviation {
            return Err(ExactIntersectionSplineError::OpenClosedCurve);
        }
        Ok(Self {
            segments,
            closed,
            max_deviation,
        })
    }

    /// 返回只读 Bézier 段。
    pub fn segments(&self) -> &[[XYZ<f32>; 4]] {
        &self.segments
    }

    /// 返回原生参数范围；每个整数区间对应一段 Bézier 曲线。
    pub fn parameter_range(&self) -> (f32, f32) {
        (0.0, self.segments.len() as f32)
    }

    /// 返回曲线是否按容差闭合。
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// 返回调用方声明的最大偏差（m）；本类型未独立认证连续曲面误差。
    pub fn max_deviation(&self) -> f32 {
        self.max_deviation
    }

    /// 在分段原生参数处求值。
    pub fn evaluate(&self, parameter: f32) -> XYZ<f32> {
        let upper = self.segments.len() as f32;
        let value = parameter.clamp(0.0, upper);
        let index = if value >= upper {
            self.segments.len() - 1
        } else {
            value.floor() as usize
        };
        let local = if value >= upper {
            1.0
        } else {
            value - index as f32
        };
        let points = self.segments[index];
        let inverse = 1.0 - local;
        points[0] * (inverse * inverse * inverse)
            + points[1] * (3.0 * inverse * inverse * local)
            + points[2] * (3.0 * inverse * local * local)
            + points[3] * (local * local * local)
    }
}

/// 通用空间交线构造错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactIntersectionSplineError {
    /// 曲线为空、误差非法或含非有限控制点。
    InvalidInput,
    /// 相邻 Bézier 段端点未在误差内连接。
    DisconnectedSegments,
    /// 声明闭合的曲线首尾未在误差内连接。
    OpenClosedCurve,
}

impl fmt::Display for ExactIntersectionSplineError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidInput => "通用空间交线输入无效",
            Self::DisconnectedSegments => "通用空间交线分段不连续",
            Self::OpenClosedCurve => "声明闭合的通用空间交线首尾未闭合",
        };
        formatter.write_str(message)
    }
}

fn finite(point: XYZ<f32>) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
