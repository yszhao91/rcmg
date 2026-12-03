//! 标准渐开线圆柱齿轮的参数与单齿曲线。

mod outline;

pub use outline::{SpurGearOutline, SpurGearOutlineSegment};

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_curve::{Curve, Involute};

/// 直齿圆柱齿轮参数错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpurGearError {
    /// 模数必须是有限正数。
    InvalidModule,
    /// 齿数必须不少于四。
    InvalidToothCount,
    /// 压力角必须位于零到九十度之间。
    InvalidPressureAngle,
    /// 齿顶高或顶隙系数无效。
    InvalidRackCoefficient,
    /// 派生的齿顶圆不能形成有效渐开线齿廓。
    InvalidDerivedGeometry,
    /// 每侧渐开线至少需要一个 Bézier 段。
    InvalidSegmentCount,
}

impl core::fmt::Display for SpurGearError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidModule => write!(formatter, "齿轮模数必须是有限正数"),
            Self::InvalidToothCount => write!(formatter, "直齿轮齿数必须不少于四"),
            Self::InvalidPressureAngle => write!(formatter, "压力角必须位于 0 到 90 度之间"),
            Self::InvalidRackCoefficient => write!(formatter, "齿顶高和顶隙系数必须有效"),
            Self::InvalidDerivedGeometry => write!(formatter, "齿轮派生半径不能形成有效齿廓"),
            Self::InvalidSegmentCount => write!(formatter, "渐开线每侧至少需要一个 Bézier 段"),
        }
    }
}

impl core::error::Error for SpurGearError {}

/// ISO 常用外啮合直齿圆柱齿轮参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpurGearSpecification<T: FloatScalar> {
    /// 法向模数；直齿轮中等于端面模数。
    pub module: T,
    /// 齿数。
    pub tooth_count: u32,
    /// 标准压力角，单位为弧度。
    pub pressure_angle: T,
    /// 变位系数。
    pub profile_shift: T,
    /// 齿顶高系数，标准全齿高制取 1.0。
    pub addendum_coefficient: T,
    /// 顶隙系数，标准全齿高制通常取 0.25。
    pub clearance_coefficient: T,
}

/// 由齿轮参数派生且可用于建模与检查的尺寸。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpurGearDimensions<T: FloatScalar> {
    /// 分度圆半径。
    pub pitch_radius: T,
    /// 基圆半径。
    pub base_radius: T,
    /// 齿顶圆半径。
    pub addendum_radius: T,
    /// 齿根圆半径。
    pub root_radius: T,
    /// 单齿角节距。
    pub angular_pitch: T,
    /// 分度圆处半齿厚对应的角度。
    pub half_tooth_thickness_angle: T,
    /// 无根切的理论最小齿数。
    pub minimum_teeth_without_undercut: T,
    /// 当前规格是否存在标准齿条刀具根切风险。
    pub undercut_risk: bool,
}

/// 一段三次 Bézier 平面曲线。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanarCubicBezier<T: FloatScalar> {
    /// 四个 Bézier 控制点。
    pub control_points: [[T; 2]; 4],
}

/// 一个以正 X 轴为齿中心线的单齿渐开线侧面。
#[derive(Debug, Clone, PartialEq)]
pub struct SpurGearToothFlanks<T: FloatScalar> {
    /// 逆时针侧渐开线，从齿根指向齿顶。
    pub counter_clockwise: Vec<PlanarCubicBezier<T>>,
    /// 顺时针侧渐开线，从齿根指向齿顶。
    pub clockwise: Vec<PlanarCubicBezier<T>>,
    /// 实际渐开线起始半径；齿根低于基圆时取基圆。
    pub involute_start_radius: T,
    /// 齿顶圆半径。
    pub involute_end_radius: T,
}

