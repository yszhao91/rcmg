//! Sobol数字网消费者；点和分布诊断均来自Rust，不在网页伪造算法结果。
use crate::model::{Output, count, line};
use rcmg_stats::Sobol2;
use serde_json::{Value, json};
pub fn run(input: &Value) -> Result<Output, String> {
    let n = count(input, "count", 1, 4096)?;
    let shift = |name: &str| {
        input[name]
            .as_u64()
            .and_then(|x| u32::try_from(x).ok())
            .ok_or_else(|| format!("{name} must be u32"))
    };
    let shifts = [shift("shift_x")?, shift("shift_y")?];
    let points: Vec<_> = Sobol2::with_digital_shift(shifts)
        .take(n)
        .map(|p| [p.x, p.y, 0.])
        .collect();
    let mut cells = [0_usize; 16];
    for p in &points {
        cells[(p[0] * 4.) as usize * 4 + (p[1] * 4.) as usize] += 1;
    }
    let mut paths = vec![line(
        vec![
            [0., 0., 0.],
            [1., 0., 0.],
            [1., 1., 0.],
            [0., 1., 0.],
            [0., 0., 0.],
        ],
        "#b5bdcc",
    )];
    // 每个点独立path，不能把采样顺序连成假的几何边。
    paths.extend(points.iter().map(|p| line(vec![*p], "#285ed0")));
    Ok(Output::plot(
        json!({"algorithm":"Sobol 2D, 32-bit Gray code","count":n,"digital_shift":shifts,
        "prefix_is_power_of_two":n.is_power_of_two(),"cells_4x4":cells,"points":points,
        "scope":"Digital XOR shift, not Owen scrambling. Only complete power-of-two prefixes have the stated net balance; no arbitrary dimensional claim."}),
        paths,
    ))
}
