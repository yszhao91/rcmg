//! 装配求解器边界、规模和数值稳定性回归。

#[path = "solver_boundary_cases/basic.rs"]
mod basic;
#[path = "solver_boundary_cases/graph_scale.rs"]
mod graph_scale;
#[path = "solver_boundary_cases/mixed.rs"]
mod mixed;
#[path = "solver_boundary_cases/numerical.rs"]
mod numerical;
