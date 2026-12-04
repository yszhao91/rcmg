//! 公开Owner合同：解析格点预期、种子及布局；不在测试中复制噪声实现。
use rcmg_game::noise_texture::{
    generate_perlin_noise_texture, NoiseTextureError, NoiseTextureLimits, PerlinNoiseTextureOptions,
};

#[test]
fn integer_perlin_lattice_quantizes_to_midgrey_and_single_axes_are_supported() {
    // 归一化0/0.5/1乘2得到整数格点；Perlin每格点值为0，R8四舍五入为128。
    let grid = generate_perlin_noise_texture(
        PerlinNoiseTextureOptions {
            width: 3,
            height: 3,
            frequency: 2.,
            octaves: 1,
            ..Default::default()
        },
        NoiseTextureLimits::default(),
    )
    .unwrap();
    assert_eq!(grid.pixels, vec![128; 9]);
    for (width, height) in [(1, 1), (1, 7), (9, 1)] {
        let output = generate_perlin_noise_texture(
            PerlinNoiseTextureOptions {
                width,
                height,
                frequency: 1.5,
                ..Default::default()
            },
            NoiseTextureLimits::default(),
        )
        .unwrap();
        assert_eq!((output.width, output.height), (width, height));
        assert_eq!(output.pixels.len(), (width * height) as usize);
    }
}

#[test]
fn seed_changes_samples_and_rejected_work_never_returns_partial_texture() {
    let options = PerlinNoiseTextureOptions {
        width: 13,
        height: 7,
        frequency: 2.75,
        ..Default::default()
    };
    let output = generate_perlin_noise_texture(options, NoiseTextureLimits::default()).unwrap();
    assert_eq!(
        output,
        generate_perlin_noise_texture(options, NoiseTextureLimits::default()).unwrap()
    );
    let changed = generate_perlin_noise_texture(
        PerlinNoiseTextureOptions {
            seed: 43,
            ..options
        },
        NoiseTextureLimits::default(),
    )
    .unwrap();
    assert_ne!(output.pixels, changed.pixels);
    assert!(matches!(
        generate_perlin_noise_texture(
            options,
            NoiseTextureLimits {
                max_samples: 90,
                ..Default::default()
            }
        ),
        Err(NoiseTextureError::SampleBudget {
            requested: 91,
            maximum: 90
        })
    ));
    for invalid in [
        PerlinNoiseTextureOptions {
            width: 0,
            ..options
        },
        PerlinNoiseTextureOptions {
            frequency: f32::NAN,
            ..options
        },
        PerlinNoiseTextureOptions {
            octaves: 0,
            ..options
        },
    ] {
        assert!(generate_perlin_noise_texture(invalid, NoiseTextureLimits::default()).is_err());
    }
}
