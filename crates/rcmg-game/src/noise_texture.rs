//! 有界、可复现的二维 Perlin fBm 灰度样本生成。
mod generate;
mod types;

pub use generate::generate_perlin_noise_texture;
pub use types::{NoiseTexture, NoiseTextureError, NoiseTextureLimits, PerlinNoiseTextureOptions};
