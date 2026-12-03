//! 独立面积/体积与参数域oracle；不把派生三角保存为直接作者。

mod affine_plane;
mod codec;
mod erase;
mod geometry;
mod imprint;
mod line;
mod measurement;
mod mixed_roots;
mod nonzero_line;
mod open_imprint;
mod open_pull;
#[cfg(feature = "std")]
mod persistence;
mod references;
mod roots_v2;
mod solid_pull;
mod validation;

use super::*;
use alloc::{format, string::String, vec, vec::Vec};

fn allocator() -> impl FnMut() -> String {
    let mut next = 0_u64;
    move || {
        next += 1;
        format!("stable-{next}")
    }
}

fn plane() -> DirectBodyPlane {
    DirectBodyPlane {
        origin: [10.0, 20.0, 30.0],
        u_axis: [0.0, 1.0, 0.0],
        v_axis: [0.0, 0.0, 1.0],
    }
}

fn square() -> Vec<[f32; 2]> {
    vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]]
}

fn hole() -> Vec<[f32; 2]> {
    vec![[1.0, 1.0], [1.0, 3.0], [3.0, 3.0], [3.0, 1.0]]
}

fn face(holes: &[Vec<[f32; 2]>], allocate: &mut impl FnMut() -> String) -> DirectBodySource {
    create_planar_face(
        PlanarFaceRequest {
            plane: plane(),
            outer: &square(),
            holes,
            tolerance: 1.0e-5,
        },
        allocate,
    )
    .unwrap()
}

fn near(actual: impl Into<f64>, expected: impl Into<f64>) {
    let actual = actual.into();
    let expected = expected.into();
    assert!((actual - expected).abs() < 1.0e-4, "{actual} != {expected}");
}

fn coordinates(value: rcmg_core::XYZ<f32>) -> [f32; 3] {
    [value.x, value.y, value.z]
}

fn solid(allocate: &mut impl FnMut() -> String) -> DirectBodySource {
    let face = face(&[], allocate);
    extrude_open_face(&face, &face.faces[0].id, 6.0, allocate)
        .unwrap()
        .source
}

fn normal(face: &DirectBodyFace) -> rcmg_core::XYZ<f32> {
    let xyz = super::validate::xyz;
    xyz(face.plane().unwrap().u_axis)
        .cross(xyz(face.plane().unwrap().v_axis))
        .normalize()
        * if face.reversed { -1.0 } else { 1.0 }
}

fn rectangle(source: &DirectBodySource, face: &str, inset: f32) -> Vec<[f32; 2]> {
    let body = source.to_brep().unwrap();
    let domain = rcmg_topo::ExactParameterFaceDomain::from_topology(
        &body.topology,
        rcmg_topo::FaceId(body.index[face].index),
    )
    .unwrap();
    let points = domain
        .outer
        .tessellate(rcmg_topo::PCurveDomainOptions::default())
        .unwrap();
    let min = std_array_bound(&points, f32::min, f32::INFINITY);
    let max = std_array_bound(&points, f32::max, f32::NEG_INFINITY);
    let low = core::array::from_fn::<_, 2, _>(|axis| min[axis] + (max[axis] - min[axis]) * inset);
    let high = core::array::from_fn::<_, 2, _>(|axis| max[axis] - (max[axis] - min[axis]) * inset);
    vec![
        [low[0], low[1]],
        [high[0], low[1]],
        [high[0], high[1]],
        [low[0], high[1]],
    ]
}
fn std_array_bound(points: &[[f32; 2]], fold: fn(f32, f32) -> f32, initial: f32) -> [f32; 2] {
    core::array::from_fn(|axis| points.iter().map(|point| point[axis]).fold(initial, fold))
}
fn volume(source: &DirectBodySource) -> f64 {
    checked_volume(source).unwrap()
}
fn checked_volume(source: &DirectBodySource) -> Result<f64, DirectBodySourceError> {
    // 完整来源先过原codec/roots/几何合同；不能先抽Solid绕过坏散边或漏根。
    let body = source.to_brep()?;
    if body.topology.solids.len() != 1
        || !body
            .roots
            .contains(&rcmg_topo::ExactTopologyEntity::Solid(0))
    {
        return Err(DirectBodySourceError::InvalidSolid);
    }
    // reject_orphans属于独立实体审核，合法散根仍留在原source；提取复用生产唯一Owner。
    let component = crate::exact_solid_extract::extract_brep_solid(&body.topology, 0)
        .ok_or(DirectBodySourceError::InvalidSolid)?;
    let report = crate::audit_exact_solid(
        &component.topology,
        crate::ExactSolidAuditOptions::for_feature_result(&component.topology),
    );
    if !report.is_valid() {
        return Err(DirectBodySourceError::InvalidSolid);
    }
    report
        .mass_properties
        .map(|m| m.volume)
        .ok_or(DirectBodySourceError::InvalidSolid)
}
