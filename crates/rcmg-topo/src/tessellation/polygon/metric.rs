//! 旧度量策略的量化点清理；不将正长度来源边视为相同身份。
use super::Vertex;
use alloc::vec::Vec;
pub(super) fn ring_tolerance(outer: &[Vertex], holes: &[Vec<Vertex>]) -> f64 {
    let mut minimum = [f32::INFINITY; 2];
    let mut maximum = [f32::NEG_INFINITY; 2];
    let mut coordinate_magnitude = 0.0_f32;
    for vertex in outer.iter().chain(holes.iter().flatten()) {
        for axis in 0..2 {
            minimum[axis] = minimum[axis].min(vertex.uv[axis]);
            maximum[axis] = maximum[axis].max(vertex.uv[axis]);
            coordinate_magnitude = coordinate_magnitude.max(vertex.uv[axis].abs());
        }
    }
    let extent = (maximum[0] - minimum[0])
        .abs()
        .max((maximum[1] - minimum[1]).abs());
    let geometric_tolerance = (f64::from(extent) * 1.0e-7).clamp(1.0e-8, 1.0e-4);
    // UV 当前以 f32 穿过曲面离散边界。远离参数原点时，单看局部跨度会低估
    // 存储量化误差；八个 ULP 覆盖曲线求值和坐标变换中的有限次舍入传播。
    let quantization_tolerance = f64::from(coordinate_magnitude) * f64::from(f32::EPSILON) * 8.0;
    geometric_tolerance.max(quantization_tolerance)
}

/// 自适应曲线在节点边界可能产生仅有浮点噪声差异的重复或共线点；这些点
/// 不承载拓扑信息，进入认证耳切前必须按当前模型尺度归一化。
pub(super) fn clean_ring(vertices: Vec<Vertex>, tolerance: f64) -> Vec<Vertex> {
    let tolerance_squared = tolerance * tolerance;
    let mut output = Vec::<Vertex>::with_capacity(vertices.len());
    for vertex in vertices {
        if output.last().is_none_or(|previous| {
            !same_source_edge(previous, &vertex)
                || distance_squared(previous.uv, vertex.uv) > tolerance_squared
        }) {
            output.push(vertex);
        }
    }
    if output.len() > 1
        && same_source_edge(&output[0], output.last().expect("已确认环非空"))
        && distance_squared(output[0].uv, output[output.len() - 1].uv) <= tolerance_squared
    {
        output.pop();
    }
    let mut changed = true;
    while changed && output.len() > 3 {
        changed = false;
        for index in 0..output.len() {
            let previous = output[(index + output.len() - 1) % output.len()].uv;
            let point = output[index].uv;
            let next = output[(index + 1) % output.len()].uv;
            let previous_vertex = (index + output.len() - 1) % output.len();
            if same_source_edge(&output[previous_vertex], &output[index])
                && point_line_distance(previous, point, next) <= tolerance
                && between(previous, point, next, tolerance_squared)
            {
                output.remove(index);
                changed = true;
                break;
            }
        }
    }
    output
}

fn same_source_edge(left: &Vertex, right: &Vertex) -> bool {
    match (left.boundary_edge, right.boundary_edge) {
        (Some(left), Some(right)) => left == right,
        (None, None) => true,
        _ => false,
    }
}

fn point_line_distance(start: [f32; 2], point: [f32; 2], end: [f32; 2]) -> f64 {
    let direction = [f64::from(end[0] - start[0]), f64::from(end[1] - start[1])];
    let offset = [
        f64::from(point[0] - start[0]),
        f64::from(point[1] - start[1]),
    ];
    let length = direction[0].hypot(direction[1]);
    if length <= f64::EPSILON {
        offset[0].hypot(offset[1])
    } else {
        (direction[0] * offset[1] - direction[1] * offset[0]).abs() / length
    }
}

fn between(start: [f32; 2], point: [f32; 2], end: [f32; 2], tolerance: f64) -> bool {
    let first = [
        f64::from(point[0] - start[0]),
        f64::from(point[1] - start[1]),
    ];
    let second = [f64::from(point[0] - end[0]), f64::from(point[1] - end[1])];
    first[0] * second[0] + first[1] * second[1] <= tolerance
}

fn distance_squared(first: [f32; 2], second: [f32; 2]) -> f64 {
    let x = f64::from(first[0] - second[0]);
    let y = f64::from(first[1] - second[1]);
    x * x + y * y
}
