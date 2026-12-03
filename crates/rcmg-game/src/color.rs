//! 颜色数学模块
//!
//! 提供颜色空间转换、色调映射等功能

use crate::Vec3;

/// RGB 转 HSV
///
/// # 参数
///
/// - `rgb`: RGB 颜色 (r, g, b) 范围 [0, 1]
///
/// # 返回
///
/// HSV 颜色 (h, s, v)
/// - h: 色调 [0, 360]
/// - s: 饱和度 [0, 1]
/// - v: 明度 [0, 1]
///
/// # 示例
///
/// ```
/// use rcmg_game::color::rgb_to_hsv;
/// use rcmg_game::Vec3;
///
/// let rgb = Vec3::new(1.0, 0.0, 0.0); // 红色
/// let hsv = rgb_to_hsv(rgb);
/// assert!((hsv.x - 0.0).abs() < 1e-5); // 色调 0°
/// ```
pub fn rgb_to_hsv(rgb: Vec3) -> Vec3 {
    let max = rgb.x.max(rgb.y).max(rgb.z);
    let min = rgb.x.min(rgb.y).min(rgb.z);
    let delta = max - min;

    // 明度
    let v = max;

    // 饱和度
    let s = if max > 0.0 { delta / max } else { 0.0 };

    // 色调
    let h = if delta == 0.0 {
        0.0
    } else if max == rgb.x {
        60.0 * (((rgb.y - rgb.z) / delta) % 6.0)
    } else if max == rgb.y {
        60.0 * (((rgb.z - rgb.x) / delta) + 2.0)
    } else {
        60.0 * (((rgb.x - rgb.y) / delta) + 4.0)
    };

    let h = if h < 0.0 { h + 360.0 } else { h };

    Vec3::new(h, s, v)
}

/// HSV 转 RGB
///
/// # 参数
///
/// - `hsv`: HSV 颜色 (h, s, v)
///   - h: 色调 [0, 360]
///   - s: 饱和度 [0, 1]
///   - v: 明度 [0, 1]
///
/// # 返回
///
/// RGB 颜色 (r, g, b) 范围 [0, 1]
pub fn hsv_to_rgb(hsv: Vec3) -> Vec3 {
    let h = hsv.x;
    let s = hsv.y;
    let v = hsv.z;

    if s == 0.0 {
        return Vec3::new(v, v, v);
    }

    let h = h / 60.0;
    let i = h.floor() as i32;
    let f = h - i as f32;

    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));

    match i % 6 {
        0 => Vec3::new(v, t, p),
        1 => Vec3::new(q, v, p),
        2 => Vec3::new(p, v, t),
        3 => Vec3::new(p, q, v),
        4 => Vec3::new(t, p, v),
        _ => Vec3::new(v, p, q),
    }
}

/// RGB 转 HSL
///
/// # 参数
///
/// - `rgb`: RGB 颜色 (r, g, b) 范围 [0, 1]
///
/// # 返回
///
/// HSL 颜色 (h, s, l)
/// - h: 色调 [0, 360]
/// - s: 饱和度 [0, 1]
/// - l: 亮度 [0, 1]
pub fn rgb_to_hsl(rgb: Vec3) -> Vec3 {
    let max = rgb.x.max(rgb.y).max(rgb.z);
    let min = rgb.x.min(rgb.y).min(rgb.z);
    let delta = max - min;

    // 亮度
    let l = (max + min) / 2.0;

    // 饱和度
    let s = if delta == 0.0 {
        0.0
    } else if l < 0.5 {
        delta / (max + min)
    } else {
        delta / (2.0 - max - min)
    };

    // 色调
    let h = if delta == 0.0 {
        0.0
    } else if max == rgb.x {
        60.0 * (((rgb.y - rgb.z) / delta) % 6.0)
    } else if max == rgb.y {
        60.0 * (((rgb.z - rgb.x) / delta) + 2.0)
    } else {
        60.0 * (((rgb.x - rgb.y) / delta) + 4.0)
    };

    let h = if h < 0.0 { h + 360.0 } else { h };

    Vec3::new(h, s, l)
}

