//! 可复现数据语料。排序/旋转/打乱只影响输入布局，不改变点身份。
use super::Sample;
use rcmg_core::XY;

pub(super) fn input(family: &str, n: usize) -> Vec<Sample> {
    let side = (n as f64).sqrt().ceil() as usize;
    let cluster_side = ((n.div_ceil(4)) as f64).sqrt().ceil() as usize;
    let base = family.strip_suffix("-shuffled").unwrap_or(family);
    let mut result: Vec<_> = (0..n)
        .map(|i| {
            let (x, y) = match base {
                "grid" => (
                    (i % side) as f64 / side as f64 * 1000.,
                    (i / side) as f64 / side as f64 * 1000.,
                ),
                "clustered" => (
                    ((i % 4) & 1) as f64 * 1000. + ((i / 4) % cluster_side) as f64 * 0.001,
                    ((i % 4) >> 1) as f64 * 1000. + ((i / 4) / cluster_side) as f64 * 0.001,
                ),
                "near-line" | "rotated-line" => {
                    let x = i as f64 / n as f64 * 1000.;
                    let y = x * 1e-6 + (i % 2) as f64 * 1e-9;
                    if base == "rotated-line" {
                        let c = core::f64::consts::FRAC_1_SQRT_2;
                        ((x - y) * c, (x + y) * c)
                    } else {
                        (x, y)
                    }
                }
                "circle" => {
                    let a = core::f64::consts::TAU * i as f64 / n as f64;
                    (a.cos() * 1000., a.sin() * 1000.)
                }
                _ => unreachable!("main已验证语料名"),
            };
            Sample {
                point_m: XY::new(x, y),
                source: i,
            }
        })
        .collect();
    if family.ends_with("-shuffled") {
        // 固定种子的测试输入排列；不是公共随机采样器，也不扰动坐标。
        let mut state = 0x8db6_79c4_56ed_92a1_u64;
        for i in (1..n).rev() {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            result.swap(i, (state % (i as u64 + 1)) as usize);
        }
    }
    result
}
