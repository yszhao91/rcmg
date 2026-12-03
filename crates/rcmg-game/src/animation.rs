//! 动画曲线模块
//!
//! 提供关键帧动画曲线评估

use crate::Vec3;

/// 关键帧
#[derive(Debug, Clone, Copy)]
pub struct Keyframe {
    pub time: f32,
    pub value: f32,
    pub in_tangent: f32,
    pub out_tangent: f32,
}

impl Keyframe {
    pub fn new(time: f32, value: f32) -> Self {
        Self {
            time,
            value,
            in_tangent: 0.0,
            out_tangent: 0.0,
        }
    }

    pub fn with_tangents(time: f32, value: f32, in_tangent: f32, out_tangent: f32) -> Self {
        Self {
            time,
            value,
            in_tangent,
            out_tangent,
        }
    }
}

/// 动画曲线
#[derive(Debug, Clone)]
pub struct AnimationCurve {
    keyframes: Vec<Keyframe>,
}

impl AnimationCurve {
    /// 创建空曲线
    pub fn new() -> Self {
        Self {
            keyframes: Vec::new(),
        }
    }

    /// 从关键帧创建曲线
    pub fn from_keyframes(mut keyframes: Vec<Keyframe>) -> Self {
        keyframes.sort_by(|a, b| a.time.partial_cmp(&b.time).unwrap());
        Self { keyframes }
    }

    /// 添加关键帧
    pub fn add_keyframe(&mut self, keyframe: Keyframe) {
        self.keyframes.push(keyframe);
        self.keyframes
            .sort_by(|a, b| a.time.partial_cmp(&b.time).unwrap());
    }

    /// 评估曲线在指定时间的值
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_game::animation::*;
    ///
    /// let mut curve = AnimationCurve::new();
    /// curve.add_keyframe(Keyframe::new(0.0, 0.0));
    /// curve.add_keyframe(Keyframe::new(1.0, 1.0));
    ///
    /// let value = curve.evaluate(0.5);
    /// assert!((value - 0.5).abs() < 0.1);
    /// ```
    pub fn evaluate(&self, time: f32) -> f32 {
        if self.keyframes.is_empty() {
            return 0.0;
        }

        if self.keyframes.len() == 1 {
            return self.keyframes[0].value;
        }

        // 时间在第一个关键帧之前
        if time <= self.keyframes[0].time {
            return self.keyframes[0].value;
        }

        // 时间在最后一个关键帧之后
        if time >= self.keyframes[self.keyframes.len() - 1].time {
            return self.keyframes[self.keyframes.len() - 1].value;
        }

        // 找到时间所在的区间
        for i in 0..self.keyframes.len() - 1 {
            let k0 = &self.keyframes[i];
            let k1 = &self.keyframes[i + 1];

            if time >= k0.time && time <= k1.time {
                let t = (time - k0.time) / (k1.time - k0.time);
                return hermite_interpolate(k0.value, k0.out_tangent, k1.value, k1.in_tangent, t);
            }
        }

        0.0
    }

    /// 获取曲线的时间范围
    pub fn time_range(&self) -> (f32, f32) {
        if self.keyframes.is_empty() {
            return (0.0, 0.0);
        }

        (
            self.keyframes[0].time,
            self.keyframes[self.keyframes.len() - 1].time,
        )
    }

    /// 获取关键帧数量
    pub fn keyframe_count(&self) -> usize {
        self.keyframes.len()
    }
}

impl Default for AnimationCurve {
    fn default() -> Self {
        Self::new()
    }
}

/// Hermite 插值（用于关键帧之间的平滑过渡）
fn hermite_interpolate(p0: f32, m0: f32, p1: f32, m1: f32, t: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;

    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;

    h00 * p0 + h10 * m0 + h01 * p1 + h11 * m1
}

/// 3D 动画曲线（用于位置、旋转等）
#[derive(Debug, Clone)]
pub struct AnimationCurve3D {
    pub x: AnimationCurve,
    pub y: AnimationCurve,
    pub z: AnimationCurve,
}

impl AnimationCurve3D {
    pub fn new() -> Self {
        Self {
            x: AnimationCurve::new(),
            y: AnimationCurve::new(),
            z: AnimationCurve::new(),
        }
    }

    /// 评估 3D 曲线
    pub fn evaluate(&self, time: f32) -> Vec3 {
        Vec3::new(
            self.x.evaluate(time),
            self.y.evaluate(time),
            self.z.evaluate(time),
        )
    }
}

impl Default for AnimationCurve3D {
    fn default() -> Self {
        Self::new()
    }
}

/// 贝塞尔曲线关键帧（用于更精细的控制）
#[derive(Debug, Clone, Copy)]
pub struct BezierKeyframe {
    pub time: f32,
    pub value: f32,
    pub in_control: (f32, f32),  // (时间偏移, 值偏移)
    pub out_control: (f32, f32), // (时间偏移, 值偏移)
}

impl BezierKeyframe {
    pub fn new(time: f32, value: f32) -> Self {
        Self {
            time,
            value,
            in_control: (0.0, 0.0),
            out_control: (0.0, 0.0),
        }
    }
}

/// 贝塞尔动画曲线
#[derive(Debug, Clone)]
pub struct BezierAnimationCurve {
    keyframes: Vec<BezierKeyframe>,
}

impl BezierAnimationCurve {
    pub fn new() -> Self {
        Self {
            keyframes: Vec::new(),
        }
    }

