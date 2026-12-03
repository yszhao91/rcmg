//! 工程图二维派生视图裁剪。

use alloc::vec::Vec;

use super::{DrawingProjectedEdge, DrawingProjectedView, DrawingViewBounds};

/// 将已完成隐藏线分类的视图裁剪到局部视图圆边界内。
pub fn clip_projected_view_to_circle(
    view: &DrawingProjectedView,
    center: [f32; 2],
    radius: f32,
) -> DrawingProjectedView {
    if !radius.is_finite() || radius <= 0.0 || center.iter().any(|value| !value.is_finite()) {
        return DrawingProjectedView { edges: Vec::new(), bounds: None };
    }
    let mut edges = Vec::new();
    for edge in &view.edges {
        for pair in edge.points.windows(2) {
            if let Some((start, end)) = clip_segment(pair[0], pair[1], center, radius) {
                edges.push(DrawingProjectedEdge {
                    source: edge.source.clone(),
                    kind: edge.kind,
                    visibility: edge.visibility,
                    points: alloc::vec![start, end],
                });
            }
        }
    }
    merge_adjacent(&mut edges);
    let bounds = bounds(&edges);
    DrawingProjectedView { edges, bounds }
}

fn clip_segment(
    start: [f32; 2],
    end: [f32; 2],
    center: [f32; 2],
    radius: f32,
) -> Option<([f32; 2], [f32; 2])> {
    let direction = [end[0] - start[0], end[1] - start[1]];
    let relative = [start[0] - center[0], start[1] - center[1]];
    let a = dot(direction, direction);
    if a <= 1.0e-16 { return None; }
    let b = 2.0 * dot(relative, direction);
    let c = dot(relative, relative) - radius * radius;
    let mut cuts = alloc::vec![0.0, 1.0];
    let discriminant = b * b - 4.0 * a * c;
    if discriminant >= 0.0 {
        let root = discriminant.sqrt();
        for parameter in [(-b - root) / (2.0 * a), (-b + root) / (2.0 * a)] {
            if parameter > 0.0 && parameter < 1.0 { cuts.push(parameter); }
        }
    }
    cuts.sort_by(f32::total_cmp);
    for interval in cuts.windows(2) {
        let middle = (interval[0] + interval[1]) * 0.5;
        let point = interpolate(start, end, middle);
        if squared_distance(point, center) <= radius * radius + 1.0e-6 {
            return Some((interpolate(start, end, interval[0]), interpolate(start, end, interval[1])));
        }
    }
    None
}

fn merge_adjacent(edges: &mut Vec<DrawingProjectedEdge>) {
    let mut merged = Vec::<DrawingProjectedEdge>::new();
    for edge in edges.drain(..) {
        if let Some(previous) = merged.last_mut()
            && previous.source == edge.source
            && previous.kind == edge.kind
            && previous.visibility == edge.visibility
            && close(*previous.points.last().unwrap_or(&[f32::NAN; 2]), edge.points[0])
        {
            previous.points.extend(edge.points.into_iter().skip(1));
        } else {
            merged.push(edge);
        }
    }
    *edges = merged;
}

fn bounds(edges: &[DrawingProjectedEdge]) -> Option<DrawingViewBounds> {
    let mut points = edges.iter().flat_map(|edge| edge.points.iter().copied());
    let first = points.next()?;
    let mut minimum = first;
    let mut maximum = first;
    for point in points {
        minimum[0] = minimum[0].min(point[0]); minimum[1] = minimum[1].min(point[1]);
        maximum[0] = maximum[0].max(point[0]); maximum[1] = maximum[1].max(point[1]);
    }
    Some(DrawingViewBounds { minimum, maximum })
}
fn interpolate(a:[f32;2],b:[f32;2],t:f32)->[f32;2]{[a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t]}
fn dot(a:[f32;2],b:[f32;2])->f32{a[0]*b[0]+a[1]*b[1]}
fn squared_distance(a:[f32;2],b:[f32;2])->f32{(a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)}
fn close(a:[f32;2],b:[f32;2])->bool{squared_distance(a,b)<=1.0e-10}
