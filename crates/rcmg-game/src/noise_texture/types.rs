use std::vec::Vec;

/// 确定性二维 Perlin fBm 灰度图参数；频率表示整张图归一化范围内的基频周期数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PerlinNoiseTextureOptions {
    /// 输出像素宽度。
    pub width: u32,
    /// 输出像素高度。
    pub height: u32,
    /// 显式种子，不依赖系统时间或进程随机状态。
    pub seed: u32,
    /// 基频周期数，合法范围为`0.001..=128`。
    pub frequency: f32,
    /// fBm采样层数，合法范围为`1..=8`。
    pub octaves: u32,
    /// 相邻层频率倍数，合法范围为`1..=4`。
    pub lacunarity: f32,
    /// 相邻层振幅比例，合法范围为`0..=1`。
    pub persistence: f32,
}

impl Default for PerlinNoiseTextureOptions {
    fn default() -> Self {
        Self {
            width: 128,
            height: 128,
            seed: 42,
            frequency: 4.0,
            octaves: 5,
            lacunarity: 2.0,
            persistence: 0.5,
        }
    }
}

/// 像素按行优先排列的单通道无符号8位灰度纹理。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoiseTexture {
    /// 像素宽度。
    pub width: u32,
    /// 像素高度。
    pub height: u32,
    /// R8_UNORM样本，长度严格等于`width * height`。
    pub pixels: Vec<u8>,
}

/// 调用方可配置的分辨率、样本数和fBm工作预算。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoiseTextureLimits {
    /// 每轴允许的最大尺寸。
    pub max_dimension: u32,
    /// 输出样本总数上限。
    pub max_samples: usize,
    /// 每个像素允许的最大噪声层数。
    pub max_octaves: u32,
}

impl Default for NoiseTextureLimits {
    fn default() -> Self {
        Self {
            max_dimension: 4096,
            max_samples: 16_777_216,
            max_octaves: 8,
        }
    }
}

/// 噪声图尺寸、参数、工作预算或数值计算无效。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoiseTextureError {
    /// 宽高必须大于零且不超过调用方维度限制。
    InvalidDimensions,
    /// 频率、倍频、振幅衰减或最大频率不合法。
    InvalidOptions,
    /// 输出样本数超过调用方上限。
    SampleBudget { requested: usize, maximum: usize },
    /// 输出内存申请失败。
    Allocation,
    /// 中间噪声结果非有限数。
    NonFiniteSample,
}

impl core::fmt::Display for NoiseTextureError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidDimensions => f.write_str("噪声纹理尺寸无效"),
            Self::InvalidOptions => f.write_str("Perlin fBm参数无效或最大频率过高"),
            Self::SampleBudget { requested, maximum } => {
                write!(f, "噪声纹理样本数{requested}超过预算{maximum}")
            }
            Self::Allocation => f.write_str("噪声纹理样本分配失败"),
            Self::NonFiniteSample => f.write_str("Perlin fBm产生非有限样本"),
        }
    }
}

impl std::error::Error for NoiseTextureError {}
