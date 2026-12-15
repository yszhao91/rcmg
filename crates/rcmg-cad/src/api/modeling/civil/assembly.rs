//! 米制工程示例的零件装配。轮廓在 XY 立面，纵向 Z，Y 向上。每个构件保留独立原生实体。
use crate::api::analysis::measurement::{
    ExactMassPropertiesOptions, compute_exact_mass_properties,
};
use crate::{
    ExactProfileEdge, ExactProfileLoop, ExactProfileRegion, ExactSolidAuditOptions,
    audit_exact_solid, extrude_exact_regions,
};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry};
use serde_json::{Value, json};

pub(super) fn segment(name: &str, start: XYZ<f32>, end: XYZ<f32>) -> ExactProfileEdge {
    ExactProfileEdge {
        source_name: name.into(),
        start,
        end,
        curve: CurveGeometry::Line { start, end },
        parameter_range: (0., 1.),
    }
}
/// 同一次重建的精确实体与清单。
pub struct CivilAssembly {
    /// 按构造顺序排列的唯一构件键与各自拥有的拓扑。
    pub bodies: Vec<(String, BRepTopology)>,
    /// 阶段名和该阶段完成时的累计构件数。
    pub stages: Vec<(&'static str, usize)>,
    /// 尺寸 m、构件体积 m³、求解与构件清单。
    pub summary: Value,
}
#[derive(Default)]
pub(super) struct Assembly {
    bodies: Vec<(String, BRepTopology)>,
    stages: Vec<(&'static str, usize)>,
    parts: Vec<Value>,
    volume: f64,
}
impl Assembly {
    /// 立面多边形坐标和沿线路方向的起止里程均为 m。
    pub fn prism(
        &mut self,
        key: &str,
        outline: &[[f32; 2]],
        range: [f32; 2],
    ) -> Result<(), String> {
        self.profile(key, outline, &[], range, false)
    }
    pub fn profile(
        &mut self,
        key: &str,
        outline: &[[f32; 2]],
        holes: &[Vec<[f32; 2]>],
        range: [f32; 2],
        side: bool,
    ) -> Result<(), String> {
        let (axis, n) = if side {
            (XYZ::Z, -XYZ::X)
        } else {
            (XYZ::X, XYZ::Z)
        };
        let make = |points: &[[f32; 2]], id: usize| {
            let pt = |[x, y]: [f32; 2]| axis * x + XYZ::Y * y + n * range[0];
            points
                .iter()
                .enumerate()
                .map(|(i, &a)| {
                    segment(
                        &format!("{key}/{id}/{i}"),
                        pt(a),
                        pt(points[(i + 1) % points.len()]),
                    )
                })
                .collect()
        };
        let inner = holes
            .iter()
            .enumerate()
            .map(|(i, h)| ExactProfileLoop {
                source_name: format!("{key}/void-{i}"),
                edges: make(h, i + 1),
            })
            .collect();
        self.solid(key, make(outline, 0), inner, range, side)
    }
    pub fn extrude(
        &mut self,
        key: &str,
        edges: Vec<ExactProfileEdge>,
        range: [f32; 2],
    ) -> Result<(), String> {
        self.solid(key, edges, vec![], range, false)
    }
    pub fn solid(
        &mut self,
        key: &str,
        edges: Vec<ExactProfileEdge>,
        holes: Vec<ExactProfileLoop>,
        [lo, hi]: [f32; 2],
        side: bool,
    ) -> Result<(), String> {
        let (axis, n) = if side {
            (XYZ::Z, -XYZ::X)
        } else {
            (XYZ::X, XYZ::Z)
        };
        let profile = ExactProfileRegion {
            source_name: key.into(),
            outer: ExactProfileLoop {
                source_name: format!("{key}/rim"),
                edges,
            },
            holes,
        };
        let body = extrude_exact_regions(&[profile], n * lo, axis, XYZ::Y, n * (hi - lo), 1e-5)
            .map_err(|e| format!("{key} extrusion: {e:?}"))?
            .topology;
        self.add(key, body)
    }
    pub fn add(&mut self, key: &str, body: BRepTopology) -> Result<(), String> {
        self.add_checked(key, body, None)
    }
    pub fn add_checked(
        &mut self,
        key: &str,
        body: BRepTopology,
        analytic: Option<f64>,
    ) -> Result<(), String> {
        let report = audit_exact_solid(&body, ExactSolidAuditOptions::for_feature_result(&body));
        if !report.is_valid() || body.solids.len() != 1 {
            return Err(format!("{key} boundary: {report:?}"));
        }
        let volume = if let Some(v) = analytic {
            let checked = report
                .mass_properties
                .ok_or("Missing audit integral")?
                .volume;
            if (checked - v).abs() > v * 0.02 {
                return Err(format!("{key} inconsistent integral {checked} vs {v}"));
            }
            v
        } else {
            compute_exact_mass_properties(&body, ExactMassPropertiesOptions::default())
                .map_err(|e| format!("{key} volume: {e:?}"))?
                .volume
        };
        if !volume.is_finite() || volume <= 0. {
            return Err(format!("{key} nonpositive volume"));
        }
        let arc_count = body
            .edges
            .iter()
            .filter(|e| matches!(e.curve, CurveGeometry::CircularArc { .. }))
            .count();
        let conics = body
            .edges
            .iter()
            .filter(|e| matches!(e.curve, CurveGeometry::Nurbs(_)))
            .count();
        self.parts.push(json!({"name":key,"faces":body.faces.len(),"volume_m3":volume,"circular_edges":arc_count,"nurbs_edges":conics}));
        self.bodies.push((key.to_owned(), body));
        self.volume += volume;
        Ok(())
    }
    pub fn step(&mut self, title: &'static str) {
        self.stages.push((title, self.parts.len()));
    }
    pub fn finish(mut self, title: &'static str, mut summary: Value) -> CivilAssembly {
        self.step(title);
        summary["components"] = json!(self.parts.len());
        summary["volume_m3"] = json!(self.volume);
        summary["parts"] = Value::Array(self.parts);
        CivilAssembly {
            bodies: self.bodies,
            stages: self.stages,
            summary,
        }
    }
}
