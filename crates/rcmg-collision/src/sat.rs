//! SAT 算法（Separating Axis Theorem）
//!
//! 用于检测两个凸多边形是否相交。
//! SAT 定理：如果两个凸多边形不相交，则存在一条分离轴，
//! 使得两个多边形在该轴上的投影不重叠。

use rcmg_core::XYZ;

extern crate alloc;
use alloc::vec::Vec;

/// 投影结果
#[derive(Debug, Clone, Copy)]
struct Projection {
    min: f32,
    max: f32,
}

impl Projection {
    /// 检查两个投影是否重叠
    fn overlaps(&self, other: &Projection) -> bool {
        self.min <= other.max && other.min <= self.max
    }

    /// 已重叠时，将自身移至另一投影外侧接触位置的最短有向平移。
    fn separating_translation(&self, other: &Projection) -> f32 {
        let negative = other.min - self.max;
        let positive = other.max - self.min;
        if -negative <= positive {
            negative
        } else {
            positive
        }
    }
}

/// 凸多边形（2D）
#[derive(Debug, Clone)]
pub struct Polygon2D {
    /// 顶点列表（逆时针顺序）
    pub vertices: Vec<XYZ<f32>>,
}

impl Polygon2D {
    /// 创建新的多边形
    pub fn new(vertices: Vec<XYZ<f32>>) -> Self {
        Self { vertices }
    }

    /// 获取边的法线（用作分离轴）
    fn get_axes(&self) -> Vec<XYZ<f32>> {
        let mut axes = Vec::new();
        let n = self.vertices.len();

        for i in 0..n {
            let v1 = self.vertices[i];
            let v2 = self.vertices[(i + 1) % n];
            let edge = v2 - v1;

            // 2D 法线：(x, y) -> (-y, x)
            let normal = XYZ::new(-edge.y, edge.x, 0.0).normalize();
            axes.push(normal);
        }

        axes
    }

    /// 在给定轴上投影
    fn project(&self, axis: XYZ<f32>) -> Projection {
        let mut min = f32::MAX;
        let mut max = f32::MIN;

        for vertex in &self.vertices {
            let projection = vertex.dot(axis);
            min = min.min(projection);
            max = max.max(projection);
        }

        Projection { min, max }
    }
}

/// SAT 碰撞检测结果
#[derive(Debug, Clone, Copy)]
pub struct SATResult {
    /// 是否相交
    pub intersects: bool,
    /// 将第一个多边形 A 平移至与 B 接触、内部不再重叠的最小向量。
    pub mtv: XYZ<f32>,
    /// 穿透深度
    pub depth: f32,
}

/// SAT 算法
pub struct SAT;

impl SAT {
    /// 检测两个凸多边形是否相交
    pub fn intersects_2d(a: &Polygon2D, b: &Polygon2D) -> SATResult {
        let mut min_overlap = f32::MAX;
        let mut min_axis = XYZ::new(1.0, 0.0, 0.0);

        // 两组边法线走同一投影核；包含时区间交叠长度并不是移出的距离。
        for axis in a.get_axes().into_iter().chain(b.get_axes()) {
            let proj_a = a.project(axis);
            let proj_b = b.project(axis);

            if !proj_a.overlaps(&proj_b) {
                return SATResult {
                    intersects: false,
                    mtv: XYZ::new(0.0, 0.0, 0.0),
                    depth: 0.0,
                };
            }

            let translation = proj_a.separating_translation(&proj_b);
            let overlap = translation.abs();
            if overlap < min_overlap {
                min_overlap = overlap;
                min_axis = if translation < 0.0 { -axis } else { axis };
            }
        }

        SATResult {
            intersects: true,
            mtv: min_axis * min_overlap,
            depth: min_overlap,
        }
    }
}

/// 矩形（AABB）
#[derive(Debug, Clone, Copy)]
pub struct Rectangle {
    /// 中心
    pub center: XYZ<f32>,
    /// 半尺寸
    pub half_extents: XYZ<f32>,
}

impl Rectangle {
    /// 创建新的矩形
    pub fn new(center: XYZ<f32>, half_extents: XYZ<f32>) -> Self {
        Self {
            center,
            half_extents,
        }
    }

    /// 转换为多边形
    pub fn to_polygon(&self) -> Polygon2D {
        let hx = self.half_extents.x;
        let hy = self.half_extents.y;
        let cx = self.center.x;
        let cy = self.center.y;

        Polygon2D::new(alloc::vec![
            XYZ::new(cx - hx, cy - hy, 0.0),
            XYZ::new(cx + hx, cy - hy, 0.0),
            XYZ::new(cx + hx, cy + hy, 0.0),
            XYZ::new(cx - hx, cy + hy, 0.0),
        ])
    }

    /// 快速 AABB-AABB 碰撞检测
    pub fn intersects_aabb(&self, other: &Rectangle) -> bool {
        let dx = (self.center.x - other.center.x).abs();
        let dy = (self.center.y - other.center.y).abs();

        dx <= (self.half_extents.x + other.half_extents.x)
            && dy <= (self.half_extents.y + other.half_extents.y)
    }
}

#[cfg(test)]
mod tests;
