//! 有限凸选择体及其基础分类运算。

use core::fmt;

use rcmg_core::XYZ;

use crate::AABB;

/// 凸体与包围盒的空间关系。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvexVolumeRelation {
    /// 两者完全分离。
    Outside,
    /// 两者部分相交或接触边界。
    Intersecting,
    /// 包围盒完全位于凸体内部。
    Inside,
}

/// 以 `normal.dot(point) + offset <= 0` 表示内部的半空间。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HalfSpace3 {
    /// 指向半空间外部的单位法向。
    pub normal: XYZ<f32>,
    /// 平面方程常数项。
    pub offset: f32,
}

impl HalfSpace3 {
    /// 返回点到边界平面的有符号距离。
    pub fn signed_distance(self, point: XYZ<f32>) -> f32 {
        self.signed_distance_wide(point) as f32
    }

    // 同一个平面方程正文；线段裁剪不先收窄距离而丢失小跨度或溢出有限点积。
    fn signed_distance_wide(self, point: XYZ<f32>) -> f64 {
        wide(self.normal).dot(wide(point)) + f64::from(self.offset)
    }
}

/// 由近、远平面四角构造的有限六平面凸体。
#[derive(Debug, Clone, PartialEq)]
pub struct ConvexVolume {
    planes: [HalfSpace3; 6],
    corners: [XYZ<f32>; 8],
    bounds: AABB,
}

/// 凸体输入退化或包含非有限坐标。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConvexVolumeError;

impl fmt::Display for ConvexVolumeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("凸选择体角点非有限或平面退化")
    }
}

impl ConvexVolume {
    /// 从依次环绕的四个近面角点和对应四个远面角点构建凸体。
    pub fn from_corners(corners: [XYZ<f32>; 8]) -> Result<Self, ConvexVolumeError> {
        if corners.iter().any(|point| !finite(*point)) {
            return Err(ConvexVolumeError);
        }
        let center = corners
            .iter()
            .copied()
            .fold(XYZ::new(0_f64, 0., 0.), |sum, point| sum + wide(point))
            / 8.0;
        let faces = [
            [0, 1, 2],
            [4, 7, 6],
            [0, 4, 5],
            [1, 5, 6],
            [2, 6, 7],
            [3, 7, 4],
        ];
        let mut planes = [HalfSpace3 {
            normal: XYZ::ZERO,
            offset: 0.0,
        }; 6];
        for (output, indices) in planes.iter_mut().zip(faces) {
            *output = oriented_plane(
                corners[indices[0]],
                corners[indices[1]],
                corners[indices[2]],
                center,
            )?;
        }
        Ok(Self {
            planes,
            corners,
            bounds: AABB::from_points(&corners),
        })
    }

    /// 返回六个内部半空间。
    pub const fn planes(&self) -> &[HalfSpace3; 6] {
        &self.planes
    }

    /// 返回近面四角和对应远面四角。
    pub const fn corners(&self) -> &[XYZ<f32>; 8] {
        &self.corners
    }

    /// 返回凸体的保守轴对齐包围盒。
    pub const fn bounds(&self) -> &AABB {
        &self.bounds
    }

    /// 判断点是否位于凸体内部或边界上。
    pub fn contains_point(&self, point: XYZ<f32>, tolerance: f32) -> bool {
        self.planes
            .iter()
            .all(|plane| plane.signed_distance(point) <= tolerance)
    }

    /// 对 AABB 执行六平面分类。
    pub fn classify_aabb(&self, bounds: &AABB, tolerance: f32) -> ConvexVolumeRelation {
        let corners = aabb_corners(bounds);
        let mut intersects = false;
        for plane in self.planes {
            let outside = corners
                .iter()
                .filter(|point| plane.signed_distance(**point) > tolerance)
                .count();
            if outside == corners.len() {
                return ConvexVolumeRelation::Outside;
            }
            intersects |= outside > 0;
        }
        if intersects {
            ConvexVolumeRelation::Intersecting
        } else {
            ConvexVolumeRelation::Inside
        }
    }

    /// 判断有限线段是否穿过或接触凸体。
    pub fn intersects_segment(&self, start: XYZ<f32>, end: XYZ<f32>, tolerance: f32) -> bool {
        let mut enter = 0.0_f64;
        let mut exit = 1.0_f64;
        for plane in self.planes {
            let start_distance = plane.signed_distance_wide(start) - f64::from(tolerance);
            let end_distance = plane.signed_distance_wide(end) - f64::from(tolerance);
            if !start_distance.is_finite() || !end_distance.is_finite() {
                return false;
            }
            if start_distance > 0.0 && end_distance > 0.0 {
                return false;
            }
            let delta = end_distance - start_distance;
            // 平面平行只按真实零差；EPS是无量纲机器常数，不能作为世界长度门。
            if delta == 0.0 {
                continue;
            }
            let parameter = -start_distance / delta;
            if start_distance > 0.0 {
                enter = enter.max(parameter);
            }
            if end_distance > 0.0 {
                exit = exit.min(parameter);
            }
            if enter > exit {
                return false;
            }
        }
        true
    }
}

fn oriented_plane(
    a: XYZ<f32>,
    b: XYZ<f32>,
    c: XYZ<f32>,
    inside: XYZ<f64>,
) -> Result<HalfSpace3, ConvexVolumeError> {
    // f32有限输入精确扩宽；差/叉/二阶长度的指数界在f64内安全，不用世界面积epsilon。
    // 极端消去/输出不可表示仍明确拒绝，不承诺任意动态范围下的平面幅值误差界。
    let [a, b, c] = [a, b, c].map(wide);
    let mut noncollinear = false;
    for [i, j] in [[0, 1], [1, 2], [2, 0]] {
        let xy = |p: XYZ<f64>| [p[i], p[j]];
        let sign = crate::orient2d_sign(xy(a), xy(b), xy(c))
            .map_err(|_| ConvexVolumeError)?
            .sign;
        if sign != crate::PredicateSign::Zero {
            noncollinear = true;
            break;
        }
    }
    if !noncollinear {
        return Err(ConvexVolumeError);
    }
    let raw = (b - a).cross(c - a);
    let length = raw.length();
    if !length.is_finite() || length <= 0.0 {
        return Err(ConvexVolumeError);
    }
    let mut normal = raw / length;
    let mut offset = -normal.dot(a);
    if normal.dot(inside - a) > 0.0 {
        normal = -normal;
        offset = -offset;
    }
    let normal = XYZ::new(normal.x as f32, normal.y as f32, normal.z as f32);
    let offset = offset as f32;
    if !finite(normal) || !offset.is_finite() {
        return Err(ConvexVolumeError);
    }
    Ok(HalfSpace3 { normal, offset })
}

fn aabb_corners(bounds: &AABB) -> [XYZ<f32>; 8] {
    let min = bounds.min;
    let max = bounds.max;
    [
        XYZ::new(min.x, min.y, min.z),
        XYZ::new(max.x, min.y, min.z),
        XYZ::new(max.x, max.y, min.z),
        XYZ::new(min.x, max.y, min.z),
        XYZ::new(min.x, min.y, max.z),
        XYZ::new(max.x, min.y, max.z),
        XYZ::new(max.x, max.y, max.z),
        XYZ::new(min.x, max.y, max.z),
    ]
}

fn finite(point: XYZ<f32>) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

// 只适配原Core数值类型，不另写向量/叉积/归一算法。
fn wide(point: XYZ<f32>) -> XYZ<f64> {
    XYZ::new(f64::from(point.x), f64::from(point.y), f64::from(point.z))
}

#[cfg(test)]
#[path = "convex_volume/tests.rs"]
mod tests;
