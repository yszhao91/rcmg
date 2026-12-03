//! 每个例子只构造输入、调用原库和整理回执。
mod constraints;
mod domains;
mod geometry;
mod numerics;
mod procedural;
mod solids;
use crate::model::Output;
use serde_json::Value;
pub fn run(id: &str, input: &Value) -> Result<Output, String> {
    match id {
        "linear-solve" => numerics::linear_solve(input),
        "integration" => numerics::integration(input),
        "normal-distribution" => numerics::normal(input),
        "tensor-matmul" => numerics::tensor(input),
        "optimization" => numerics::optimization(input),
        "bounded-lcp" => constraints::lcp(input),
        "sat-collision" => constraints::sat(input),
        "solid-boolean" => solids::boolean(input),
        "noise-field" => procedural::noise(input),
        "graph-path" => procedural::graph(input),
        "loop-subdivision" => geometry::subdivision(input),
        "nurbs-surface" => geometry::surface(input),
        "simd-lanes" => geometry::simd(input),
        "pointcloud-normal" => domains::normal(input),
        "robot-forward" => domains::robot(input),
        "gravity-integration" => domains::gravity(input),
        "pid-control" => domains::pid(input),
        "cad-extrusion" => domains::extrusion(input),
        "bim-quantities" => domains::bim(input),
        _ => Err(format!("Unknown example: {id}")),
    }
}