/// HSL 转 RGB
///
/// # 参数
///
/// - `hsl`: HSL 颜色 (h, s, l)
///
/// # 返回
///
/// RGB 颜色 (r, g, b) 范围 [0, 1]
pub fn hsl_to_rgb(hsl: Vec3) -> Vec3 {
    let h = hsl.x;
    let s = hsl.y;
    let l = hsl.z;

    if s == 0.0 {
        return Vec3::new(l, l, l);
    }

    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };

    let p = 2.0 * l - q;

    let h = h / 360.0;

    let r = hue_to_rgb(p, q, h + 1.0 / 3.0);
    let g = hue_to_rgb(p, q, h);
    let b = hue_to_rgb(p, q, h - 1.0 / 3.0);

    Vec3::new(r, g, b)
}

fn hue_to_rgb(p: f32, q: f32, mut t: f32) -> f32 {
    if t < 0.0 {
        t += 1.0;
    }
    if t > 1.0 {
        t -= 1.0;
    }

    if t < 1.0 / 6.0 {
        p + (q - p) * 6.0 * t
    } else if t < 1.0 / 2.0 {
        q
    } else if t < 2.0 / 3.0 {
        p + (q - p) * (2.0 / 3.0 - t) * 6.0
    } else {
        p
    }
}

/// Reinhard 色调映射
///
/// 用于 HDR 到 LDR 的转换
///
/// # 示例
///
/// ```
/// use rcmg_game::color::reinhard_tone_map;
/// use rcmg_game::Vec3;
///
/// let hdr = Vec3::new(2.0, 1.5, 1.0);
/// let ldr = reinhard_tone_map(hdr);
/// ```
pub fn reinhard_tone_map(hdr_color: Vec3) -> Vec3 {
    hdr_color / (Vec3::new(1.0, 1.0, 1.0) + hdr_color)
}

/// ACES 色调映射
///
/// 电影级色调映射，广泛用于游戏和电影
pub fn aces_tone_map(hdr_color: Vec3) -> Vec3 {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;

    let x = hdr_color;
    ((x * (x * a + Vec3::new(b, b, b))) / (x * (x * c + Vec3::new(d, d, d)) + Vec3::new(e, e, e)))
        .clamp(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0))
}

/// Uncharted 2 色调映射
///
/// 由 Uncharted 2 游戏使用的色调映射
pub fn uncharted2_tone_map(hdr_color: Vec3) -> Vec3 {
    fn uncharted2_tonemap_partial(x: Vec3) -> Vec3 {
        let a = 0.15;
        let b = 0.50;
        let c = 0.10;
        let d = 0.20;
        let e = 0.02;
        let f = 0.30;

        ((x * (x * a + Vec3::new(c * b, c * b, c * b)) + Vec3::new(d * e, d * e, d * e))
            / (x * (x * a + Vec3::new(b, b, b)) + Vec3::new(d * f, d * f, d * f)))
            - Vec3::new(e / f, e / f, e / f)
    }

    let exposure_bias = 2.0;
    let curr = uncharted2_tonemap_partial(hdr_color * exposure_bias);

    let w = Vec3::new(11.2, 11.2, 11.2);
    let white_scale = Vec3::new(1.0, 1.0, 1.0) / uncharted2_tonemap_partial(w);

    curr * white_scale
}

/// 线性转 sRGB（伽马校正）
///
/// # 示例
///
/// ```
/// use rcmg_game::color::linear_to_srgb;
/// use rcmg_game::Vec3;
///
/// let linear = Vec3::new(0.5, 0.5, 0.5);
/// let srgb = linear_to_srgb(linear);
/// ```
pub fn linear_to_srgb(linear: Vec3) -> Vec3 {
    fn linear_to_srgb_channel(c: f32) -> f32 {
        if c <= 0.0031308 {
            c * 12.92
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        }
    }

    Vec3::new(
        linear_to_srgb_channel(linear.x),
        linear_to_srgb_channel(linear.y),
        linear_to_srgb_channel(linear.z),
    )
}

/// sRGB 转线性（逆伽马校正）
pub fn srgb_to_linear(srgb: Vec3) -> Vec3 {
    fn srgb_to_linear_channel(c: f32) -> f32 {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }

    Vec3::new(
        srgb_to_linear_channel(srgb.x),
        srgb_to_linear_channel(srgb.y),
        srgb_to_linear_channel(srgb.z),
    )
}

/// 颜色混合模式：正片叠底（Multiply）
pub fn blend_multiply(base: Vec3, blend: Vec3) -> Vec3 {
    base * blend
}

