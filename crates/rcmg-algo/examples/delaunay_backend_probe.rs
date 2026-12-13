//! R2-01候选实测，不是RCMG公共DT实现。长度m，时间ms；原始样本不推断生产P99。
//! 用法：cargo run --release -p rcmg-algo --example delaunay_backend_probe -- grid 1000 5
use rcmg_core::XY;
use spade::{
    DelaunayTriangulation, HasPosition, HierarchyHintGenerator, HintGenerator,
    LastUsedVertexHintGenerator, Point2, Triangulation,
};
use std::{error::Error, hint::black_box, time::Instant};
#[path = "delaunay_backend/contracts.rs"]
mod contracts;
#[path = "delaunay_backend/input.rs"]
mod input;
#[path = "delaunay_backend/measure.rs"]
mod measure;
use contracts::{contracts, dual_contract};
use input::input;
use measure::measure;
#[path = "delaunay_backend/owner.rs"]
mod owner;
#[path = "delaunay_backend/updates.rs"]
mod updates;

#[derive(Clone)]
struct Sample {
    point_m: XY<f64>,
    source: usize,
}
impl HasPosition for Sample {
    type Scalar = f64;
    fn position(&self) -> Point2<f64> {
        Point2::new(self.point_m.x, self.point_m.y)
    }
}
type Dt<L = LastUsedVertexHintGenerator> = DelaunayTriangulation<Sample, (), (), (), L>;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let family = args.next().unwrap_or_else(|| "grid".into());
    let n = args
        .next()
        .map(|s| s.parse::<usize>())
        .transpose()?
        .unwrap_or(1000);
    let repeats = args
        .next()
        .map(|s| s.parse::<usize>())
        .transpose()?
        .unwrap_or(5);
    let diagnostic = args.next();
    if !["grid", "clustered", "near-line", "rotated-line", "circle"]
        .contains(&family.strip_suffix("-shuffled").unwrap_or(&family))
        || !(3..=100000).contains(&n)
        || !(1..=9).contains(&repeats)
        || diagnostic
            .as_deref()
            .is_some_and(|s| !["--diagnose-updates", "--owner"].contains(&s))
        || args.next().is_some()
    {
        return Err("Use grid|clustered|near-line|rotated-line|circle[-shuffled] <3..100000 points> <1..9 repeats> [--diagnose-updates|--owner]".into());
    }
    contracts()?;
    dual_contract()?;
    let nodes = input(&family, n);
    if diagnostic.as_deref() == Some("--owner") {
        return owner::measure(&nodes, &family, repeats);
    }
    if diagnostic.is_some() {
        return updates::diagnose(&nodes);
    }
    measure::<LastUsedVertexHintGenerator>(&nodes, &family, "last-used", repeats)?;
    measure::<HierarchyHintGenerator<f64>>(&nodes, &family, "hierarchy", repeats)
}
