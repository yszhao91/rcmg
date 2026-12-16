//! 显示原轮廓、页边界和按矢量页判定的查询点，网页不再计算内外。
use crate::model::{Output, line};
use rcmg_algo::vector_tile::VectorClipTile;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    min_m: [f64; 2],
    max_m: [f64; 2],
    side: u32,
    rings_m: Vec<Vec<[f64; 2]>>,
    queries_m: Vec<[f64; 2]>,
}
impl Input {
    fn build(&self) -> Result<VectorClipTile, String> {
        if self.queries_m.len() > 256
            || self.rings_m.len() > 128
            || self.rings_m.iter().map(Vec::len).sum::<usize>() > 4096
        {
            return Err("单页最多 128 个环、4096 个顶点和 256 个查询点".into());
        }
        let rings = super::polygon_material::contours(&self.rings_m);
        VectorClipTile::build(&rings, self.min_m, self.max_m, self.side, 1_048_576)
            .map_err(|e| format!("{e:?}"))
    }
}

pub(super) fn run(v: &serde_json::Value) -> Result<Output, String> {
    let p: Input = serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
    let tile = p.build()?;
    let [x, z] = p.min_m;
    let [a, b] = p.max_m;
    let pt = |[x, z]: [f64; 2]| [x, z, 0.];
    let mut lines = vec![line(
        vec![pt([x, z]), pt([a, z]), pt([a, b]), pt([x, b]), pt([x, z])],
        "#7890ae",
    )];
    for r in &p.rings_m {
        lines.push(line(
            r.iter().chain(r.first()).copied().map(pt).collect(),
            "#0668bb",
        ));
    }
    // 仅为预览叠加稀疏探针，不把探针当作面域或面积依据。
    let mut samples = line(Vec::new(), "#de9553");
    samples.points_only = true;
    for j in 0..24 {
        for i in 0..24 {
            let q = [
                x + (a - x) * (f64::from(i) + 0.5) / 24.,
                z + (b - z) * (f64::from(j) + 0.5) / 24.,
            ];
            if tile.covers(q) == Some(true) {
                samples.points.push(pt(q));
            }
        }
    }
    if !samples.points.is_empty() {
        lines.push(samples);
    }
    for &q in &p.queries_m {
        let mut dots = line(
            vec![pt(q)],
            match tile.covers(q) {
                Some(true) => "#ce561d",
                Some(false) => "#098568",
                None => "#8793a2",
            },
        );
        dots.points_only = true;
        lines.push(dots);
    }
    Ok(Output::plot(
        json!({"area_m2":tile.area_m2(),"buffer_bytes":tile.words().len()*4,"max_edges":tile.max_edges_per_cell(),"covers":p.queries_m.iter().map(|&q|tile.covers(q)).collect::<Vec<_>>()}),
        lines,
    ))
}
