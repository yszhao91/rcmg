//! 隐式几何表示
//!
//! 简单 MLP 的 CPU 前向查询及位置编码；默认零权重，无训练器或预训练几何。

use rcmg_core::XYZ;

#[cfg(not(feature = "std"))]
use alloc::{vec, vec::Vec};

/// 可手动设置权重的 MLP 前向层；构造时权重/偏置为零，不含训练过程。
#[derive(Clone, Debug)]
pub struct MLPLayer {
    /// 权重矩阵（输出维度 × 输入维度）
    pub weights: Vec<Vec<f32>>,
    /// 偏置向量
    pub bias: Vec<f32>,
}

impl MLPLayer {
    /// 创建新的 MLP 层
    ///
    /// # 参数
    /// - `input_dim`: 输入维度
    /// - `output_dim`: 输出维度
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_ai::neural::implicit::MLPLayer;
    ///
    /// let layer = MLPLayer::new(3, 64);
    /// assert_eq!(layer.weights.len(), 64);
    /// assert_eq!(layer.weights[0].len(), 3);
    /// ```
    pub fn new(input_dim: usize, output_dim: usize) -> Self {
        let weights = vec![vec![0.0; input_dim]; output_dim];
        let bias = vec![0.0; output_dim];
        Self { weights, bias }
    }

    /// 前向传播
    pub fn forward(&self, input: &[f32]) -> Vec<f32> {
        self.weights
            .iter()
            .zip(self.bias.iter())
            .map(|(w, &b)| {
                let sum: f32 = w.iter().zip(input.iter()).map(|(wi, xi)| wi * xi).sum();
                sum + b
            })
            .collect()
    }
}

/// ReLU 激活函数
pub fn relu(x: f32) -> f32 {
    x.max(0.0)
}

/// Sigmoid 激活函数
pub fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

/// Tanh 激活函数
pub fn tanh(x: f32) -> f32 {
    x.tanh()
}

/// 隐式 SDF 网络
///
/// 将坐标映射为一个标量；SDF 含义依赖调用方提供的权重，不自动保证距离性质。
#[derive(Clone, Debug)]
pub struct ImplicitSDFNetwork {
    /// MLP 层
    pub layers: Vec<MLPLayer>,
}

impl ImplicitSDFNetwork {
    /// 创建新的隐式 SDF 网络
    ///
    /// # 参数
    /// - `hidden_dims`: 隐藏层维度列表
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_ai::neural::implicit::ImplicitSDFNetwork;
    ///
    /// // 3 输入 -> 64 -> 64 -> 1 输出
    /// let network = ImplicitSDFNetwork::new(&[64, 64]);
    /// assert_eq!(network.layers.len(), 3);
    /// ```
    pub fn new(hidden_dims: &[usize]) -> Self {
        let mut layers = Vec::new();

        // 输入层：3D 坐标 -> 第一个隐藏层
        if !hidden_dims.is_empty() {
            layers.push(MLPLayer::new(3, hidden_dims[0]));

            // 隐藏层
            for i in 0..hidden_dims.len() - 1 {
                layers.push(MLPLayer::new(hidden_dims[i], hidden_dims[i + 1]));
            }

            // 输出层：最后一个隐藏层 -> 1（SDF 值）
            if let Some(&last_dim) = hidden_dims.last() {
                layers.push(MLPLayer::new(last_dim, 1));
            }
        }

        Self { layers }
    }

    /// 查询 SDF 值
    ///
    /// # 参数
    /// - `p`: 3D 坐标
    ///
    /// # 返回
    /// SDF 值
    pub fn query(&self, p: XYZ<f32>) -> f32 {
        let mut x = vec![p.x, p.y, p.z];

        for (i, layer) in self.layers.iter().enumerate() {
            x = layer.forward(&x);

            // 对隐藏层应用 ReLU，输出层不激活
            if i < self.layers.len() - 1 {
                x = x.iter().map(|&xi| relu(xi)).collect();
            }
        }

        x[0]
    }