/// 颜色混合模式：滤色（Screen）
pub fn blend_screen(base: Vec3, blend: Vec3) -> Vec3 {
    Vec3::new(1.0, 1.0, 1.0)
        - (Vec3::new(1.0, 1.0, 1.0) - base) * (Vec3::new(1.0, 1.0, 1.0) - blend)
}

/// 颜色混合模式：叠加（Overlay）
pub fn blend_overlay(base: Vec3, blend: Vec3) -> Vec3 {
    fn overlay_channel(a: f32, b: f32) -> f32 {
        if a < 0.5 {
            2.0 * a * b
        } else {
            1.0 - 2.0 * (1.0 - a) * (1.0 - b)
        }
    }

    Vec3::new(
        overlay_channel(base.x, blend.x),
        overlay_channel(base.y, blend.y),
        overlay_channel(base.z, blend.z),
    )
}

/// 颜色混合模式：柔光（Soft Light）
pub fn blend_soft_light(base: Vec3, blend: Vec3) -> Vec3 {
    fn soft_light_channel(a: f32, b: f32) -> f32 {
        if b < 0.5 {
            2.0 * a * b + a * a * (1.0 - 2.0 * b)
        } else {
            2.0 * a * (1.0 - b) + a.sqrt() * (2.0 * b - 1.0)
        }
    }

    Vec3::new(
        soft_light_channel(base.x, blend.x),
        soft_light_channel(base.y, blend.y),
        soft_light_channel(base.z, blend.z),
    )
}

/// 亮度计算（感知亮度）
///
/// 使用 Rec. 709 标准
pub fn luminance(rgb: Vec3) -> f32 {
    0.2126 * rgb.x + 0.7152 * rgb.y + 0.0722 * rgb.z
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rgb_hsv_conversion() {
        let rgb = Vec3::new(1.0, 0.0, 0.0); // 红色
        let hsv = rgb_to_hsv(rgb);

        assert!((hsv.x - 0.0).abs() < 1e-5); // 色调 0°
        assert!((hsv.y - 1.0).abs() < 1e-5); // 饱和度 100%
        assert!((hsv.z - 1.0).abs() < 1e-5); // 明度 100%

        let back = hsv_to_rgb(hsv);
        assert!((back.x - rgb.x).abs() < 1e-5);
        assert!((back.y - rgb.y).abs() < 1e-5);
        assert!((back.z - rgb.z).abs() < 1e-5);
    }

    #[test]
    fn test_rgb_hsl_conversion() {
        let rgb = Vec3::new(0.5, 0.5, 0.5); // 灰色
        let hsl = rgb_to_hsl(rgb);

        assert!(hsl.y.abs() < 1e-5); // 饱和度 0
        assert!((hsl.z - 0.5).abs() < 1e-5); // 亮度 50%

        let back = hsl_to_rgb(hsl);
        assert!((back.x - rgb.x).abs() < 1e-5);
        assert!((back.y - rgb.y).abs() < 1e-5);
        assert!((back.z - rgb.z).abs() < 1e-5);
    }

    #[test]
    fn test_tone_mapping() {
        let hdr = Vec3::new(2.0, 1.5, 1.0);

        let reinhard = reinhard_tone_map(hdr);
        assert!(reinhard.x <= 1.0);
        assert!(reinhard.y <= 1.0);
        assert!(reinhard.z <= 1.0);

        let aces = aces_tone_map(hdr);
        assert!(aces.x <= 1.0);
        assert!(aces.y <= 1.0);
        assert!(aces.z <= 1.0);
    }

    #[test]
    fn test_gamma_correction() {
        let linear = Vec3::new(0.5, 0.5, 0.5);
        let srgb = linear_to_srgb(linear);
        let back = srgb_to_linear(srgb);

        assert!((back.x - linear.x).abs() < 1e-5);
        assert!((back.y - linear.y).abs() < 1e-5);
        assert!((back.z - linear.z).abs() < 1e-5);
    }

    #[test]
    fn test_luminance() {
        let white = Vec3::new(1.0, 1.0, 1.0);
        let lum = luminance(white);
        assert!((lum - 1.0).abs() < 1e-5);

        let black = Vec3::ZERO;
        let lum = luminance(black);
        assert!(lum.abs() < 1e-5);
    }
}
