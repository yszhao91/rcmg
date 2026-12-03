//! 离散轮廓快速测量。

use super::Profile;

/// 估算直线拉伸体积。
pub fn extrude_volume(profile: &Profile, distance: f32) -> f32 { profile_area(profile) * distance.abs() }

/// 计算轮廓投影到 XY 平面的面积。
pub fn profile_area(profile: &Profile) -> f32 {
    if profile.points.len() < 3 { return 0.0; }
    (0..profile.points.len()).map(|index| {
        let current = profile.points[index];
        let next = profile.points[(index + 1) % profile.points.len()];
        current.x * next.y - next.x * current.y
    }).sum::<f32>().abs() * 0.5
}

/// 计算闭合轮廓三维周长。
pub fn profile_perimeter(profile: &Profile) -> f32 {
    if profile.points.len() < 2 { return 0.0; }
    (0..profile.points.len()).map(|index| {
        (profile.points[(index + 1) % profile.points.len()] - profile.points[index]).length()
    }).sum()
}

/// 计算三维轴对齐包围盒。
pub fn profile_bounding_box(profile: &Profile) -> Option<([f32; 3], [f32; 3])> {
    let first = *profile.points.first()?;
    let mut minimum = [first.x, first.y, first.z];
    let mut maximum = minimum;
    for point in &profile.points[1..] {
        minimum = [minimum[0].min(point.x), minimum[1].min(point.y), minimum[2].min(point.z)];
        maximum = [maximum[0].max(point.x), maximum[1].max(point.y), maximum[2].max(point.z)];
    }
    Some((minimum, maximum))
}