    /// 批量查询 SDF 值
    pub fn query_batch(&self, points: &[XYZ<f32>]) -> Vec<f32> {
        points.iter().map(|&p| self.query(p)).collect()
    }
}

/// 位置编码（Positional Encoding）
///
/// 用于提高神经网络对高频细节的表达能力
///
/// # 参数
/// - `x`: 输入坐标
/// - `num_frequencies`: 频率数量
///
/// # 返回
/// 编码后的特征向量
///
/// # 示例
///
/// ```
/// use rcmg_core::XYZ;
/// use rcmg_ai::neural::implicit::positional_encoding;
///
/// let p = XYZ::new(0.5, 0.5, 0.5);
/// let encoded = positional_encoding(p, 4);
///
/// // 3 * (1 + 2 * 4) = 27 维
/// assert_eq!(encoded.len(), 27);
/// ```
pub fn positional_encoding(x: XYZ<f32>, num_frequencies: usize) -> Vec<f32> {
    let mut result = Vec::new();

    // 原始坐标
    result.push(x.x);
    result.push(x.y);
    result.push(x.z);

    // 正弦余弦编码
    for i in 0..num_frequencies {
        let freq = 2.0_f32.powi(i as i32);

        result.push((freq * x.x).sin());
        result.push((freq * x.x).cos());

        result.push((freq * x.y).sin());
        result.push((freq * x.y).cos());

        result.push((freq * x.z).sin());
        result.push((freq * x.z).cos());
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mlp_layer() {
        let layer = MLPLayer::new(3, 64);
        assert_eq!(layer.weights.len(), 64);
        assert_eq!(layer.weights[0].len(), 3);
        assert_eq!(layer.bias.len(), 64);
    }

    #[test]
    fn test_mlp_forward() {
        let mut layer = MLPLayer::new(2, 1);
        layer.weights[0] = vec![1.0, 2.0];
        layer.bias[0] = 0.5;

        let input = vec![1.0, 2.0];
        let output = layer.forward(&input);

        assert_eq!(output.len(), 1);
        assert!((output[0] - 5.5).abs() < 1e-6); // 1*1 + 2*2 + 0.5 = 5.5
    }

    #[test]
    fn test_activation_functions() {
        assert_eq!(relu(-1.0), 0.0);
        assert_eq!(relu(1.0), 1.0);

        assert!((sigmoid(0.0) - 0.5).abs() < 1e-6);
        assert!(sigmoid(10.0) > 0.9);
        assert!(sigmoid(-10.0) < 0.1);

        assert!((tanh(0.0)).abs() < 1e-6);
        assert!(tanh(10.0) > 0.9);
        assert!(tanh(-10.0) < -0.9);
    }

    #[test]
    fn test_implicit_sdf_network() {
        let network = ImplicitSDFNetwork::new(&[64, 64]);
        assert_eq!(network.layers.len(), 3);

        let p = XYZ::new(0.5, 0.5, 0.5);
        let sdf = network.query(p);

        // 未训练的网络应该返回一个值（可能是 0）
        assert!(sdf.is_finite());
    }

    #[test]
    fn test_query_batch() {
        let network = ImplicitSDFNetwork::new(&[32]);

        let points = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        ];

        let sdfs = network.query_batch(&points);
        assert_eq!(sdfs.len(), 3);
    }

    #[test]
    fn test_positional_encoding() {
        let p = XYZ::new(0.5, 0.5, 0.5);
        let encoded = positional_encoding(p, 4);

        // 3 + 3 * 2 * 4 = 27
        assert_eq!(encoded.len(), 27);

        // 前三个应该是原始坐标
        assert_eq!(encoded[0], 0.5);
        assert_eq!(encoded[1], 0.5);
        assert_eq!(encoded[2], 0.5);
    }
}
