//! 二维多边形

use rcmg_core::XY;
mod area_interval;
pub use area_interval::{LineAreaError, oriented_line_area_exact_f32, oriented_line_area_interval};

#[cfg(not(feature = "std"))]
use alloc::{vec, vec::Vec};

/// 二维多边形
#[derive(Debug, Clone, PartialEq)]
pub struct Polygon2<T = f32> {
    /// 顶点列表（逆时针顺序）
    pub vertices: Vec<XY<T>>,
}

impl<T> Polygon2<T> {
    /// 创建多边形
    pub fn new(vertices: Vec<XY<T>>) -> Self {
        Self { vertices }
    }

    /// 顶点数量，与坐标精度无关。
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }
}

impl Polygon2 {
    /// 创建矩形
    pub fn rectangle(min: XY<f32>, max: XY<f32>) -> Self {
        Self::new(vec![
            XY::new(min.x, min.y),
            XY::new(max.x, min.y),
            XY::new(max.x, max.y),
            XY::new(min.x, max.y),
        ])
    }

    /// 创建正多边形
    pub fn regular(center: XY<f32>, radius: f32, sides: usize) -> Self {
        let mut vertices = Vec::with_capacity(sides);
        let angle_step = 2.0 * core::f32::consts::PI / sides as f32;

        for i in 0..sides {
            let angle = i as f32 * angle_step;
            let x = center.x + radius * angle.cos();
            let y = center.y + radius * angle.sin();
            vertices.push(XY::new(x, y));
        }

        Self::new(vertices)
    }

    /// 离散边界代数面积的绝对值；共享精确 f32 有向面积核，最后舍入为 f32。
    pub fn area(&self) -> f32 {
        if self.vertices.len() < 3 {
            return 0.0;
        }
        let edges = self
            .vertices
            .iter()
            .zip(self.vertices.iter().cycle().skip(1))
            .map(|(a, b)| ([a.x, a.y], [b.x, b.y]));
        oriented_line_area_exact_f32(edges).map_or(f32::NAN, |area| area.estimate().abs() as f32)
    }

    /// 计算周长
    pub fn perimeter(&self) -> f32 {
        if self.vertices.len() < 2 {
            return 0.0;
        }

        let mut perimeter = 0.0;
        for i in 0..self.vertices.len() {
            let j = (i + 1) % self.vertices.len();
            perimeter += (self.vertices[j] - self.vertices[i]).length();
        }

        perimeter
    }

    /// 计算质心
    pub fn centroid(&self) -> XY<f32> {
        if self.vertices.is_empty() {
            return XY::ZERO;
        }

        let mut sum = XY::ZERO;
        for v in &self.vertices {
            sum += *v;
        }

        sum / self.vertices.len() as f32
    }

    /// 保持原射线半开边界的兼容查询；非有限输入不命中。
    /// 需要区分数值拒绝与外部的调用方应使用 `contains_checked`。
    pub fn contains(&self, point: XY<f32>) -> bool {
        self.contains_checked(point).unwrap_or(false)
    }

    /// 通过唯一绕数内核认证原 EvenOdd 规则，不自动包含几何边界。
    pub fn contains_checked(&self, point: XY<f32>) -> Result<bool, crate::WindingError> {
        let result = crate::winding_number(
            [point.x as f64, point.y as f64],
            self.vertices.iter().map(|p| [p.x as f64, p.y as f64]),
        )?;
        Ok(self.vertices.len() >= 3 && result.count & 1 != 0)
    }

    /// 判断简单多边形是否为凸；共线转角允许，非有限及全共线边界返回 false。
    pub fn is_convex(&self) -> bool {
        use crate::certified_predicates::{PredicateSign, orient2d_sign};
        let n = self.vertices.len();
        if n < 3 {
            return false;
        }
        let mut sign = PredicateSign::Zero;
        for i in 0..n {
            let point = |j: usize| {
                let p = self.vertices[j % n];
                [f64::from(p.x), f64::from(p.y)]
            };
            let Ok(turn) = orient2d_sign(point(i), point(i + 1), point(i + 2)) else {
                return false;
            };
            if turn.sign != PredicateSign::Zero {
                if sign != PredicateSign::Zero && sign != turn.sign {
                    return false;
                }
                sign = turn.sign;
            }
        }
        sign != PredicateSign::Zero
    }

    /// 计算包围盒
    pub fn bounding_box(&self) -> (XY<f32>, XY<f32>) {
        if self.vertices.is_empty() {
            return (XY::ZERO, XY::ZERO);
        }

        let mut min = self.vertices[0];
        let mut max = self.vertices[0];

        for v in &self.vertices[1..] {
            min.x = min.x.min(v.x);
            min.y = min.y.min(v.y);
            max.x = max.x.max(v.x);
            max.y = max.y.max(v.y);
        }

        (min, max)
    }

    /// 平移多边形
    pub fn translate(&self, offset: XY<f32>) -> Self {
        Self::new(self.vertices.iter().map(|v| *v + offset).collect())
    }

    /// 缩放多边形（相对于原点）
    pub fn scale(&self, factor: f32) -> Self {
        Self::new(self.vertices.iter().map(|v| *v * factor).collect())
    }

    /// 缩放多边形（相对于中心）
    pub fn scale_around_center(&self, factor: f32) -> Self {
        let center = self.centroid();
        Self::new(
            self.vertices
                .iter()
                .map(|v| center + (*v - center) * factor)
                .collect(),
        )
    }

    /// 旋转多边形（相对于原点）
    pub fn rotate(&self, angle: f32) -> Self {
        let cos_a = angle.cos();
        let sin_a = angle.sin();

        Self::new(
            self.vertices
                .iter()
                .map(|v| XY::new(v.x * cos_a - v.y * sin_a, v.x * sin_a + v.y * cos_a))
                .collect(),
        )
    }

    /// 旋转多边形（相对于中心）
    pub fn rotate_around_center(&self, angle: f32) -> Self {
        let center = self.centroid();
        let cos_a = angle.cos();
        let sin_a = angle.sin();

        Self::new(
            self.vertices
                .iter()
                .map(|v| {
                    let rel = *v - center;
                    center + XY::new(rel.x * cos_a - rel.y * sin_a, rel.x * sin_a + rel.y * cos_a)
                })
                .collect(),
        )
    }
}

impl<T: Clone> Polygon2<T> {
    /// 复制并反转原顶点顺序，不计算新坐标或改变精度。
    pub fn reverse(&self) -> Self {
        let mut vertices = self.vertices.clone();
        vertices.reverse();
        Self::new(vertices)
    }
}

#[cfg(test)]
mod tests;
