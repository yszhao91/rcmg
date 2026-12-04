use super::{
    NoiseTexture, NoiseTextureError as Error, NoiseTextureLimits, PerlinNoiseTextureOptions,
};
use crate::procgen::PerlinNoise;

/// 生成有界的确定性R8 Perlin fBm灰度纹理；坐标不周期化，因此边缘不保证无缝平铺。
pub fn generate_perlin_noise_texture(
    options: PerlinNoiseTextureOptions,
    limits: NoiseTextureLimits,
) -> Result<NoiseTexture, Error> {
    if options.width == 0
        || options.height == 0
        || options.width > limits.max_dimension
        || options.height > limits.max_dimension
    {
        return Err(Error::InvalidDimensions);
    }
    let sample_count = u64::from(options.width)
        .checked_mul(u64::from(options.height))
        .and_then(|count| usize::try_from(count).ok())
        .ok_or(Error::InvalidDimensions)?;
    if sample_count > limits.max_samples {
        return Err(Error::SampleBudget {
            requested: sample_count,
            maximum: limits.max_samples,
        });
    }
    let highest_frequency = f64::from(options.frequency)
        * f64::from(options.lacunarity).powi(options.octaves.saturating_sub(1) as i32);
    if !options.frequency.is_finite()
        || !(0.001..=128.0).contains(&options.frequency)
        || options.octaves == 0
        || options.octaves > limits.max_octaves
        || !options.lacunarity.is_finite()
        || !(1.0..=4.0).contains(&options.lacunarity)
        || !options.persistence.is_finite()
        || !(0.0..=1.0).contains(&options.persistence)
        || !highest_frequency.is_finite()
        || highest_frequency > 1_000_000.0
    {
        return Err(Error::InvalidOptions);
    }

    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(sample_count)
        .map_err(|_| Error::Allocation)?;
    let noise = PerlinNoise::new(options.seed);
    let mut frequency = f64::from(options.frequency);
    let mut amplitudes = Vec::with_capacity(options.octaves as usize);
    let mut amplitude = 1.0_f64;
    let mut total_weight = 0.0;
    for _ in 0..options.octaves {
        amplitudes.push((frequency, amplitude));
        total_weight += amplitude;
        frequency *= f64::from(options.lacunarity);
        amplitude *= f64::from(options.persistence);
    }

    for y in 0..options.height {
        let v = coordinate(y, options.height);
        for x in 0..options.width {
            let u = coordinate(x, options.width);
            let mut sum = 0.0_f64;
            for &(frequency, amplitude) in &amplitudes {
                let sample = noise.noise2d((u * frequency) as f32, (v * frequency) as f32);
                if !sample.is_finite() {
                    return Err(Error::NonFiniteSample);
                }
                sum += f64::from(sample) * amplitude;
            }
            let normalized = (0.5 + 0.5 * sum / total_weight).clamp(0.0, 1.0);
            pixels.push((normalized * 255.0).round() as u8);
        }
    }
    Ok(NoiseTexture {
        width: options.width,
        height: options.height,
        pixels,
    })
}

fn coordinate(index: u32, extent: u32) -> f64 {
    if extent == 1 {
        0.5
    } else {
        f64::from(index) / f64::from(extent - 1)
    }
}
