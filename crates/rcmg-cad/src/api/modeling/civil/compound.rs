//! 三心拱。两肩圆心在起拱线上，拱顶圆心在轴线上，交接点沿共用半径。
//! 对斜切面做仿射提升，二次有理弧精确表示斜截椭圆，前后对应弧保持相同权重。
use super::{
    CivilAssembly, PortalType,
    assembly::{Assembly, segment},
    pier::rect,
    section::Section,
};
use crate::{
    ExactProfileEdge, ExactProfileLoop, ExactProfileRegion,
    api::modeling::generated::{ExactLoftSection, loft_exact_sections},
};
use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;
use rcmg_topo::CurveGeometry;
use serde_json::json;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_4, SQRT_2};

// 圆心、半径（m）与弧段两端的单位径向量。
type ArcSpan = (XYZ<f32>, f32, XYZ<f32>, XYZ<f32>);
struct Arch {
    half: f32,
    h: f32,
    small: f32,
    big: f32,
    delta: f32,
}
impl Arch {
    fn new(half: f32, h: f32, ratio: f32) -> Self {
        let small = ratio * half;
        let delta = half - small;
        Self {
            half,
            h,
            small,
            delta,
            big: small + SQRT_2 * delta,
        }
    }
    fn crown(&self) -> f32 {
        self.h + self.big - self.delta
    }
    fn arcs(&self, t: f32) -> [ArcSpan; 4] {
        let v = XYZ::new(FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.);
        let u = XYZ::new(-v.x, v.y, 0.);
        let c = XYZ::new(0., self.h - self.delta, 0.);
        [
            (XYZ::new(self.delta, self.h, 0.), self.small + t, XYZ::X, v),
            (c, self.big + t, v, XYZ::Y),
            (c, self.big + t, XYZ::Y, u),
            (
                XYZ::new(-self.delta, self.h, 0.),
                self.small + t,
                u,
                -XYZ::X,
            ),
        ]
    }
    fn area(&self) -> f32 {
        self.h * self.half
            + self
                .arcs(0.)
                .into_iter()
                .map(|(c, r, a, b)| 0.5 * (r * r * FRAC_PI_4 + r * c.cross(b - a).z))
                .sum::<f32>()
    }
    fn outline(&self, t: f32, z: f32, slope: f32, rational: bool) -> Vec<ExactProfileEdge> {
        let lift = |p: XYZ<f32>| XYZ::new(p.x, p.y, z - slope * p.y);
        let point = |x, y| lift(XYZ::new(x, y, 0.));
        let arc = |i: usize, (c, r, a, b): (XYZ<f32>, f32, XYZ<f32>, XYZ<f32>), reverse: bool| {
            let (u, v) = if reverse { (b, a) } else { (a, b) };
            let (start, end) = (lift(c + u * r), lift(c + v * r));
            let (curve, range) = if rational {
                let weight = (FRAC_PI_4 * 0.5).cos();
                let control = lift(c + (u + v) * (r / (2. * weight * weight)));
                (
                    CurveGeometry::Nurbs(NurbsCurve::new(
                        vec![start, control, end],
                        vec![1., weight, 1.],
                        vec![0., 0., 0., 1., 1., 1.],
                        2,
                    )),
                    (0., 1.),
                )
            } else {
                (
                    CurveGeometry::CircularArc {
                        center: lift(c),
                        normal: if reverse { -XYZ::Z } else { XYZ::Z },
                        reference_direction: u,
                        radius: r,
                        start_angle: 0.,
                        end_angle: FRAC_PI_4,
                    },
                    (0., FRAC_PI_4),
                )
            };
            ExactProfileEdge {
                source_name: format!("arc-{i}"),
                start,
                end,
                curve,
                parameter_range: range,
            }
        };
        let r = self.half;
        let o = r + t;
        let mut edges = vec![segment("outer-right", point(o, 0.), point(o, self.h))];
        for (i, v) in self.arcs(t).into_iter().enumerate() {
            edges.push(arc(i, v, false))
        }
        edges.extend([
            segment("outer-left", point(-o, self.h), point(-o, 0.)),
            segment("base-left", point(-o, 0.), point(-r, 0.)),
            segment("inner-left", point(-r, 0.), point(-r, self.h)),
        ]);
        for (i, v) in self.arcs(0.).into_iter().rev().enumerate() {
            edges.push(arc(4 + i, v, true))
        }
        edges.extend([
            segment("inner-right", point(r, self.h), point(r, 0.)),
            segment("base-right", point(r, 0.), point(o, 0.)),
        ]);
        edges
    }
    fn loft(
        &self,
        a: &mut Assembly,
        key: &str,
        t: f32,
        planes: [(f32, f32); 2],
    ) -> Result<(), String> {
        let sections = planes.map(|(z, s)| ExactLoftSection {
            source_name: format!("{key}/{z}"),
            plane_origin: XYZ::Z * z,
            plane_u: XYZ::X,
            plane_v: (XYZ::Y - XYZ::Z * s) / (1. + s * s).sqrt(),
            region: ExactProfileRegion {
                source_name: key.into(),
                holes: vec![],
                outer: ExactProfileLoop {
                    source_name: "rim".into(),
                    edges: self.outline(t, z, s, true),
                },
            },
        });
        let result = loft_exact_sections(
            &sections,
            &[],
            Default::default(),
            Default::default(),
            false,
            true,
            1e-5,
        )
        .map_err(|e| format!("{key} loft {e}"))?;
        a.add(key, result.topology)
    }
}
pub(super) fn portal(
    s: Section,
    t: f32,
    length: f32,
    collar: f32,
    slope: f32,
    ratio: f32,
) -> Result<CivilAssembly, String> {
    let arch = Arch::new(s.half, s.height, ratio);
    let mut a = Assembly::default();
    let outer = s.half + t + collar;
    let front = (arch.crown() + t + collar) * slope;
    let style = if slope > 0. {
        PortalType::Oblique
    } else {
        PortalType::ThreeCenter
    };
    if slope > 0. {
        oblique_sections(&arch, &mut a, t, length, front, slope, collar)?;
    } else {
        a.extrude("lining", arch.outline(t, -length, 0., false), [-length, 0.])?;
        a.step("三心拱衬砌 / Three-centred arch");
        a.extrude(
            "collar",
            arch.outline(t + collar, 0., 0., false),
            [0., 0.45],
        )?;
    }
    a.step("加强端环 / Collar");
    let toe = front + 0.45;
    for side in [-1., 1.] {
        a.prism(
            &format!("curb-{side}"),
            &rect(side * (s.half - 0.2), 0., 0.2, 0.24),
            [-length, toe],
        )?;
    }
    a.prism("slab", &rect(0., -t, outer, t), [-length, toe])?;
    let (c, r, _, d) = arch.arcs(0.)[0];
    let j = c + d * r;
    Ok(a.finish("两侧缘石与底板 / Curbs and slab",json!({
  "portal_type":style,"bore_centers_m":[0.],"clear_width_m":2.*s.half,"outer_radius_m":outer,"wall_height_m":s.height,
  "section":s.report,"clear_height_m":arch.crown(),"opening_m2":arch.area(),
  "compound":{"shoulder_radius_m":arch.small,"crown_radius_m":arch.big,"center_offset_m":arch.delta,"join_m":[j.x,j.y],"slope":slope,"toe_m":toe,"crown_z_m":toe-slope*arch.crown()}
 })))
}

fn oblique_sections(
    arch: &Arch,
    a: &mut Assembly,
    t: f32,
    length: f32,
    front: f32,
    slope: f32,
    collar: f32,
) -> Result<(), String> {
    arch.loft(a, "lining", t, [(-length, 0.), (front, slope)])?;
    a.step("三心拱斜切 / Oblique compound arch");
    arch.loft(
        a,
        "collar",
        t + collar,
        [(front, slope), (front + 0.45, slope)],
    )
}
