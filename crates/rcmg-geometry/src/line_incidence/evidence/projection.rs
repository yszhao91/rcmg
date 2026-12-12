//! 同次证书到f32存储的有界误差投影；供曲线与产品共同消费，非第二套求交。
use super::*;
use rcmg_scalar::Interval64;

/// 同次原关系经正确舍入并验证世界误差后的存储值；参数仍相对原输入两点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoundedLineIntersection {
    /// 原交点的XY坐标，长度单位与输入相同。
    pub point: [f32; 2],
    /// 双方原生无量纲参数；不是距离或归一化方向参数。
    pub parameters: [f32; 2],
}
impl CertifiedLineIntersection {
    /// 正有限长度容差下验证交点舍入误差、双方原参数重建残差；不抬容差。
    /// None明确表示f32存储不足以满足请求，不是没有交点；错误不转换成None。
    pub fn round_within(
        &self,
        tolerance: f32,
    ) -> Result<Option<RoundedLineIntersection>, LineIncidenceError> {
        if !tolerance.is_finite() || tolerance <= 0. {
            return Err(LineIncidenceError::InvalidInput);
        }
        let point = self.round_point()?;
        let parameters = [
            self.round_parameter(0, [0., 1.])?,
            self.round_parameter(1, [0., 1.])?,
        ];
        let scalar = |v: f64| Interval64::point(v).map_err(|_| LineIncidenceError::Uncertain);
        let limit = f64::from(tolerance) * f64::from(tolerance);
        let mut square = scalar(0.)?;
        for (bounds, value) in self.point_bounds().into_iter().zip(point) {
            let delta = bounds.sub_outward(scalar(f64::from(value))?);
            square = square.add_outward(delta.mul_outward(delta));
        }
        if square.upper() > limit {
            return Ok(None);
        }
        for (line, t) in [self.first, self.second].into_iter().zip(parameters) {
            let t = scalar(f64::from(t))?;
            let u = scalar(1.)?.sub_outward(t);
            let mut square = scalar(0.)?;
            for axis in 0..2 {
                let value = scalar(f64::from(line[0][axis]))?
                    .mul_outward(u)
                    .add_outward(scalar(f64::from(line[1][axis]))?.mul_outward(t));
                let delta = value.sub_outward(scalar(f64::from(point[axis]))?);
                square = square.add_outward(delta.mul_outward(delta));
            }
            if square.upper() > limit {
                return Ok(None);
            }
        }
        Ok(Some(RoundedLineIntersection { point, parameters }))
    }
}
