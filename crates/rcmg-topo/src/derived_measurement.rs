//! 派生直边BRep到Mesh测度Owner的最小映射，不保存第二份作者或积分算法。
use crate::{BRep, BRepOperationError as Error, FaceIndex, Shell, Solid};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use rcmg_core::XYZ;
use rcmg_mesh::{
    PolygonWorkError,
    measurement::{self, BoundaryMassProperties, MeshMeasureOptions, SurfaceProperties},
    orientation::orient_triangle_winding_with_work,
};

const MAX_WORK: usize = 32_000_000;
pub(crate) fn charge(used: &mut usize, amount: usize) -> Result<(), Error> {
    *used = used
        .checked_add(amount)
        .filter(|n| *n <= MAX_WORK)
        .ok_or(Error::Budget)?;
    Ok(())
}
pub(crate) fn incidence(faces: &[FaceIndex], brep: &BRep) -> Result<BTreeMap<usize, usize>, Error> {
    let mut used = 0;
    incidence_with_work(faces, brep, &mut |n| charge(&mut used, n))
}
fn incidence_with_work(
    faces: &[FaceIndex],
    brep: &BRep,
    work: &mut impl FnMut(usize) -> Result<(), Error>,
) -> Result<BTreeMap<usize, usize>, Error> {
    let mut seen = BTreeSet::new();
    let mut edges = BTreeMap::new();
    if faces.is_empty() {
        return Err(Error::InvalidBoundary);
    }
    work(faces.len())?;
    for &id in faces {
        if !seen.insert(id) {
            return Err(Error::InvalidLoop(id));
        }
        let face = brep.faces.get(id).ok_or(Error::FaceNotFound(id))?;
        let mut face_edges = BTreeSet::new();
        for ring in core::iter::once(&face.outer_loop).chain(face.inner_loops.iter()) {
            work(ring.len())?;
            let vertices = brep
                .boundary_vertices(ring)
                .map_err(|_| Error::InvalidLoop(id))?;
            for v in vertices {
                let p = brep.vertices[v].position;
                if !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite() {
                    return Err(Error::NonFinitePosition(v));
                }
            }
            for &edge in ring {
                if !face_edges.insert(edge) {
                    return Err(Error::NonManifoldEdge(edge));
                }
                let count = edges.entry(edge).or_insert(0);
                *count += 1;
                if *count > 2 {
                    return Err(Error::NonManifoldEdge(edge));
                }
            }
        }
    }
    Ok(edges)
}
struct Projection {
    vertices: Vec<XYZ<f64>>,
    triangles: Vec<[usize; 3]>,
}
fn project(
    faces: &[FaceIndex],
    brep: &BRep,
    work: &mut impl FnMut(usize) -> Result<(), Error>,
) -> Result<Projection, Error> {
    incidence_with_work(faces, brep, work)?;
    let mut map = BTreeMap::new();
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    for &face in faces {
        let f = &brep.faces[face];
        work(f.inner_loops.len() + 1)?;
        let mut ids = Vec::new();
        let mut rings = Vec::new();
        for ring in core::iter::once(&f.outer_loop).chain(f.inner_loops.iter()) {
            work(ring.len())?;
            let ring_ids = brep.boundary_vertices(ring)?;
            let mut points = Vec::with_capacity(ring_ids.len());
            for &id in &ring_ids {
                let p = brep.vertices[id].position;
                let p = XYZ::new(p.x as f64, p.y as f64, p.z as f64);
                let n = *map.entry(id).or_insert_with(|| {
                    let n = vertices.len();
                    vertices.push(p);
                    n
                });
                points.push(p);
                ids.push(n);
            }
            rings.push(points);
        }
        // 派生f32数据的共面阈值按本面范围确定；m单位，不随世界平移扩大。
        let origin = rings[0][0];
        let extent = rings
            .iter()
            .flatten()
            .map(|p| (*p - origin).length())
            .fold(0_f64, f64::max);
        let tolerance = (extent * f32::EPSILON as f64 * 8.0).max(f64::MIN_POSITIVE);
        let result =
            rcmg_mesh::triangulate_polygon_3d_with_work(&rings[0], &rings[1..], tolerance, work)
                .map_err(|e| match e {
                    PolygonWorkError::Geometry(e) => Error::Triangulation(e),
                    PolygonWorkError::Stopped(e) => e,
                })?;
        work(result.len())?;
        triangles.extend(result.into_iter().map(|t| t.map(|i| ids[i])));
    }
    Ok(Projection {
        vertices,
        triangles,
    })
}
pub(crate) fn surface(shell: &Shell, brep: &BRep) -> Result<SurfaceProperties, Error> {
    let mut used = 0;
    let mut work = |n| charge(&mut used, n);
    let mesh = project(&shell.faces, brep, &mut work)?;
    measurement::measure_triangle_surface_with_work(
        &mesh.vertices,
        &mesh.triangles,
        MeshMeasureOptions::default(),
        || work(1),
    )
    .map_err(|e| match e {
        measurement::MeshMeasureWorkError::Measure(e) => Error::Measurement(e),
        measurement::MeshMeasureWorkError::Work(e) => e,
    })
}
pub(crate) fn mass(
    solid: &Solid,
    shells: &[Shell],
    brep: &BRep,
) -> Result<BoundaryMassProperties, Error> {
    let mut used = 0;
    let mut work = |n| charge(&mut used, n);
    let mut selected = BTreeSet::new();
    let mut selected_faces = BTreeSet::new();
    let mut all = Projection {
        vertices: Vec::new(),
        triangles: Vec::new(),
    };
    for (i, id) in core::iter::once(solid.outer_shell)
        .chain(solid.inner_shells.iter().copied())
        .enumerate()
    {
        work(1)?;
        if !selected.insert(id) {
            return Err(Error::InvalidBoundary);
        }
        let shell = shells.get(id).ok_or(Error::ShellNotFound(id))?;
        if !shell.is_closed
            || incidence_with_work(&shell.faces, brep, &mut work)?
                .values()
                .any(|n| *n != 2)
        {
            return Err(Error::NotClosedBoundary);
        }
        for &face in &shell.faces {
            if !selected_faces.insert(face) {
                return Err(Error::InvalidBoundary);
            }
        }
        let mut mesh = project(&shell.faces, brep, &mut work)?;
        let winding = orient_triangle_winding_with_work(&mesh.triangles, &mut work)?;
        if !winding.consistent
            || !winding.closed_incidence
            || winding.components.iter().any(|c| *c != 0)
        {
            return Err(Error::NotClosedBoundary);
        }
        mesh.triangles = winding.triangles;
        let m = measurement::integrate_triangle_boundary_with_work(
            &mesh.vertices,
            &mesh.triangles,
            MeshMeasureOptions::default(),
            || work(1),
        )
        .map_err(|e| match e {
            measurement::MeshMeasureWorkError::Measure(e) => Error::Measurement(e),
            measurement::MeshMeasureWorkError::Work(e) => e,
        })?;
        // 无向派生边没有author面方向；外壳统一正、指定空腔统一负，再交给同一积分Owner。
        let reverse = (m.boundary_signed_volume < 0.0) ^ (i > 0);
        let offset = all.vertices.len();
        work(mesh.vertices.len() + mesh.triangles.len())?;
        all.vertices.extend(mesh.vertices);
        all.triangles
            .extend(mesh.triangles.into_iter().map(|mut t| {
                if reverse {
                    t.swap(1, 2);
                }
                t.map(|v| v + offset)
            }));
    }
    measurement::integrate_triangle_boundary_with_work(
        &all.vertices,
        &all.triangles,
        MeshMeasureOptions::default(),
        || work(1),
    )
    .map_err(|e| match e {
        measurement::MeshMeasureWorkError::Measure(e) => Error::Measurement(e),
        measurement::MeshMeasureWorkError::Work(e) => e,
    })
}
