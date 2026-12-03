//! 封闭三角网格的平面分割、交线追踪与切口封盖。

extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_mesh::{
    PlanarPolygonVertex, PolygonTriangulationOptions, triangulate_planar_polygon,
};

/// 分割得到的单侧网格。
#[derive(Debug, Clone, PartialEq)]
pub struct SplitMeshPart {
    /// 焊接后的顶点。
    pub vertices: Vec<XYZ<f32>>,
    /// 定向三角面。
    pub faces: Vec<[usize; 3]>,
}

/// 平面分割的双侧结果与诊断。
#[derive(Debug, Clone, PartialEq)]
pub struct MeshSplitResult {
    /// 平面法向正侧实体。
    pub positive: SplitMeshPart,
    /// 平面法向负侧实体。
    pub negative: SplitMeshPart,
    /// 成功追踪的独立切口环数。
    pub intersection_loop_count: usize,
}

/// 按有向平面分割封闭网格，并可为两侧生成方向正确的切口面。
pub fn split_mesh_by_plane(
    vertices: &[XYZ<f32>],
    faces: &[[usize; 3]],
    plane_origin: XYZ<f32>,
    plane_normal: XYZ<f32>,
    tolerance: f32,
    cap: bool,
) -> Result<MeshSplitResult, &'static str> {
    if vertices.is_empty() || faces.is_empty() || faces.iter().flatten().any(|index| *index >= vertices.len()) {
        return Err("分割网格为空或面引用越界");
    }
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err("分割容差必须为正有限数");
    }
    let normal = unit(plane_normal).ok_or("分割平面法向不能为零")?;
    let mut positive = MeshBuilder::new(tolerance);
    let mut negative = MeshBuilder::new(tolerance);
    let mut cut_segments = Vec::new();

    for face in faces {
        let triangle = [vertices[face[0]], vertices[face[1]], vertices[face[2]]];
        let distances = triangle.map(|point| dot(point - plane_origin, normal));
        positive.add_polygon(&clip_triangle(triangle, distances, true, tolerance));
        negative.add_polygon(&clip_triangle(triangle, distances, false, tolerance));
        if let Some(segment) = triangle_cut_segment(triangle, distances, tolerance) {
            cut_segments.push(segment);
        }
    }

    let loop_count = if cap && !cut_segments.is_empty() {
        let positive_loops = positive.cap(&cut_segments, normal * -1.0)?;
        let negative_loops = negative.cap(&cut_segments, normal)?;
        if positive_loops != negative_loops { return Err("分割两侧交线拓扑不一致"); }
        positive_loops
    } else { 0 };

    Ok(MeshSplitResult {
        positive: positive.finish(),
        negative: negative.finish(),
        intersection_loop_count: loop_count,
    })
}

#[derive(Clone, Copy)]
struct ClipPoint { position: XYZ<f32>, distance: f32 }

fn clip_triangle(triangle: [XYZ<f32>; 3], distances: [f32; 3], positive: bool, tolerance: f32) -> Vec<XYZ<f32>> {
    let input = (0..3).map(|index| ClipPoint { position: triangle[index], distance: distances[index] }).collect::<Vec<_>>();
    let mut output = Vec::new();
    for index in 0..input.len() {
        let previous = input[(index + input.len() - 1) % input.len()];
        let current = input[index];
        let previous_inside = inside(previous.distance, positive, tolerance);
        let current_inside = inside(current.distance, positive, tolerance);
        if previous_inside != current_inside {
            let factor = previous.distance / (previous.distance - current.distance);
            output.push(previous.position + (current.position - previous.position) * factor);
        }
        if current_inside { output.push(current.position); }
    }
    output
}

fn triangle_cut_segment(triangle: [XYZ<f32>; 3], distances: [f32; 3], tolerance: f32) -> Option<[XYZ<f32>; 2]> {
    if distances.iter().all(|distance| *distance > tolerance) || distances.iter().all(|distance| *distance < -tolerance) {
        return None;
    }
    let mut points = Vec::new();
    for index in 0..3 {
        let next = (index + 1) % 3;
        if distances[index].abs() <= tolerance { push_unique(&mut points, triangle[index], tolerance); }
        if distances[index] * distances[next] < -(tolerance * tolerance) {
            let factor = distances[index] / (distances[index] - distances[next]);
            push_unique(&mut points, triangle[index] + (triangle[next] - triangle[index]) * factor, tolerance);
        }
    }
    (points.len() == 2).then(|| [points[0], points[1]])
}

struct MeshBuilder {
    tolerance: f32,
    vertices: Vec<XYZ<f32>>,
    faces: Vec<[usize; 3]>,
    vertex_map: BTreeMap<(i64, i64, i64), usize>,
}

impl MeshBuilder {
    fn new(tolerance: f32) -> Self { Self { tolerance, vertices: Vec::new(), faces: Vec::new(), vertex_map: BTreeMap::new() } }

    fn add_polygon(&mut self, polygon: &[XYZ<f32>]) {
        if polygon.len() < 3 { return; }
        let indices = polygon.iter().map(|point| self.add_vertex(*point)).collect::<Vec<_>>();
        for index in 1..indices.len() - 1 { self.add_face([indices[0], indices[index], indices[index + 1]]); }
    }

