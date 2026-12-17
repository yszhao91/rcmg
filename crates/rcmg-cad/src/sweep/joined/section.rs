//! 只接受净环与原环逐边对应的单连通材料块，禁止把切掉的自交当修复。
use super::{EPS_M, JoinedSweepError as Error};
use alloc::{collections::BTreeSet, vec::Vec};
use rcmg_core::XY;
use rcmg_geometry::Polygon2;
use rcmg_mesh::{PlanarPolygonVertex, PolygonTriangulationOptions, triangulate_planar_polygon};
use rcmg_topo::polygon::{PolygonError, PolygonOptions, PolygonRegion, normalize_polygons};

pub(crate) fn normalized(rings: &[Polygon2<f64>], invalid: Error) -> Result<PolygonRegion, Error> {
    let mut set = normalize_polygons(
        rings,
        PolygonOptions {
            tolerance_m: EPS_M,
            ..Default::default()
        },
    )
    .map_err(|e| {
        if e == PolygonError::BudgetExceeded {
            Error::BudgetExceeded
        } else {
            invalid
        }
    })?;
    if set.regions.len() != 1 || set.regions[0].holes.len() + 1 != rings.len() {
        return Err(invalid);
    }
    let mut seen = BTreeSet::new();
    for (i, ring) in set.boundaries().enumerate() {
        for edge in &ring.sources {
            let [source] = edge.as_slice() else {
                return Err(invalid);
            };
            let [a, b] = source.parameters;
            if (i == 0) != (source.contour == 0)
                || (b - a).abs() != 1.
                || !seen.insert((source.contour, source.edge))
            {
                return Err(invalid);
            }
        }
    }
    if seen.len() != rings.iter().map(Polygon2::vertex_count).sum::<usize>() {
        return Err(invalid);
    }
    Ok(set.regions.remove(0))
}

pub(super) struct Section {
    pub points: Vec<XY<f64>>,
    pub edges: Vec<[usize; 2]>,
    pub cap: Vec<[usize; 3]>,
    pub bounds: [f64; 2],
}
impl Section {
    pub fn new(profile: &[Polygon2<f64>]) -> Result<Self, Error> {
        if profile.is_empty() || profile.iter().any(|ring| ring.vertex_count() < 3) {
            return Err(Error::InvalidProfile);
        }
        let region = normalized(profile, Error::InvalidProfile)?;
        let mut points = Vec::new();
        let mut edges = Vec::new();
        let mut bounds = [f64::INFINITY, f64::NEG_INFINITY];
        let mut loops = Vec::new();
        for ring in core::iter::once(&region.outer).chain(&region.holes) {
            let start = points.len();
            let v = &ring.polygon.vertices;
            for (&a, &b) in v.iter().zip(v.iter().cycle().skip(1)) {
                bounds[0] = bounds[0].min(a.x);
                bounds[1] = bounds[1].max(a.x);
                points.push(a);
                // 跨越转轴时两侧的接法不同。显式切边，封口与侧壁用相同的轴点。
                if (a.x < 0. && b.x > 0.) || (a.x > 0. && b.x < 0.) {
                    points.push(XY::new(0., a.y + (b.y - a.y) * (-a.x / (b.x - a.x))));
                }
            }
            let mut polygon = Vec::new();
            for i in start..points.len() {
                edges.push([i, if i + 1 == points.len() { start } else { i + 1 }]);
                polygon.push(PlanarPolygonVertex {
                    point: [points[i].x, points[i].y],
                    payload: i,
                });
            }
            loops.push(polygon);
        }
        let cap = triangulate_planar_polygon(
            &loops[0],
            &loops[1..],
            PolygonTriangulationOptions {
                distance_tolerance: EPS_M,
            },
        )
        .map_err(|_| Error::InvalidProfile)?;
        if cap.len() != points.len() + 2 * region.holes.len() - 2 {
            return Err(Error::InvalidProfile);
        }
        Ok(Self {
            points,
            edges,
            cap,
            bounds,
        })
    }
}
