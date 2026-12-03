//! 闭合离散轮廓。

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

/// 拉伸、旋转、扫掠和放样使用的有序轮廓点。
#[derive(Debug, Clone)]
pub struct Profile {
    /// 轮廓点，闭合轮廓不重复首点。
    pub points: Vec<XYZ<f32>>,
}

impl Profile {
    /// 创建轮廓。
    pub fn new(points: Vec<XYZ<f32>>) -> Self { Self { points } }

    /// 创建位于 XY 平面的中心矩形。
    pub fn rectangle(width: f32, height: f32) -> Self {
        let half_width = width * 0.5;
        let half_height = height * 0.5;
        Self { points: vec![
            XYZ::new(-half_width, -half_height, 0.0),
            XYZ::new(half_width, -half_height, 0.0),
            XYZ::new(half_width, half_height, 0.0),
            XYZ::new(-half_width, half_height, 0.0),
        ] }
    }

    /// 创建位于 XY 平面的圆形离散轮廓。
    pub fn circle(radius: f32, segments: usize) -> Self {
        if !radius.is_finite() || radius <= 0.0 || segments < 3 { return Self { points: Vec::new() }; }
        let mut points = Vec::with_capacity(segments);
        for index in 0..segments {
            let angle = core::f32::consts::TAU * index as f32 / segments as f32;
            points.push(XYZ::new(radius * angle.cos(), radius * angle.sin(), 0.0));
        }
        Self { points }
    }
}
