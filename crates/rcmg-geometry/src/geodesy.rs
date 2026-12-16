//! 旋转椭球的大地坐标、星体固连直角坐标和局部东、北、天坐标。
//! X 指向本初子午线与赤道交点，Z 指向北极。所有长度以 m 计。
//! 输入必须同基准、同历元。椭球高不含大地水准面改正。
use crate::CoordinateSystem;
use core::f64::consts::{FRAC_PI_2, PI};
use rcmg_core::XYZ;
use rcmg_scalar::{Root, Trig};

/// 大地纬度沿法线定义，球面时与地心纬度一致。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeodeticPosition {
    /// 东经，闭区间 −π 到 π。
    pub longitude_rad: f64,
    /// 北纬，闭区间 −π/2 到 π/2。
    pub latitude_rad: f64,
    /// 沿外法线的椭球高，可为负。
    pub height_m: f64,
}

/// 坐标变换失败原因。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeodesyError {
    /// 长半轴或扁率不在星球计算支持域内。
    InvalidAxes,
    /// 非有限坐标、越界角度或高度。
    InvalidPosition,
    /// 输入靠近星体中心或法线迭代未收敛。
    UndefinedNormal,
}

impl core::fmt::Display for GeodesyError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::InvalidAxes => "半长轴应在 1 至 1e9 m，短长轴比应在 0.8 至 1",
            Self::InvalidPosition => "坐标无效，检查弧度、有限值和椭球高范围",
            Self::UndefinedNormal => "无法确定椭球法线",
        })
    }
}
impl core::error::Error for GeodesyError {}

/// 轴对称参考体。用显式半轴标识几何形状，不推断基准或历元。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReferenceEllipsoid {
    a: f64,
    b: f64,
    e2: f64,
}

impl ReferenceEllipsoid {
    /// 赤道、极半径，单位 m，用于计算局部长度上界。
    pub fn axes_m(self) -> [f64; 2] {
        [self.a, self.b]
    }

    /// 赤道半径 1 至 1e9 m，极半径为其 0.8 至 1 倍。相等即球体。
    pub fn new(equatorial_m: f64, polar_m: f64) -> Result<Self, GeodesyError> {
        let a = equatorial_m;
        let b = polar_m;
        if !(1.0..=1e9).contains(&a) || !(0.8 * a..=a).contains(&b) {
            return Err(GeodesyError::InvalidAxes);
        }
        Ok(Self {
            a,
            b,
            e2: ((a - b) / a) * (1. + b / a),
        })
    }

    fn radius(self, sin_lat: f64) -> f64 {
        self.a / Root::sqrt(1. - self.e2 * sin_lat * sin_lat)
    }

    fn permitted(self, h: f64) -> bool {
        (-self.b * 0.25..=1e12).contains(&h)
    }

    /// 正算固连坐标，椭球高限于负极半径四分之一至 1e12 m，避开中心多解区。
    pub fn to_fixed(self, p: GeodeticPosition) -> Result<XYZ<f64>, GeodesyError> {
        let (sl, cl, sp, cp) = self.basis(p)?;
        let n = self.radius(sp);
        let r = (n + p.height_m) * cp;
        Ok(XYZ::new(
            r * cl,
            r * sl,
            (n * (1. - self.e2) + p.height_m) * sp,
        ))
    }

    fn basis(self, p: GeodeticPosition) -> Result<(f64, f64, f64, f64), GeodesyError> {
        let (l, f) = (p.longitude_rad, p.latitude_rad);
        if !(-PI..=PI).contains(&l)
            || !(-FRAC_PI_2..=FRAC_PI_2).contains(&f)
            || !self.permitted(p.height_m)
        {
            return Err(GeodesyError::InvalidPosition);
        }
        // 两侧共用完全相同的经线顶点，极点的切线朝向仍取自锚点经度。
        Ok((
            if l.abs() == PI { 0. } else { Trig::sin(l) },
            Trig::cos(l),
            Trig::sin(f),
            if f.abs() == FRAC_PI_2 {
                0.
            } else {
                Trig::cos(f)
            },
        ))
    }

    /// 反算，旋转轴上经度约定为零。沿法线投影求高度，避免在极区除以极小余弦。
    pub fn from_fixed(self, p: XYZ<f64>) -> Result<GeodeticPosition, GeodesyError> {
        if ![p.x, p.y, p.z].iter().all(|x| x.is_finite()) {
            return Err(GeodesyError::InvalidPosition);
        }
        let r = Root::hypot(p.x, p.y);
        let norm = Root::hypot(r, p.z);
        if norm < 0.74 * self.b {
            return Err(GeodesyError::UndefinedNormal);
        }
        let lon = if r == 0. { 0. } else { Trig::atan2(p.y, p.x) };
        let mut lat = Trig::atan2(p.z, r * (1. - self.e2));
        for _ in 0..96 {
            let s = Trig::sin(lat);
            let next = Trig::atan2(p.z + self.e2 * self.radius(s) * s, r);
            if (next - lat).abs() <= 4. * f64::EPSILON {
                let (sn, cs) = (Trig::sin(next), Trig::cos(next));
                let h = r * cs + p.z * sn - self.a * Root::sqrt(1. - self.e2 * sn * sn);
                // 仅吸收边界上的浮点舍入，仍以正算残差确认原点。
                let result = GeodeticPosition {
                    longitude_rad: lon,
                    latitude_rad: next,
                    height_m: h.clamp(-self.b * 0.25, 1e12),
                };
                let q = self.to_fixed(result)?;
                let residual = Root::hypot(Root::hypot(q.x - p.x, q.y - p.y), q.z - p.z);
                if residual.is_finite() && residual <= 32. * f64::EPSILON * norm.max(self.a) {
                    return Ok(result);
                }
                return Err(GeodesyError::InvalidPosition);
            }
            lat = next;
        }
        Err(GeodesyError::UndefinedNormal)
    }

    /// 生成锚点的右手局部东、北、天坐标系。to_local 先扣除固连原点再投影。
    pub fn enu_frame(
        self,
        anchor: GeodeticPosition,
    ) -> Result<CoordinateSystem<f64>, GeodesyError> {
        let (sl, cl, sp, cp) = self.basis(anchor)?;
        Ok(CoordinateSystem {
            origin: self.to_fixed(anchor)?,
            x_axis: XYZ::new(-sl, cl, 0.),
            y_axis: XYZ::new(-sp * cl, -sp * sl, cp),
            z_axis: XYZ::new(cp * cl, cp * sl, sp),
        })
    }
}
