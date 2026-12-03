//! 稳定作者全表引用的唯一改名遍历；解析支撑与拓扑共享命名空间。
use super::super::types::*;
use alloc::{collections::BTreeMap, string::String};
pub(in crate::direct_body_source) fn source(
    s: &mut DirectBodySource,
    mapping: &BTreeMap<String, String>,
) {
    let rename = |id: &mut String| {
        if let Some(new) = mapping.get(id) {
            *id = new.clone();
        }
    };
    for v in &mut s.vertices {
        rename(&mut v.id);
    }
    for e in &mut s.edges {
        rename(&mut e.id);
        rename(&mut e.start_vertex);
        rename(&mut e.end_vertex);
    }
    for e in &mut s.edges {
        if let DirectBodyEdgeGeometry::CircularArc { curve_id } = &mut e.geometry {
            rename(curve_id);
        }
    }
    for l in &mut s.loops {
        rename(&mut l.id);
        for e in &mut l.edges {
            rename(&mut e.edge_id);
        }
    }
    for f in &mut s.faces {
        rename(&mut f.id);
        rename(&mut f.outer_loop);
        for l in &mut f.inner_loops {
            rename(l);
        }
    }
    for f in &mut s.faces {
        if let DirectBodyFaceSurface::CurveExtrusion { curve_id, .. } = &mut f.surface {
            rename(curve_id);
        }
    }
    for c in s.analytic_curves.iter_mut().flatten() {
        rename(&mut c.id);
    }
    for shell in &mut s.shells {
        rename(&mut shell.id);
        for f in &mut shell.faces {
            rename(f);
        }
    }
    for solid in &mut s.solids {
        rename(&mut solid.id);
        rename(&mut solid.outer_shell);
        for s in &mut solid.inner_shells {
            rename(s);
        }
    }
    for p in &mut s.pcurves {
        rename(&mut p.face_id);
        rename(&mut p.loop_id);
        rename(&mut p.edge_id);
    }
    for support in s.plane_supports.iter_mut().flatten() {
        rename(&mut support.id);
    }
    for row in s.planar_vertex_parameters.iter_mut().flatten() {
        rename(&mut row.vertex_id);
        rename(&mut row.plane_id);
    }
    for row in s.planar_edge_parameters.iter_mut().flatten() {
        rename(&mut row.edge_id);
        rename(&mut row.plane_id);
    }
    for r in s.roots.iter_mut().flatten() {
        rename(&mut r.id);
    }
}
