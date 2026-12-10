//! 独立低差异能力页面；只构造输入并调用Stats，不在展示层重新实现序列。
use crate::model::{Label, Output, count, line};
use rcmg_stats::low_discrepancy::{
    RadicalInverse, halton2, halton3, hammersley_hemisphere, hammersley2,
};
use serde_json::{Value, json};

fn integer(v: &Value, key: &str, max: u64) -> Result<u64, String> {
    v[key]
        .as_u64()
        .filter(|&x| x <= max)
        .ok_or_else(|| format!("{key} must be an integer in [0,{max}]"))
}
pub fn run(id: &str, v: &Value) -> Result<Output, String> {
    let n = count(v, "count", 1, 2048)?;
    let start = integer(v, "start_index", 1_u64 << 32)?;
    let mut lines = if id == "radical-inverse" {
        vec![line(vec![[0., 0., 0.], [1., 0., 0.]], "#b5bdcc")]
    } else if id == "halton-3d" {
        cube()
    } else if id == "hammersley-hemisphere" {
        rim()
    } else {
        vec![line(
            vec![
                [0., 0., 0.],
                [1., 0., 0.],
                [1., 1., 0.],
                [0., 1., 0.],
                [0., 0., 0.],
            ],
            "#b5bdcc",
        )]
    };
    let total = if id.starts_with("hammersley-") {
        integer(v, "set_size", 1_u64 << 32)?
    } else {
        0
    };
    let base = if id == "radical-inverse" {
        integer(v, "base", u64::from(u32::MAX))? as u32
    } else {
        2
    };
    let result = (|| {
        let inverse = if id == "radical-inverse" {
            Some(RadicalInverse::new(base).map_err(|e| format!("{e:?}"))?)
        } else {
            None
        };
        (0..n)
            .map(|i| {
                let index = start + i as u64;
                if let Some(inverse) = inverse {
                    return Ok([inverse.sample(index).map_err(|e| format!("{e:?}"))?, 0., 0.]);
                }
                match id {
                    "halton-2d" => {
                        let p = halton2(index).map_err(|e| format!("{e:?}"))?;
                        Ok([p.x, p.y, 0.])
                    }
                    "halton-3d" => {
                        let p = halton3(index).map_err(|e| format!("{e:?}"))?;
                        Ok([p.x, p.y, p.z])
                    }
                    "hammersley-2d" => {
                        let p = hammersley2(index, total).map_err(|e| format!("{e:?}"))?;
                        Ok([p.x, p.y, 0.])
                    }
                    "hammersley-hemisphere" => {
                        let p =
                            hammersley_hemisphere(index, total).map_err(|e| format!("{e:?}"))?;
                        Ok([p.x, p.y, p.z])
                    }
                    _ => Err("Unknown low-discrepancy example".to_string()),
                }
            })
            .collect::<Result<Vec<_>, String>>()
    })();
    let mut labels = vec![];
    let summary = match result {
        Ok(points) => {
            if id == "radical-inverse" {
                labels = points
                    .iter()
                    .take(8)
                    .enumerate()
                    .map(|(i, &point)| Label {
                        point,
                        text: format!("n={}", start + i as u64),
                    })
                    .collect();
            }
            let s = json!({"status":"returned","points":points,"count":n,"start_index":start,
                "set_size":if total>0 {Some(total)}else{None},"base":base,
                "scope":"dimensionless; f64 output, checked 32-bit indices; deterministic, not independent random sampling or Owen scrambling"});
            let mut batch = line(points, "#285ed0");
            batch.points_only = true;
            lines.push(batch);
            s
        }
        Err(e) => json!({"status":"rejected","error":e,"count":n,"start_index":start,
            "scope":"explicit Owner rejection; no wrapped indices or partial point set"}),
    };
    let mut out = Output::plot(summary, lines).with_labels(labels);
    out.scene.dimension = if matches!(id, "halton-3d" | "hammersley-hemisphere") {
        3
    } else {
        2
    };
    Ok(out)
}

fn cube() -> Vec<crate::model::Path> {
    let mut lines = vec![];
    for i in 0..8 {
        for bit in [1, 2, 4] {
            if i & bit != 0 {
                continue;
            }
            let p = |j| [(j & 1) as f64, ((j >> 1) & 1) as f64, ((j >> 2) & 1) as f64];
            lines.push(line(vec![p(i), p(i | bit)], "#b5bdcc"));
        }
    }
    lines
}
fn rim() -> Vec<crate::model::Path> {
    vec![
        line(
            (0..=96)
                .map(|i| {
                    let t = i as f64 * core::f64::consts::TAU / 96.;
                    [t.cos(), t.sin(), 0.]
                })
                .collect(),
            "#b5bdcc",
        ),
        line(vec![[0., 0., 0.], [0., 0., 1.]], "#b5bdcc"),
    ]
}
