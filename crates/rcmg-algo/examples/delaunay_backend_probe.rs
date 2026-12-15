//! 成熟后端/正式Owner对照及R2-06规模实测，不是第二套公共DT。长度m，时间ms。
//! 用法：cargo run --release -p rcmg-algo --example delaunay_backend_probe -- grid 1000 5
//! --tails支持1..201次交替顺序样本；分配计数为System请求，不是进程RSS。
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
#[path = "delaunay_backend/allocation.rs"]
mod allocation;
#[path = "delaunay_backend/owner.rs"]
mod owner;
#[path = "delaunay_backend/tails.rs"]
mod tails;
#[path = "delaunay_backend/updates.rs"]
mod updates;
#[global_allocator]
static ALLOCATOR: allocation::CountingAllocator = allocation::CountingAllocator;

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
    let tails = matches!(diagnostic.as_deref(), Some("--tails" | "--build-tails"));
    if !["grid", "clustered", "near-line", "rotated-line", "circle"]
        .contains(&family.strip_suffix("-shuffled").unwrap_or(&family))
        || !(3..=100000).contains(&n)
        || !(1..=if tails { 201 } else { 9 }).contains(&repeats)
        || diagnostic.as_deref().is_some_and(|s| {
            !["--diagnose-updates", "--owner", "--tails", "--build-tails"].contains(&s)
        })
        || args.next().is_some()
    {
        return Err("Use grid|clustered|near-line|rotated-line|circle[-shuffled] <3..100000 points> <1..9 repeats; tails1..201> [--diagnose-updates|--owner|--tails|--build-tails]".into());
    }
    contracts()?;
    dual_contract()?;
    let nodes = input(&family, n);
    if diagnostic.as_deref() == Some("--build-tails") {
        return tails::build_only(&nodes, &family, repeats);
    }
    if diagnostic.as_deref() == Some("--tails") {
        return tails::measure(&nodes, &family, repeats);
    }
    if diagnostic.as_deref() == Some("--owner") {
        return owner::measure(&nodes, &family, repeats);
    }
    if diagnostic.is_some() {
        return updates::diagnose(&nodes);
    }
    measure::<LastUsedVertexHintGenerator>(&nodes, &family, "last-used", repeats)?;
    measure::<HierarchyHintGenerator<f64>>(&nodes, &family, "hierarchy", repeats)
}
