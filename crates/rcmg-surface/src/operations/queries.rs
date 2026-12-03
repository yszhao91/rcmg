//! 曲面操作
//!
//! 提供曲面的偏移、求交、投影、裁剪等操作。

use crate::nurbs::NurbsSurface;
use rcmg_core::XYZ;

/// 曲面操作 trait
pub trait SurfaceOperations {
    /// 计算曲面面积（近似）
    fn area(&self, u_samples: usize, v_samples: usize) -> f32;

    /// 计算曲面的包围盒
    fn bounding_box(&self, u_samples: usize, v_samples: usize) -> (XYZ<f32>, XYZ<f32>);

    /// 判断点是否在曲面上（在给定容差内）
    fn contains_point(&self, point: XYZ<f32>, tolerance: f32) -> bool;

    /// 找到曲面上最接近给定点的参数
    fn closest_point(&self, point: XYZ<f32>) -> (f32, f32);
}

impl SurfaceOperations for NurbsSurface {
    fn area(&self, u_samples: usize, v_samples: usize) -> f32 {
        let mut total_area = 0.0;

        let du = 1.0 / (u_samples - 1) as f32;
        let dv = 1.0 / (v_samples - 1) as f32;

        for i in 0..u_samples - 1 {
            for j in 0..v_samples - 1 {
                let u0 = i as f32 * du;
                let u1 = (i + 1) as f32 * du;
                let v0 = j as f32 * dv;
                let v1 = (j + 1) as f32 * dv;

                // 计算四个角点
                let p00 = self.evaluate(u0, v0);
                let p10 = self.evaluate(u1, v0);
                let p01 = self.evaluate(u0, v1);
                let p11 = self.evaluate(u1, v1);

                // 将四边形分成两个三角形计算面积
                let area1 = triangle_area(p00, p10, p11);
                let area2 = triangle_area(p00, p11, p01);

                total_area += area1 + area2;
            }
        }

        total_area
    }

    fn bounding_box(&self, u_samples: usize, v_samples: usize) -> (XYZ<f32>, XYZ<f32>) {
        let mut min = XYZ::new(f32::MAX, f32::MAX, f32::MAX);
        let mut max = XYZ::new(f32::MIN, f32::MIN, f32::MIN);

        for i in 0..u_samples {
            let u = i as f32 / (u_samples - 1) as f32;
            for j in 0..v_samples {
                let v = j as f32 / (v_samples - 1) as f32;
                let p = self.evaluate(u, v);

                min.x = min.x.min(p.x);
                min.y = min.y.min(p.y);
                min.z = min.z.min(p.z);

                max.x = max.x.max(p.x);
                max.y = max.y.max(p.y);
                max.z = max.z.max(p.z);
            }
        }

        (min, max)
    }

    fn contains_point(&self, point: XYZ<f32>, tolerance: f32) -> bool {
        // 使用网格采样检查点是否在曲面上
        let samples = 20;
        let tolerance_sq = tolerance * tolerance;

        for i in 0..samples {
            let u = i as f32 / (samples - 1) as f32;
            for j in 0..samples {
                let v = j as f32 / (samples - 1) as f32;
                let p = self.evaluate(u, v);

                let dist_sq =
                    (p.x - point.x).powi(2) + (p.y - point.y).powi(2) + (p.z - point.z).powi(2);

                if dist_sq < tolerance_sq {
                    return true;
                }
            }
        }

        false
    }

    fn closest_point(&self, point: XYZ<f32>) -> (f32, f32) {
        // 使用网格搜索找到最接近的参数
        let samples = 20;
        let mut best_u = 0.5;
        let mut best_v = 0.5;
        let mut best_dist = f32::MAX;

        // 粗略搜索
        for i in 0..samples {
            let u = i as f32 / (samples - 1) as f32;
            for j in 0..samples {
                let v = j as f32 / (samples - 1) as f32;
                let p = self.evaluate(u, v);

                let dist =
                    (p.x - point.x).powi(2) + (p.y - point.y).powi(2) + (p.z - point.z).powi(2);

                if dist < best_dist {
                    best_dist = dist;
                    best_u = u;
                    best_v = v;
                }
            }
        }

        // 精细搜索（梯度下降）
        let mut u = best_u;
        let mut v = best_v;
        let step = 0.01;
        let iterations = 10;

        for _ in 0..iterations {
            let p = self.evaluate(u, v);
            let dist = (p - point).length();

            // 计算梯度
            let h = 0.001;
            let pu = self.evaluate(u + h, v);
            let pv = self.evaluate(u, v + h);

            let grad_u = ((pu - point).length() - dist) / h;
            let grad_v = ((pv - point).length() - dist) / h;

            // 梯度下降
            u -= grad_u * step;
            v -= grad_v * step;

            // 限制在 [0, 1] 范围内
            u = u.clamp(0.0, 1.0);
            v = v.clamp(0.0, 1.0);
        }

        (u, v)
    }
}

/// 计算三角形面积
fn triangle_area(p0: XYZ<f32>, p1: XYZ<f32>, p2: XYZ<f32>) -> f32 {
    let v1 = p1 - p0;
    let v2 = p2 - p0;
    v1.cross(v2).length() * 0.5
}
