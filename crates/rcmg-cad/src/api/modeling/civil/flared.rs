//! 圆端墩身。水平截面为矩形和两端半圆，直段长度不变，半径随标高按内凹圆弧增长。
//! 上下截面与纵向母线均使用有理二次曲线，侧壁用其张量积，保留共享接缝。
use super::assembly::Assembly;
use crate::{
    ExactProfileEdge, ExactProfileLoop, ExactProfileRegion,
    api::modeling::generated::{ExactLoftSection, LoftedElement, loft_exact_sections},
};
use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;
use rcmg_surface::NurbsSurface;
use rcmg_topo::{CurveGeometry, SurfaceGeometry};
use serde_json::{Value, json};
use std::f32::consts::FRAC_1_SQRT_2;

pub(super) struct Shaft {
    pub flat: f32,
    pub radius: f32,
    pub flare: f32,
    pub rise: f32,
    pub height: f32,
}
impl Shaft {
    pub fn report(&self) -> Value {
        json!({"flat_m":self.flat,"radius_m":self.radius,"flare_m":self.flare,
     "width_m":self.flat+2.*self.radius,"depth_m":2.*self.radius,
     "top_width_m":self.flat+2.*(self.radius+self.flare),"top_depth_m":2.*(self.radius+self.flare),
     "neck_m":self.height-self.rise,"concave_radius_m":self.curvature_radius()})
    }
    // 水平截面积为矩形与圆面积之和。沿高度对半径和半径平方作解析积分，
    // 避免多跨装配因重复高密度三角化造成体积误差与额外开销。
    fn volume(&self) -> f64 {
        let (r, d, h, w) = (
            self.radius as f64,
            self.flare as f64,
            self.rise as f64,
            self.flat as f64,
        );
        let q = (h * h + d * d) / (2. * d);
        let b = q + r;
        let arc_integral = 0.5 * (h * (q - d) + q * q * (h / q).asin());
        let radius_integral = b * h - arc_integral;
        let square_integral = (b * b + q * q) * h - h * h * h / 3. - 2. * b * arc_integral;
        let pi = std::f64::consts::PI;
        (self.height as f64 - h) * r * (pi * r + 2. * w)
            + pi * square_integral
            + 2. * w * radius_integral
    }
    fn curvature_radius(&self) -> f32 {
        (self.rise * self.rise + self.flare * self.flare) / (2. * self.flare)
    }
    pub fn add(&self, a: &mut Assembly, key: &str, x: f32, z: f32) -> Result<(), String> {
        let h = self.height;
        let neck = h - self.rise;
        let r = self.radius;
        let radius = self.curvature_radius();
        let turn = 2. * self.flare.atan2(self.rise);
        let w = (0.5 * turn).cos();
        // 两段二次母线共用颈部控制点和竖直切线。圆弧控制点是首末两切线的交点。
        let levels = [
            (0., r),
            (neck * 0.5, r),
            (neck, r),
            (neck + radius * (turn * 0.5).tan(), r),
            (h, r + self.flare),
        ];
        let vk = vec![0., 0., 0., 0.5, 0.5, 1., 1., 1.];
        let vw = vec![1., 1., 1., w, 1.];
        RoundLoft {
            levels: levels
                .into_iter()
                .map(|(y, r)| (y, r, self.flat * 0.5))
                .collect(),
            knots: vk,
            weights: vw,
            degree: 2,
            volume: self.volume(),
        }
        .add(a, key, XYZ::new(x, 0., z))
    }
}

