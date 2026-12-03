//! 每个例子只构造输入、调用原库和整理回执。
mod constraints;
mod domains;
mod geometry;
mod numerics;
mod procedural;
mod solids;
mod spatial;
mod structures;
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
        "disjoint-set" => structures::disjoint(input),
        "rollback-set" => structures::rollback(input),
        "dependency-graph" => structures::dependency(input),
        "stable-arena" => structures::arena(input),
        "segment-schedule" => structures::schedule(input),
        "dynamic-connectivity" => structures::dynamic(input),
        "sparse-storage" => structures::sparse(input),
        "interval-arithmetic" => structures::interval(input),
        "spatial-kd" => spatial::points(id, input),
        "spatial-vp" => spatial::points(id, input),
        "spatial-packed" => spatial::bounds(id, input),
        "spatial-lbvh" => spatial::bounds(id, input),
        "spatial-dynamic" => spatial::bounds(id, input),
        "spatial-rstar" => spatial::bounds(id, input),
        "spatial-octree" => spatial::bounds(id, input),
        "spatial-grid" => spatial::bounds(id, input),
        "spatial-sweep" => spatial::sweep(input),
        "spatial-morton" => spatial::morton(input),
        "spatial-interval" => spatial::interval(input),
        "spatial-events" => spatial::events(input),
        _ => Err(format!("Unknown example: {id}")),
    }
}
