//! 剖面折线闭环组装和奇偶规则填充。

use alloc::vec::Vec;

pub(super) fn assemble_closed_loops(
    paths: &[Vec<[f32; 2]>],
    tolerance: f32,
) -> Vec<Vec<[f32; 2]>> {
    let mut used = alloc::vec![false; paths.len()];
    let mut loops = Vec::new();
    for seed in 0..paths.len() {
        if used[seed] || paths[seed].len() < 2 {
            continue;
        }
        used[seed] = true;
        let mut chain = paths[seed].clone();
        while !closed(&chain, tolerance) {
            let Some(end) = chain.last().copied() else { break };
            let mut connection = None;
            for (index, path) in paths.iter().enumerate() {
                if used[index] || path.len() < 2 {
                    continue;
                }
                if near(end, path[0], tolerance) {
                    connection = Some((index, false));
                    break;
                }
                if near(end, *path.last().unwrap_or(&path[0]), tolerance) {
                    connection = Some((index, true));
                    break;
                }
            }
            let Some((index, reverse)) = connection else { break };
            used[index] = true;
            let mut next = paths[index].clone();
            if reverse {
                next.reverse();
            }
            chain.extend(next.into_iter().skip(1));
        }
        if closed(&chain, tolerance) {
            let first = chain[0];
            if let Some(last) = chain.last_mut() {
                *last = first;
            }
            loops.push(chain);
        }
    }
    loops
}

pub(super) fn generate_hatch(
    loops: &[Vec<[f32; 2]>],
    spacing: f32,
    angle: f32,
    tolerance: f32,
) -> Vec<[[f32; 2]; 2]> {
    if loops.is_empty() {
        return Vec::new();
    }
    let direction = [angle.cos(), angle.sin()];
    let normal = [-direction[1], direction[0]];
    let transformed = loops.iter().map(|polygon| polygon.iter().map(|point| [
        dot(*point, direction),
        dot(*point, normal),
    ]).collect::<Vec<_>>()).collect::<Vec<_>>();
    let minimum = transformed.iter().flat_map(|polygon| polygon.iter().map(|point| point[1]))
        .fold(f32::INFINITY, f32::min);
    let maximum = transformed.iter().flat_map(|polygon| polygon.iter().map(|point| point[1]))
        .fold(f32::NEG_INFINITY, f32::max);
    let mut result = Vec::new();
    let mut ordinate = (minimum / spacing).ceil() * spacing;
    while ordinate <= maximum + tolerance {
        let mut intersections = Vec::new();
        for polygon in &transformed {
            for edge in polygon.windows(2) {
                let first = edge[0];
                let second = edge[1];
                if (first[1] <= ordinate && second[1] > ordinate)
                    || (second[1] <= ordinate && first[1] > ordinate)
                {
                    let ratio = (ordinate - first[1]) / (second[1] - first[1]);
                    intersections.push(first[0] + (second[0] - first[0]) * ratio);
                }
            }
        }
        intersections.sort_by(f32::total_cmp);
        let mut index = 0;
        while index + 1 < intersections.len() {
            let start = intersections[index];
            let end = intersections[index + 1];
            if end - start > tolerance {
                result.push([
                    restore(start, ordinate, direction, normal),
                    restore(end, ordinate, direction, normal),
                ]);
            }
            index += 2;
        }
        ordinate += spacing;
    }
    result
}

fn closed(points: &[[f32; 2]], tolerance: f32) -> bool {
    points.len() > 2 && near(points[0], points[points.len() - 1], tolerance)
}

fn near(first: [f32; 2], second: [f32; 2], tolerance: f32) -> bool {
    let x = first[0] - second[0];
    let y = first[1] - second[1];
    x * x + y * y <= tolerance * tolerance
}

fn dot(first: [f32; 2], second: [f32; 2]) -> f32 {
    first[0] * second[0] + first[1] * second[1]
}

fn restore(abscissa: f32, ordinate: f32, direction: [f32; 2], normal: [f32; 2]) -> [f32; 2] {
    [
        direction[0] * abscissa + normal[0] * ordinate,
        direction[1] * abscissa + normal[1] * ordinate,
    ]
}
