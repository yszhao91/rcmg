//! 原有有序点列参数化，独立于曲率分析。
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// UV 参数化方法
#[derive(Debug, Clone, Copy)]
pub enum ParameterizationMethod {
    /// 均匀参数化
    Uniform,
    /// 弦长参数化
    ChordLength,
    /// 向心参数化
    Centripetal,
}

/// 为点云生成 UV 参数
pub fn parameterize_points(points: &[XYZ<f32>], method: ParameterizationMethod) -> Vec<(f32, f32)> {
    let n = points.len();
    let mut params = Vec::with_capacity(n);

    match method {
        ParameterizationMethod::Uniform => {
            for i in 0..n {
                let u = i as f32 / (n - 1) as f32;
                params.push((u, 0.0));
            }
        }
        ParameterizationMethod::ChordLength => {
            let mut lengths = vec![0.0];
            let mut total_length = 0.0;

            for i in 1..n {
                let dist = (points[i] - points[i - 1]).length();
                total_length += dist;
                lengths.push(total_length);
            }

            for &length in &lengths {
                let u = if total_length > 0.0 {
                    length / total_length
                } else {
                    0.0
                };
                params.push((u, 0.0));
            }
        }
        ParameterizationMethod::Centripetal => {
            let mut lengths = vec![0.0];
            let mut total_length = 0.0;

            for i in 1..n {
                let dist = (points[i] - points[i - 1]).length().sqrt();
                total_length += dist;
                lengths.push(total_length);
            }

            for &length in &lengths {
                let u = if total_length > 0.0 {
                    length / total_length
                } else {
                    0.0
                };
                params.push((u, 0.0));
            }
        }
    }

    params
}