// 纵向控制网和水平有理二次圆端截面的张量积。每行存标高、端半径、直段半长（m）。
pub(super) struct RoundLoft {
    pub levels: Vec<(f32, f32, f32)>,
    pub weights: Vec<f32>,
    pub knots: Vec<f32>,
    pub degree: usize,
    pub volume: f64,
}
impl RoundLoft {
    pub fn add(self, a: &mut Assembly, key: &str, origin: XYZ<f32>) -> Result<(), String> {
        let uk = vec![0., 0., 0., 1., 1., 1.];
        let Self {
            levels,
            weights: vw,
            knots: vk,
            degree,
            volume,
        } = self;
        // 截面平面使用 X、-Z，向上为正。圆端分别在最外点断开，以便直接核对正立面母线。
        let path = |i: usize, y: f32, r: f32, b: f32| {
            let p = |dx, dz| origin + XYZ::new(dx, y, dz);
            let points = [
                [p(-b, r), p(0., r), p(b, r)],
                [p(b, r), p(b + r, r), p(b + r, 0.)],
                [p(b + r, 0.), p(b + r, -r), p(b, -r)],
                [p(b, -r), p(0., -r), p(-b, -r)],
                [p(-b, -r), p(-b - r, -r), p(-b - r, 0.)],
                [p(-b - r, 0.), p(-b - r, r), p(-b, r)],
            ];
            points[i]
        };
        let weights = |i| {
            [
                1.,
                if matches!(i, 0 | 3) {
                    1.
                } else {
                    FRAC_1_SQRT_2
                },
                1.,
            ]
        };
        let section = |(y, r, b)| {
            let edges = (0..6)
                .map(|i| {
                    let points = path(i, y, r, b);
                    ExactProfileEdge {
                        source_name: format!("rim-{i}"),
                        start: points[0],
                        end: points[2],
                        curve: CurveGeometry::Nurbs(NurbsCurve::new(
                            points.to_vec(),
                            weights(i).to_vec(),
                            uk.clone(),
                            2,
                        )),
                        parameter_range: (0., 1.),
                    }
                })
                .collect();
            ExactLoftSection {
                source_name: format!("{key}/{y}"),
                plane_origin: origin + XYZ::Y * y,
                plane_u: XYZ::X,
                plane_v: -XYZ::Z,
                region: ExactProfileRegion {
                    source_name: key.into(),
                    outer: ExactProfileLoop {
                        source_name: "capsule".into(),
                        edges,
                    },
                    holes: vec![],
                },
            }
        };
        let mut loft = loft_exact_sections(
            &[section(levels[0]), section(levels[levels.len() - 1])],
            &[],
            Default::default(),
            Default::default(),
            false,
            true,
            1e-5,
        )
        .map_err(|e| format!("{key} closed profile {e}"))?;
        let mut coverage = [0u8; 6];
        for p in &loft.provenance {
            if !matches!(p.role.as_str(), "loft_rail" | "lofted_face") {
                continue;
            }
            let i = p
                .source_name
                .split(['@', '|'])
                .next()
                .and_then(|s| s.strip_prefix("rim-"))
                .and_then(|s| s.parse::<usize>().ok())
                .filter(|&i| i < 6)
                .ok_or("Missing capsule section identity")?;
            let column = |u: usize| {
                levels
                    .iter()
                    .map(|&(y, r, b)| path(i, y, r, b)[u])
                    .collect()
            };
            match p.element {
                LoftedElement::Edge(edge) => {
                    loft.topology.edges[edge.0].curve = CurveGeometry::Nurbs(NurbsCurve::new(
                        column(0),
                        vw.clone(),
                        vk.clone(),
                        degree,
                    ));
                    coverage[i] |= 1;
                }
                LoftedElement::Face(face) => {
                    let net = (0..3).map(column).collect();
                    let ws = weights(i)
                        .into_iter()
                        .map(|f| vw.iter().map(|g| f * g).collect())
                        .collect();
                    loft.topology.faces[face.0].surface = SurfaceGeometry::Nurbs(
                        NurbsSurface::new_with_weights(net, ws, uk.clone(), vk.clone(), 2, degree),
                    );
                    coverage[i] |= 2;
                }
                _ => return Err("Invalid capsule section identity".into()),
            }
        }
        if coverage != [3; 6] {
            return Err("Incomplete capsule surfaces".into());
        }
        a.add_checked(key, loft.topology, Some(volume))
    }
}

// 以两柱圆端的实际内侧半圆作系梁端边，避免平头梁与圆柱面仅相切于一条线。
pub(super) fn tie(
    a: &mut Assembly,
    key: &str,
    c: f32,
    z: f32,
    y: f32,
    r: f32,
    depth: f32,
) -> Result<(), String> {
    use super::assembly::segment;
    use crate::extrude_exact_regions;
    let left = XYZ::new(-c, y, z);
    let right = XYZ::new(c, y, z);
    let offset = XYZ::Z * r;
    let arc = |id: &str, center: XYZ<f32>, d: XYZ<f32>| ExactProfileEdge {
        source_name: id.into(),
        start: center + d * r,
        end: center + (-XYZ::Y).cross(d) * r,
        curve: CurveGeometry::CircularArc {
            center,
            normal: -XYZ::Y,
            reference_direction: d,
            radius: r,
            start_angle: 0.,
            end_angle: std::f32::consts::FRAC_PI_2,
        },
        parameter_range: (0., std::f32::consts::FRAC_PI_2),
    };
    let edges = vec![
        segment("front", left + offset, right + offset),
        arc("rf", right, XYZ::Z),
        arc("rb", right, -XYZ::X),
        segment("back", right - offset, left - offset),
        arc("lb", left, -XYZ::Z),
        arc("lf", left, XYZ::X),
    ];
    let profile = ExactProfileRegion {
        source_name: key.into(),
        holes: vec![],
        outer: ExactProfileLoop {
            source_name: "tie".into(),
            edges,
        },
    };
    let body = extrude_exact_regions(
        &[profile],
        XYZ::new(0., y, z),
        XYZ::X,
        -XYZ::Z,
        XYZ::Y * depth,
        1e-5,
    )
    .map_err(|e| format!("{key} {e}"))?
    .topology;
    a.add(key, body)
}
