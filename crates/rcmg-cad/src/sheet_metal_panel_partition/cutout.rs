//! 三角形材料片对多个凸制造切口的确定性差集。

extern crate alloc;

use alloc::vec::Vec;

#[derive(Debug, Clone)]
pub(super) struct PreparedCutout {
    points: Vec<[f32; 2]>,
}

pub(super) fn prepare(
    cutouts: &[Vec<[f32; 2]>],
    tolerance: f32,
) -> Result<Vec<PreparedCutout>, ()> {
    cutouts.iter().map(|source| {
        if source.len() < 3 || source.iter().flatten().any(|value| !value.is_finite()) {
            return Err(());
        }
        let mut points = source.clone();
        let area = signed_area(&points);
        if area.abs() <= tolerance * tolerance { return Err(()); }
        if area < 0.0 { points.reverse(); }
        let mut orientation = 0.0_f32;
        for index in 0..points.len() {
            let value = cross(
                points[index],
                points[(index + 1) % points.len()],
                points[(index + 2) % points.len()],
            );
            if value.abs() <= tolerance { continue; }
            if orientation == 0.0 { orientation = value.signum(); }
            if value.signum() != orientation { return Err(()); }
        }
        if orientation <= 0.0 { return Err(()); }
        Ok(PreparedCutout { points })
    }).collect()
}

pub(super) fn subtract(
    polygon: Vec<[f32; 2]>,
    cutouts: &[PreparedCutout],
    tolerance: f32,
) -> Vec<Vec<[f32; 2]>> {
    let mut material = vec![polygon];
    for cutout in cutouts {
        let mut next_material = Vec::new();
        for source in material {
            next_material.extend(subtract_one(source, &cutout.points, tolerance));
        }
        material = next_material;
        if material.is_empty() { break; }
    }
    material
}

fn subtract_one(
    polygon: Vec<[f32; 2]>,
    cutout: &[[f32; 2]],
    tolerance: f32,
) -> Vec<Vec<[f32; 2]>> {
    let mut candidates = vec![polygon];
    let mut outside = Vec::new();
    for index in 0..cutout.len() {
        let start = cutout[index];
        let end = cutout[(index + 1) % cutout.len()];
        let normal = [-(end[1] - start[1]), end[0] - start[0]];
        let mut next = Vec::new();
        for candidate in candidates {
            push_valid(&mut outside, clip(&candidate, start, normal, false, tolerance));
            push_valid(&mut next, clip(&candidate, start, normal, true, tolerance));
        }
        candidates = next;
        if candidates.is_empty() { break; }
    }
    outside
}

fn clip(
    polygon: &[[f32; 2]],
    origin: [f32; 2],
    normal: [f32; 2],
    inside: bool,
    tolerance: f32,
) -> Vec<[f32; 2]> {
    let mut output = Vec::new();
    for index in 0..polygon.len() {
        let start = polygon[index];
        let end = polygon[(index + 1) % polygon.len()];
        let a = dot(sub(start, origin), normal);
        let b = dot(sub(end, origin), normal);
        let keep_a = if inside { a >= -tolerance } else { a <= tolerance };
        let keep_b = if inside { b >= -tolerance } else { b <= tolerance };
        if keep_a { push_unique(&mut output, start, tolerance); }
        if keep_a != keep_b && (a - b).abs() > tolerance {
            let fraction = (a / (a - b)).clamp(0.0, 1.0);
            push_unique(&mut output, add(start, scale(sub(end, start), fraction)), tolerance);
        }
    }
    if output.len() > 1 && distance2(output[0], *output.last().unwrap()) <= tolerance*tolerance {
        output.pop();
    }
    output
}

fn push_valid(output: &mut Vec<Vec<[f32;2]>>, polygon: Vec<[f32;2]>) {
    if polygon.len() >= 3 && signed_area(&polygon).abs() > 1.0e-10 { output.push(polygon); }
}
fn push_unique(output:&mut Vec<[f32;2]>,point:[f32;2],tolerance:f32){if output.last().is_none_or(|last|distance2(*last,point)>tolerance*tolerance){output.push(point)}}
fn signed_area(points:&[[f32;2]])->f32{(0..points.len()).map(|i|{let a=points[i];let b=points[(i+1)%points.len()];a[0]*b[1]-b[0]*a[1]}).sum::<f32>()*0.5}
fn cross(a:[f32;2],b:[f32;2],c:[f32;2])->f32{(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])}
fn dot(a:[f32;2],b:[f32;2])->f32{a[0]*b[0]+a[1]*b[1]}
fn add(a:[f32;2],b:[f32;2])->[f32;2]{[a[0]+b[0],a[1]+b[1]]}
fn sub(a:[f32;2],b:[f32;2])->[f32;2]{[a[0]-b[0],a[1]-b[1]]}
fn scale(a:[f32;2],value:f32)->[f32;2]{[a[0]*value,a[1]*value]}
fn distance2(a:[f32;2],b:[f32;2])->f32{let d=sub(a,b);dot(d,d)}
