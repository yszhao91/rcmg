use crate::model::*;
use serde_json::{Value, json};

/// 同一 x² 函数比较原三种积分核；解析值只用于示例误差核对。
pub fn integration(v: &Value) -> Result<Output, String> {
    let a = number(v, "a", -100., 100.)?;
    let b = number(v, "b", -100., 100.)?;
    if a >= b {
        return Err("Interval must increase".into());
    }
    let n = count(v, "intervals", 2, 4096)?;
    if n % 2 != 0 {
        return Err("Simpson requires an even interval count".into());
    }
    use rcmg_calculus::integrate::{gauss_legendre_5, simpson, trapezoidal};
    let t = trapezoidal(|x| x * x, a, b, n);
    let s = simpson(|x| x * x, a, b, n);
    let g = gauss_legendre_5(|x| x * x, a, b);
    let points = (0..=64)
        .map(|i| {
            let x = a + (b - a) * i as f64 / 64.;
            [x, x * x, 0.]
        })
        .collect();
    let analytic = (b * b * b - a * a * a) / 3.;
    // 展示同一积分区间的真实梯形分区，不用一条无说明曲线代表三种积分算法。
    let mut trapezoids = vec![];
    for i in 0..n {
        let x0 = a + (b - a) * i as f64 / n as f64;
        let x1 = a + (b - a) * (i + 1) as f64 / n as f64;
        trapezoids.push([[x0, 0., 0.], [x1, 0., 0.], [x1, x1 * x1, 0.]]);
        trapezoids.push([[x0, 0., 0.], [x1, x1 * x1, 0.], [x0, x0 * x0, 0.]]);
    }
    let mut output = Output::mesh(
        json!({"trapezoid":t,"simpson":s,"gauss5":g,"analytic":analytic,
            "trapezoid_error":(t-analytic).abs(),"simpson_error":(s-analytic).abs(),"gauss5_error":(g-analytic).abs(),"intervals":n}),
        trapezoids,
        vec![
            line(points, "#285ed0"),
            line(vec![[a, 0., 0.], [b, 0., 0.]], "#148563"),
        ],
    );
    output.scene.dimension = 2;
    output.scene.labels = vec![
        Label {
            point: [a, a * a, 0.],
            text: "y = x²".into(),
        },
        Label {
            point: [b, 0., 0.],
            text: format!("x · {n} trapezoids"),
        },
    ];
    Ok(output)
}