    pub fn from_keyframes(mut keyframes: Vec<BezierKeyframe>) -> Self {
        keyframes.sort_by(|a, b| a.time.partial_cmp(&b.time).unwrap());
        Self { keyframes }
    }

    pub fn add_keyframe(&mut self, keyframe: BezierKeyframe) {
        self.keyframes.push(keyframe);
        self.keyframes
            .sort_by(|a, b| a.time.partial_cmp(&b.time).unwrap());
    }

    /// 评估贝塞尔曲线
    pub fn evaluate(&self, time: f32) -> f32 {
        if self.keyframes.is_empty() {
            return 0.0;
        }

        if self.keyframes.len() == 1 {
            return self.keyframes[0].value;
        }

        if time <= self.keyframes[0].time {
            return self.keyframes[0].value;
        }

        if time >= self.keyframes[self.keyframes.len() - 1].time {
            return self.keyframes[self.keyframes.len() - 1].value;
        }

        for i in 0..self.keyframes.len() - 1 {
            let k0 = &self.keyframes[i];
            let k1 = &self.keyframes[i + 1];

            if time >= k0.time && time <= k1.time {
                let t = (time - k0.time) / (k1.time - k0.time);

                // 三次贝塞尔插值
                let p0 = k0.value;
                let p1 = k0.value + k0.out_control.1;
                let p2 = k1.value + k1.in_control.1;
                let p3 = k1.value;

                return cubic_bezier(p0, p1, p2, p3, t);
            }
        }

        0.0
    }
}

impl Default for BezierAnimationCurve {
    fn default() -> Self {
        Self::new()
    }
}

/// 三次贝塞尔插值
fn cubic_bezier(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let u = 1.0 - t;
    let tt = t * t;
    let uu = u * u;
    let uuu = uu * u;
    let ttt = tt * t;

    uuu * p0 + 3.0 * uu * t * p1 + 3.0 * u * tt * p2 + ttt * p3
}

/// 动画混合器（用于混合多个动画）
pub struct AnimationBlender {
    curves: Vec<(AnimationCurve, f32)>, // (曲线, 权重)
}

impl AnimationBlender {
    pub fn new() -> Self {
        Self { curves: Vec::new() }
    }

    /// 添加曲线和权重
    pub fn add_curve(&mut self, curve: AnimationCurve, weight: f32) {
        self.curves.push((curve, weight));
    }

    /// 评估混合结果
    pub fn evaluate(&self, time: f32) -> f32 {
        if self.curves.is_empty() {
            return 0.0;
        }

        let mut total_weight = 0.0;
        let mut weighted_sum = 0.0;

        for (curve, weight) in &self.curves {
            weighted_sum += curve.evaluate(time) * weight;
            total_weight += weight;
        }

        if total_weight > 0.0 {
            weighted_sum / total_weight
        } else {
            0.0
        }
    }
}

impl Default for AnimationBlender {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_animation_curve_linear() {
        let mut curve = AnimationCurve::new();
        curve.add_keyframe(Keyframe::new(0.0, 0.0));
        curve.add_keyframe(Keyframe::new(1.0, 1.0));

        assert!((curve.evaluate(0.0) - 0.0).abs() < 1e-5);
        assert!((curve.evaluate(1.0) - 1.0).abs() < 1e-5);
        assert!((curve.evaluate(0.5) - 0.5).abs() < 0.1);
    }

    #[test]
    fn test_animation_curve_clamping() {
        let mut curve = AnimationCurve::new();
        curve.add_keyframe(Keyframe::new(0.0, 0.0));
        curve.add_keyframe(Keyframe::new(1.0, 1.0));

        // 超出范围应该返回边界值
        assert!((curve.evaluate(-1.0) - 0.0).abs() < 1e-5);
        assert!((curve.evaluate(2.0) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_animation_curve_3d() {
        let mut curve = AnimationCurve3D::new();
        curve.x.add_keyframe(Keyframe::new(0.0, 0.0));
        curve.x.add_keyframe(Keyframe::new(1.0, 1.0));
        curve.y.add_keyframe(Keyframe::new(0.0, 0.0));
        curve.y.add_keyframe(Keyframe::new(1.0, 2.0));

        let value = curve.evaluate(0.5);
        assert!((value.x - 0.5).abs() < 0.1);
        assert!((value.y - 1.0).abs() < 0.2);
    }

    #[test]
    fn test_bezier_curve() {
        let mut curve = BezierAnimationCurve::new();
        curve.add_keyframe(BezierKeyframe::new(0.0, 0.0));
        curve.add_keyframe(BezierKeyframe::new(1.0, 1.0));

        assert!((curve.evaluate(0.0) - 0.0).abs() < 1e-5);
        assert!((curve.evaluate(1.0) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_animation_blender() {
        let mut curve1 = AnimationCurve::new();
        curve1.add_keyframe(Keyframe::new(0.0, 0.0));
        curve1.add_keyframe(Keyframe::new(1.0, 1.0));

        let mut curve2 = AnimationCurve::new();
        curve2.add_keyframe(Keyframe::new(0.0, 0.0));
        curve2.add_keyframe(Keyframe::new(1.0, 2.0));

        let mut blender = AnimationBlender::new();
        blender.add_curve(curve1, 0.5);
        blender.add_curve(curve2, 0.5);

        let value = blender.evaluate(1.0);
        assert!((value - 1.5).abs() < 0.1);
    }
}
