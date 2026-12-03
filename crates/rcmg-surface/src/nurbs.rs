//! NURBS 曲面
//!
//! 非均匀有理 B 样条曲面，用于 CAD 和工程建模。

use alloc::vec::Vec;
use rcmg_core::XYZ;

/// NURBS 曲面
///
/// 由控制点网格、节点向量和权重定义的参数曲面。
///
/// # 示例
///
/// ```
/// use rcmg_surface::nurbs::NurbsSurface;
/// use rcmg_core::XYZ;
///
/// let control_points = vec![
///     vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
///     vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
/// ];
///
/// let u_knots = vec![0.0, 0.0, 1.0, 1.0];
/// let v_knots = vec![0.0, 0.0, 1.0, 1.0];
///
/// let surface = NurbsSurface::new(control_points, u_knots, v_knots, 1, 1);
/// let point = surface.evaluate(0.5, 0.5);
/// ```
#[derive(Debug, Clone)]
pub struct NurbsSurface {
    /// 控制点网格 (u × v)
    pub control_points: Vec<Vec<XYZ<f32>>>,
    /// 权重网格
    pub weights: Vec<Vec<f32>>,
    /// U 方向节点向量
    pub u_knots: Vec<f32>,
    /// V 方向节点向量
    pub v_knots: Vec<f32>,
    /// U 方向次数
    pub u_degree: usize,
    /// V 方向次数
    pub v_degree: usize,
}

impl NurbsSurface {
    /// 创建新的 NURBS 曲面
    pub fn new(
        control_points: Vec<Vec<XYZ<f32>>>,
        u_knots: Vec<f32>,
        v_knots: Vec<f32>,
        u_degree: usize,
        v_degree: usize,
    ) -> Self {
        let u_count = control_points.len();
        let v_count = if u_count > 0 {
            control_points[0].len()
        } else {
            0
        };

        let weights = vec![vec![1.0; v_count]; u_count];

        Self {
            control_points,
            weights,
            u_knots,
            v_knots,
            u_degree,
            v_degree,
        }
    }

    /// 创建带权重的 NURBS 曲面
    pub fn new_with_weights(
        control_points: Vec<Vec<XYZ<f32>>>,
        weights: Vec<Vec<f32>>,
        u_knots: Vec<f32>,
        v_knots: Vec<f32>,
        u_degree: usize,
        v_degree: usize,
    ) -> Self {
        Self {
            control_points,
            weights,
            u_knots,
            v_knots,
            u_degree,
            v_degree,
        }
    }

    /// 使用共同有理位置核求值；允许位置存在而法向奇异的参数。
    /// 保留旧边界span延拓；checked位置/jet入口严格限制原生域。
    /// 无效作者数据或延拓极点明确panic，不把零分母伪装成原点。
    pub fn evaluate(&self, u: f32, v: f32) -> XYZ<f32> {
        crate::nurbs_differential::evaluate_position(self, u, v).expect("NURBS位置求值失败")
    }

    /// 解析法向与jet同源；退化参数无可定义法向时返回NaN，checked入口保留分类。
    pub fn normal(&self, u: f32, v: f32) -> XYZ<f32> {
        crate::nurbs_differential::evaluate_normal(self, u, v).unwrap_or(XYZ::new(
            f32::NAN,
            f32::NAN,
            f32::NAN,
        ))
    }

    /// 生成曲面网格
    pub fn tessellate(&self, u_samples: usize, v_samples: usize) -> Vec<Vec<XYZ<f32>>> {
        let mut mesh = Vec::new();

        for i in 0..u_samples {
            let mut row = Vec::new();
            let u = i as f32 / (u_samples - 1) as f32;

            for j in 0..v_samples {
                let v = j as f32 / (v_samples - 1) as f32;
                row.push(self.evaluate(u, v));
            }

            mesh.push(row);
        }

        mesh
    }
}

#[cfg(test)]
mod tests;
