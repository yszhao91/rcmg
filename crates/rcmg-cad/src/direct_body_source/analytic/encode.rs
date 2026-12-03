//! 精确字段位身份的解析支撑实习表；只合用同一支撑，不猜测拓扑稳定ID。
use super::*;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use rcmg_topo::{BRepPCurve, BRepTopology, CurveGeometry, ParametricCurve2D, SurfaceGeometry};

pub(in crate::direct_body_source) struct Supports<'a> {
    old: Option<&'a DirectBodySource>,
    ids: BTreeMap<[u32; 12], String>,
    curves: Vec<DirectBodyAnalyticCurve>,
}
impl<'a> Supports<'a> {
    pub fn new(old: Option<&'a DirectBodySource>) -> Self {
        Self {
            old,
            ids: BTreeMap::new(),
            curves: Vec::new(),
        }
    }
    pub fn finish(self) -> Vec<DirectBodyAnalyticCurve> {
        self.curves
    }
    fn id(
        &mut self,
        curve: &CurveGeometry,
        allocate: &mut impl FnMut() -> String,
        used: &mut BTreeSet<String>,
    ) -> Result<String, Error> {
        let mut value = definition(curve)?;
        let support_key = key(&value);
        if let Some(id) = self.ids.get(&support_key) {
            return Ok(id.clone());
        }
        if self.curves.len() >= 4096 {
            return Err(Error::InvalidTopology("解析支撑超过4096项预算"));
        }
        let mut old = self
            .old
            .and_then(|s| s.analytic_curves.as_ref())
            .into_iter()
            .flatten()
            .filter(|x| key(x) == support_key);
        let id = if let Some(prior) = old.next() {
            if old.next().is_some() {
                return Err(Error::InvalidTopology(
                    "多个不同支撑身份具有相同字段，不能猜测延续身份",
                ));
            }
            if !used.insert(prior.id.clone()) {
                return Err(Error::InvalidStableId(prior.id.clone()));
            }
            prior.id.clone()
        } else {
            super::super::index::allocate_one(allocate, used)?
        };
        value.id = id.clone();
        self.ids.insert(support_key, id.clone());
        self.curves.push(value);
        Ok(id)
    }
    pub fn edge(
        &mut self,
        curve: &CurveGeometry,
        allocate: &mut impl FnMut() -> String,
        used: &mut BTreeSet<String>,
    ) -> Result<DirectBodyEdgeGeometry, Error> {
        match curve {
            CurveGeometry::Line { start, end } => {
                Ok(DirectBodyEdgeGeometry::Line(DirectBodyLine {
                    start: super::super::validate::point(*start),
                    end: super::super::validate::point(*end),
                }))
            }
            CurveGeometry::CircularArc { .. } => Ok(DirectBodyEdgeGeometry::CircularArc {
                curve_id: self.id(curve, allocate, used)?,
            }),
            _ => Err(Error::UnsupportedGeometry(
                "v3首片仅接受Line/CircularArc支撑",
            )),
        }
    }
    pub fn face(
        &mut self,
        surface: &SurfaceGeometry,
        allocate: &mut impl FnMut() -> String,
        used: &mut BTreeSet<String>,
    ) -> Result<DirectBodyFaceSurface, Error> {
        match surface {
            SurfaceGeometry::Plane(x) => Ok(DirectBodyFaceSurface::Plane(DirectBodyPlane {
                origin: super::super::validate::point(x.origin),
                u_axis: super::super::validate::point(x.u_axis),
                v_axis: super::super::validate::point(x.v_axis),
            })),
            SurfaceGeometry::CurveExtrusion { profile, direction } => {
                Ok(DirectBodyFaceSurface::CurveExtrusion {
                    curve_id: self.id(profile, allocate, used)?,
                    direction: super::super::validate::point(*direction),
                })
            }
            _ => Err(Error::UnsupportedGeometry(
                "v3首片仅接受Plane/CircularArc拉伸侧壁",
            )),
        }
    }
}
fn key(x: &DirectBodyAnalyticCurve) -> [u32; 12] {
    [
        x.center[0],
        x.center[1],
        x.center[2],
        x.normal[0],
        x.normal[1],
        x.normal[2],
        x.reference_direction[0],
        x.reference_direction[1],
        x.reference_direction[2],
        x.radius,
        x.start_angle,
        x.end_angle,
    ]
    .map(f32::to_bits)
}
fn definition(curve: &CurveGeometry) -> Result<DirectBodyAnalyticCurve, Error> {
    let CurveGeometry::CircularArc {
        center,
        normal,
        reference_direction,
        radius,
        start_angle,
        end_angle,
    } = curve
    else {
        return Err(Error::UnsupportedGeometry("解析支撑不是CircularArc"));
    };
    let x = DirectBodyAnalyticCurve {
        id: String::new(),
        center: super::super::validate::point(*center),
        normal: super::super::validate::point(*normal),
        reference_direction: super::super::validate::point(*reference_direction),
        radius: *radius,
        start_angle: *start_angle,
        end_angle: *end_angle,
    };
    super::support::decode_curve(&x)?;
    Ok(x)
}
/// 只把原投影器完整逐值证明相同的参数曲线写为声明；不将近似采样冒充解析投影。
pub(in crate::direct_body_source) fn pcurve(
    topology: &BRepTopology,
    curve: &BRepPCurve,
    tolerance: f32,
) -> Result<DirectBodyPCurveGeometry, Error> {
    if let ParametricCurve2D::Line { origin, direction } = curve.curve {
        return Ok(DirectBodyPCurveGeometry::Line { origin, direction });
    }
    let SurfaceGeometry::Plane(plane) = topology.faces[curve.face_id.0].surface else {
        return Err(Error::UnsupportedGeometry(
            "解析非平面侧壁首片只接受原生Line UV",
        ));
    };
    let edge = &topology.edges[curve.edge_id.0];
    let projected = crate::exact_planar_pcurve::project_planar_curve(
        &edge.curve,
        edge.parameter_range,
        plane,
        tolerance,
    )
    .map_err(Error::PlanarCoordinates)?;
    if projected != curve.curve {
        return Err(Error::UnsupportedGeometry(
            "原pcurve不是未经近似的唯一解析投影",
        ));
    }
    Ok(DirectBodyPCurveGeometry::NativePlanarProjection)
}