    fn cap(&mut self, segments: &[[XYZ<f32>; 2]], desired_normal: XYZ<f32>) -> Result<usize, &'static str> {
        let mut edges = BTreeSet::new();
        for segment in segments {
            let edge = canonical(self.add_vertex(segment[0]), self.add_vertex(segment[1]));
            if edge.0 != edge.1 { edges.insert(edge); }
        }
        let loops = trace_loops(&edges)?;
        for ring in &loops {
            for face in triangulate_ring(ring, &self.vertices, desired_normal, self.tolerance)? { self.add_face(face); }
        }
        Ok(loops.len())
    }

    fn add_vertex(&mut self, point: XYZ<f32>) -> usize {
        let key = quantize(point, self.tolerance);
        if let Some(index) = self.vertex_map.get(&key) { return *index; }
        let index = self.vertices.len(); self.vertices.push(point); self.vertex_map.insert(key, index); index
    }

    fn add_face(&mut self, face: [usize; 3]) {
        if face[0] != face[1] && face[1] != face[2] && face[2] != face[0]
            && dot(face_normal(face, &self.vertices), face_normal(face, &self.vertices)) > self.tolerance * self.tolerance {
            self.faces.push(face);
        }
    }

    fn finish(self) -> SplitMeshPart { SplitMeshPart { vertices: self.vertices, faces: self.faces } }
}

fn trace_loops(edges: &BTreeSet<(usize, usize)>) -> Result<Vec<Vec<usize>>, &'static str> {
    let mut adjacency = BTreeMap::<usize, Vec<usize>>::new();
    for &(a, b) in edges { adjacency.entry(a).or_default().push(b); adjacency.entry(b).or_default().push(a); }
    if adjacency.values().any(|neighbors| neighbors.len() != 2) { return Err("分割交线不是闭合流形环"); }
    let mut unused = edges.clone(); let mut loops = Vec::new();
    while let Some(&(start, next)) = unused.iter().next() {
        unused.remove(&canonical(start, next)); let mut ring = vec![start]; let (mut previous, mut current) = (start, next);
        while current != start {
            ring.push(current);
            let candidate = *adjacency[&current].iter().find(|neighbor| **neighbor != previous).ok_or("分割交线断裂")?;
            unused.remove(&canonical(current, candidate)); previous = current; current = candidate;
            if ring.len() > edges.len() + 1 { return Err("分割交线循环异常"); }
        }
        if ring.len() < 3 { return Err("分割交线环退化"); }
        loops.push(ring);
    }
    Ok(loops)
}

/// 将切口投影到局部二维坐标，并委托统一网格内核保持边界进行剖分。
fn triangulate_ring(
    ring: &[usize], vertices: &[XYZ<f32>], desired_normal: XYZ<f32>, tolerance: f32,
) -> Result<Vec<[usize; 3]>, &'static str> {
    let reference = if desired_normal.x.abs() < 0.8 { XYZ::new(1.0, 0.0, 0.0) } else { XYZ::new(0.0, 1.0, 0.0) };
    let axis_u = unit(cross(reference, desired_normal)).ok_or("分割切口局部坐标退化")?;
    let axis_v = cross(desired_normal, axis_u);
    let projected = ring.iter().map(|index| {
        let point = vertices[*index];
        PlanarPolygonVertex {
            point: [dot(point, axis_u) as f64, dot(point, axis_v) as f64],
            payload: *index,
        }
    }).collect::<Vec<_>>();
    triangulate_planar_polygon(
        &projected,
        &[],
        PolygonTriangulationOptions { distance_tolerance: tolerance as f64 },
    ).map_err(|_| "分割切口环自交、退化或无法稳定三角剖分")
}

fn push_unique(points: &mut Vec<XYZ<f32>>, point: XYZ<f32>, tolerance: f32) {
    if points.iter().all(|existing| dot(*existing - point, *existing - point) > tolerance * tolerance) { points.push(point); }
}
fn inside(distance: f32, positive: bool, tolerance: f32) -> bool { if positive { distance >= -tolerance } else { distance <= tolerance } }
fn quantize(point: XYZ<f32>, tolerance: f32) -> (i64, i64, i64) { ((point.x / tolerance).round() as i64, (point.y / tolerance).round() as i64, (point.z / tolerance).round() as i64) }
fn canonical(a: usize, b: usize) -> (usize, usize) { if a <= b { (a, b) } else { (b, a) } }
fn face_normal(face: [usize; 3], vertices: &[XYZ<f32>]) -> XYZ<f32> { cross(vertices[face[1]] - vertices[face[0]], vertices[face[2]] - vertices[face[0]]) }
fn dot(a: XYZ<f32>, b: XYZ<f32>) -> f32 { a.x * b.x + a.y * b.y + a.z * b.z }
fn cross(a: XYZ<f32>, b: XYZ<f32>) -> XYZ<f32> { XYZ::new(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x) }
fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> { let length = dot(value, value).sqrt(); (length > 1.0e-8).then(|| value * (1.0 / length)) }