impl<T: FloatScalar> SpurGearSpecification<T> {
    /// 校验输入并计算标准派生尺寸。
    pub fn dimensions(&self) -> Result<SpurGearDimensions<T>, SpurGearError> {
        if !finite(self.module) || self.module <= T::ZERO {
            return Err(SpurGearError::InvalidModule);
        }
        if self.tooth_count < 4 {
            return Err(SpurGearError::InvalidToothCount);
        }
        let half_pi = T::from_f32(core::f32::consts::FRAC_PI_2);
        if !finite(self.pressure_angle)
            || self.pressure_angle <= T::ZERO
            || self.pressure_angle >= half_pi
        {
            return Err(SpurGearError::InvalidPressureAngle);
        }
        if !finite(self.addendum_coefficient)
            || !finite(self.clearance_coefficient)
            || self.addendum_coefficient <= T::ZERO
            || self.clearance_coefficient < T::ZERO
            || !finite(self.profile_shift)
        {
            return Err(SpurGearError::InvalidRackCoefficient);
        }

        let teeth = T::from_f32(self.tooth_count as f32);
        let pitch_radius = self.module * teeth * T::from_f32(0.5);
        let base_radius = pitch_radius * self.pressure_angle.cos();
        let addendum_radius =
            pitch_radius + self.module * (self.addendum_coefficient + self.profile_shift);
        let root_radius = pitch_radius
            - self.module
                * (self.addendum_coefficient + self.clearance_coefficient - self.profile_shift);
        if root_radius <= T::ZERO || addendum_radius <= base_radius.max(root_radius) {
            return Err(SpurGearError::InvalidDerivedGeometry);
        }
        let pi = T::from_f32(core::f32::consts::PI);
        let sine = self.pressure_angle.sin();
        let minimum_teeth_without_undercut = T::from_f32(2.0) / (sine * sine);
        Ok(SpurGearDimensions {
            pitch_radius,
            base_radius,
            addendum_radius,
            root_radius,
            angular_pitch: T::from_f32(2.0) * pi / teeth,
            half_tooth_thickness_angle: pi / (T::from_f32(2.0) * teeth)
                + T::from_f32(2.0) * self.profile_shift * self.pressure_angle.tan() / teeth,
            minimum_teeth_without_undercut,
            undercut_risk: teeth < minimum_teeth_without_undercut,
        })
    }

    /// 生成单齿两侧渐开线的分段三次 Bézier 表示。
    ///
    /// 该表示保留解析端点和端点切向；齿顶圆弧、根切过渡和圆周阵列由上层特征组合。
    pub fn tooth_flanks(
        &self,
        segments_per_flank: usize,
    ) -> Result<SpurGearToothFlanks<T>, SpurGearError> {
        if segments_per_flank == 0 {
            return Err(SpurGearError::InvalidSegmentCount);
        }
        let dimensions = self.dimensions()?;
        let start_radius = dimensions.root_radius.max(dimensions.base_radius);
        let involute = Involute::from_radii(
            dimensions.base_radius,
            start_radius,
            dimensions.addendum_radius,
        )
        .map_err(|_| SpurGearError::InvalidDerivedGeometry)?;
        let (start, end) = involute.parameter_range();
        let pitch_parameter = self.pressure_angle.tan();
        let pitch_polar_angle = pitch_parameter - pitch_parameter.atan();
        // 外齿轮的半齿厚角随半径增大而减小：theta(r) = theta_p + inv(alpha_p) - inv(alpha_r)。
        // 基础渐开线的极角随展开参数增大，因此必须先镜像渐开线，再定位到齿中心线两侧。
        let flank_rotation = dimensions.half_tooth_thickness_angle + pitch_polar_angle;
        let counter_clockwise = bezier_flank(
            &involute,
            start,
            end,
            segments_per_flank,
            flank_rotation,
            false,
        );
        let clockwise = bezier_flank(
            &involute,
            start,
            end,
            segments_per_flank,
            flank_rotation,
            true,
        );
        Ok(SpurGearToothFlanks {
            counter_clockwise,
            clockwise,
            involute_start_radius: start_radius,
            involute_end_radius: dimensions.addendum_radius,
        })
    }
}

fn bezier_flank<T: FloatScalar>(
    involute: &Involute<T>,
    start: T,
    end: T,
    count: usize,
    rotation: T,
    mirror: bool,
) -> Vec<PlanarCubicBezier<T>> {
    let step = (end - start) / T::from_f32(count as f32);
    (0..count)
        .map(|index| {
            let t0 = start + step * T::from_f32(index as f32);
            let t1 = t0 + step;
            let p0 = involute.evaluate(t0);
            let p3 = involute.evaluate(t1);
            let scale = step / T::from_f32(3.0);
            let p1 = p0 + involute.derivative_at(t0) * scale;
            let p2 = p3 - involute.derivative_at(t1) * scale;
            PlanarCubicBezier {
                control_points: [p0, p1, p2, p3].map(|point| transform(point, rotation, mirror)),
            }
        })
        .collect()
}

fn transform<T: FloatScalar>(point: XYZ<T>, rotation: T, mirror: bool) -> [T; 2] {
    let (sine, cosine) = rotation.sin_cos();
    let x = point.x * cosine + point.y * sine;
    let y = point.x * sine - point.y * cosine;
    [x, if mirror { T::ZERO - y } else { y }]
}

fn finite<T: FloatScalar>(value: T) -> bool {
    value.abs() < T::ONE / T::ZERO
}

#[cfg(test)]
mod tests;
