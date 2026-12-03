//! 占用网络（Occupancy Network）
//!
//! MLP 与 sigmoid 的 CPU 前向查询；零权重初始化，不提供训练或预训练形状。

use rcmg_core::XYZ;

mod extraction;

#[cfg(not(feature = "std"))]
use alloc::{vec, vec::Vec};

use super::implicit::{MLPLayer, relu, sigmoid};

/// 占用网络
///
/// 输出占用分数；只有配置适当权重后才具有形状分类意义，未提供训练过程。
#[derive(Clone, Debug)]
pub struct OccupancyNetwork {
    /// MLP 层
    pub layers: Vec<MLPLayer>,
}

impl OccupancyNetwork {
    /// 创建新的占用网络
    ///
    /// # 参数
    /// - `hidden_dims`: 隐藏层维度列表
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_ai::neural::occupancy::OccupancyNetwork;
    ///
    /// // 3 输入 -> 128 -> 128 -> 1 输出
    /// let network = OccupancyNetwork::new(&[128, 128]);
    /// assert_eq!(network.layers.len(), 3);
    /// ```
    pub fn new(hidden_dims: &[usize]) -> Self {
        let mut layers = Vec::new();

        if !hidden_dims.is_empty() {
            // 输入层
            layers.push(MLPLayer::new(3, hidden_dims[0]));

            // 隐藏层
            for i in 0..hidden_dims.len() - 1 {
                layers.push(MLPLayer::new(hidden_dims[i], hidden_dims[i + 1]));
            }

            // 输出层
            if let Some(&last_dim) = hidden_dims.last() {
                layers.push(MLPLayer::new(last_dim, 1));
            }
        }

        Self { layers }
    }

    /// 查询占用概率
    ///
    /// # 参数
    /// - `p`: 3D 坐标
    ///
    /// # 返回
    /// 占用概率（0.0 = 空，1.0 = 占用）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_core::XYZ;
    /// use rcmg_ai::neural::occupancy::OccupancyNetwork;
    ///
    /// let network = OccupancyNetwork::new(&[64, 64]);
    /// let p = XYZ::new(0.5, 0.5, 0.5);
    /// let occupancy = network.query(p);
    ///
    /// assert!(occupancy >= 0.0 && occupancy <= 1.0);
    /// ```
    pub fn query(&self, p: XYZ<f32>) -> f32 {
        let mut x = vec![p.x, p.y, p.z];

        for (i, layer) in self.layers.iter().enumerate() {
            x = layer.forward(&x);

            if i < self.layers.len() - 1 {
                // 隐藏层使用 ReLU
                x = x.iter().map(|&xi| relu(xi)).collect();
            } else {
                // 输出层使用 Sigmoid（映射到 [0, 1]）
                x = x.iter().map(|&xi| sigmoid(xi)).collect();
            }
        }

        x[0]
    }

    /// 批量查询占用概率
    pub fn query_batch(&self, points: &[XYZ<f32>]) -> Vec<f32> {
        points.iter().map(|&p| self.query(p)).collect()
    }
}

/// 条件占用网络
///
/// 支持条件向量的前向网络；默认零权重，条件编码/解码器均需调用方赋值。
#[derive(Clone, Debug)]
pub struct ConditionalOccupancyNetwork {
    /// 编码器层（将条件向量编码）
    pub encoder: Vec<MLPLayer>,
    /// 解码器层（结合坐标和条件编码预测占用）
    pub decoder: Vec<MLPLayer>,
    /// 条件向量维度
    pub condition_dim: usize,
}

impl ConditionalOccupancyNetwork {
    /// 创建新的条件占用网络
    ///
    /// # 参数
    /// - `condition_dim`: 条件向量维度
    /// - `encoder_dims`: 编码器隐藏层维度
    /// - `decoder_dims`: 解码器隐藏层维度
    pub fn new(condition_dim: usize, encoder_dims: &[usize], decoder_dims: &[usize]) -> Self {
        let mut encoder = Vec::new();
        let mut decoder = Vec::new();

        // 编码器：条件向量 -> 潜在编码
        if !encoder_dims.is_empty() {
            encoder.push(MLPLayer::new(condition_dim, encoder_dims[0]));
            for i in 0..encoder_dims.len() - 1 {
                encoder.push(MLPLayer::new(encoder_dims[i], encoder_dims[i + 1]));
            }
        }

        // 解码器：(坐标 + 潜在编码) -> 占用
        if !decoder_dims.is_empty() {
            let latent_dim = encoder_dims.last().copied().unwrap_or(condition_dim);
            decoder.push(MLPLayer::new(3 + latent_dim, decoder_dims[0]));
            for i in 0..decoder_dims.len() - 1 {
                decoder.push(MLPLayer::new(decoder_dims[i], decoder_dims[i + 1]));
            }
            if let Some(&last_dim) = decoder_dims.last() {
                decoder.push(MLPLayer::new(last_dim, 1));
            }
        }

        Self {
            encoder,
            decoder,
            condition_dim,
        }
    }

    /// 查询占用概率（带条件）
    ///
    /// # 参数
    /// - `p`: 3D 坐标
    /// - `condition`: 条件向量
    ///
    /// # 返回
    /// 占用概率
    pub fn query(&self, p: XYZ<f32>, condition: &[f32]) -> f32 {
        // 编码条件向量
        let mut latent = condition.to_vec();
        for layer in &self.encoder {
            latent = layer.forward(&latent);
            latent = latent.iter().map(|&x| relu(x)).collect();
        }

        // 拼接坐标和潜在编码
        let mut x = vec![p.x, p.y, p.z];
        x.extend_from_slice(&latent);

        // 解码
        for (i, layer) in self.decoder.iter().enumerate() {
            x = layer.forward(&x);

            if i < self.decoder.len() - 1 {
                x = x.iter().map(|&xi| relu(xi)).collect();
            } else {
                x = x.iter().map(|&xi| sigmoid(xi)).collect();
            }
        }

        x[0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_occupancy_network() {
        let network = OccupancyNetwork::new(&[128, 128]);
        assert_eq!(network.layers.len(), 3);

        let p = XYZ::new(0.5, 0.5, 0.5);
        let occupancy = network.query(p);

        // 占用概率应该在 [0, 1] 范围内
        assert!((0.0..=1.0).contains(&occupancy));
    }

    #[test]
    fn test_query_batch() {
        let network = OccupancyNetwork::new(&[64]);

        let points = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        ];

        let occupancies = network.query_batch(&points);
        assert_eq!(occupancies.len(), 3);

        for occ in &occupancies {
            assert!(*occ >= 0.0 && *occ <= 1.0);
        }
    }

    #[test]
    fn test_extract_surface() {
        let network = OccupancyNetwork::new(&[32]);

        let bounds_min = XYZ::new(-1.0, -1.0, -1.0);
        let bounds_max = XYZ::new(1.0, 1.0, 1.0);

        let surface = network.extract_surface(bounds_min, bounds_max, 4, 0.5);

        // 应该返回一些点（具体数量取决于网络权重）
        assert!(surface.len() <= 4 * 4 * 4);
    }

    #[test]
    fn test_conditional_occupancy_network() {
        let network = ConditionalOccupancyNetwork::new(16, &[32], &[64, 64]);

        assert_eq!(network.condition_dim, 16);
        assert_eq!(network.encoder.len(), 1);
        assert_eq!(network.decoder.len(), 3);

        let p = XYZ::new(0.5, 0.5, 0.5);
        let condition = vec![0.0; 16];

        let occupancy = network.query(p, &condition);
        assert!((0.0..=1.0).contains(&occupancy));
    }
}
