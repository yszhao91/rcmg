//! 半圆拱洞门。用有向四分之一圆弧连接内外墙，保留开口，全部长度为 m。
use super::{CivilAssembly, PortalType, pier::rect, spec::dimension};
use super::{
    assembly::{Assembly, segment},
    section::section,
};
use crate::ExactProfileEdge;
use rcmg_core::XYZ;
use rcmg_topo::CurveGeometry;
use serde_json::json;
use std::f32::consts::FRAC_PI_2;

fn ring(cx: f32, z: f32, h: f32, r: f32, t: f32) -> Vec<ExactProfileEdge> {
    let center = XYZ::new(cx, h, z);
    let base = |x| XYZ::new(cx + x, 0., z);
    let spring = |x| XYZ::new(cx + x, h, z);
    let arc = |name: &str, radius: f32, normal: XYZ<f32>, dir: XYZ<f32>| ExactProfileEdge {
        source_name: name.into(),
        start: center + dir * radius,
        end: center + normal.cross(dir) * radius,
        curve: CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction: dir,
            radius,
            start_angle: 0.,
            end_angle: FRAC_PI_2,
        },
        parameter_range: (0., FRAC_PI_2),
    };
    let a = r + t;
    vec![
        segment("outer-east", base(a), spring(a)),
        arc("outer-ne", a, XYZ::Z, XYZ::X),
        arc("outer-nw", a, XYZ::Z, XYZ::Y),
        segment("outer-west", spring(-a), base(-a)),
        segment("west-base", base(-a), base(-r)),
        segment("inner-west", base(-r), spring(-r)),
        arc("inner-nw", r, -XYZ::Z, -XYZ::X),
        arc("inner-ne", r, -XYZ::Z, XYZ::Y),
        segment("inner-east", spring(r), base(r)),
        segment("east-base", base(r), base(a)),
    ]
}

pub(super) fn portal(
    style: PortalType,
    w: f32,
    h: f32,
    t: f32,
    length: f32,
    collar: f32,
    (ratio, slope): (Option<f32>, Option<f32>),
) -> Result<CivilAssembly, String> {
    dimension("clear_width_m", w, 5., 14.)?;
    dimension("wall_height_m", h, 2., 6.)?;
    dimension("lining_m", t, 0.25, 0.85)?;
    dimension("length_m", length, 3., 12.)?;
    dimension("collar_m", collar, 0.2, 0.7)?;
    if slope.is_some() && style != PortalType::Oblique {
        return Err("cut_slope requires oblique".into());
    }
    if matches!(style, PortalType::Oblique | PortalType::ThreeCenter) {
        let ratio = dimension("shoulder_ratio", ratio.unwrap_or(0.48), 0.35, 0.8)?;
        let slope = if style == PortalType::Oblique {
            dimension("cut_slope", slope.unwrap_or(0.62), 0.15, 0.85)?
        } else {
            0.
        };
        return super::compound::portal(section(w, h, false)?, t, length, collar, slope, ratio);
    }
    if ratio.is_some() {
        return Err("shoulder_ratio requires a compound arch".into());
    }
    let solved = section(w, h, true)?;
    let (r, h) = (solved.half, solved.height);
    let mut a = Assembly::default();
    let outer = r + t + collar;
    let twin = style == PortalType::Twin;
    let offset = if twin { outer + 0.6 } else { 0. };
    let centers = if twin {
        vec![-offset, offset]
    } else {
        vec![0.]
    };
    for (i, &x) in centers.iter().enumerate() {
        a.extrude(
            &format!("lining-{i}"),
            ring(x, -length, h, r, t),
            [-length, 0.],
        )?;
    }
    a.step("拱墙衬砌 / Arch lining");
    let mut ext = offset + outer;
    if matches!(style, PortalType::Twin | PortalType::Facade) {
        // 门墙围绕真实半圆孔口连续走边。前端环伸出墙面，互不重复计量。
        ext += 0.72;
        let top = h + outer + 0.42;
        let mut point = XYZ::new(-ext, 0., 0.);
        let mut edges = vec![];
        for (i, &x) in centers.iter().enumerate() {
            let c = XYZ::new(x, h, 0.);
            let left = XYZ::new(x - r, 0., 0.);
            edges.push(segment(&format!("plinth-{i}"), point, left));
            edges.push(segment(&format!("west-{i}"), left, c - XYZ::X * r));
            for (k, d) in [-XYZ::X, XYZ::Y].into_iter().enumerate() {
                edges.push(ExactProfileEdge {
                    source_name: format!("crown-{i}-{k}"),
                    start: c + d * r,
                    end: c + (-XYZ::Z).cross(d) * r,
                    curve: CurveGeometry::CircularArc {
                        center: c,
                        normal: -XYZ::Z,
                        reference_direction: d,
                        radius: r,
                        start_angle: 0.,
                        end_angle: FRAC_PI_2,
                    },
                    parameter_range: (0., FRAC_PI_2),
                });
            }
            point = XYZ::new(x + r, 0., 0.);
            edges.push(segment(&format!("east-{i}"), c + XYZ::X * r, point));
        }
        for (i, (x, y)) in [(ext, 0.), (ext, top), (-ext, top), (-ext, 0.)]
            .into_iter()
            .enumerate()
        {
            let end = XYZ::new(x, y, 0.);
            edges.push(segment(&format!("outer-{i}"), point, end));
            point = end;
        }
        a.extrude("headwall", edges, [0., 0.5])?;
        a.step("连拱端墙 / Headwall");
        for (i, &x) in centers.iter().enumerate() {
            a.extrude(
                &format!("collar-{i}"),
                ring(x, 0.5, h, r, t + collar),
                [0.5, 0.85],
            )?;
        }
        for (j, x) in [-ext + 0.36, ext - 0.36, 0.]
            .into_iter()
            .take(if twin { 3 } else { 2 })
            .enumerate()
        {
            a.prism(
                &format!("pilaster-{j}"),
                &rect(x, 0., 0.28, top),
                [0.5, 0.92],
            )?;
        }
        for (i, (y, dx, d)) in [
            (top, 0.12, 0.18),
            (top + 0.18, 0.28, 0.32),
            (top + 0.50, 0.08, 0.14),
        ]
        .into_iter()
        .enumerate()
        {
            a.prism(
                &format!("cornice-{i}"),
                &rect(0., y, ext + dx, d),
                [-0.22, 1.02],
            )?;
        }
    } else {
        a.extrude("collar", ring(0., 0., h, r, t + collar), [0., 0.5])?;
        if style == PortalType::Ribbed {
            for j in 0..4 {
                let z = -length * (j as f32 + 0.5) / 4.;
                a.extrude(
                    &format!("rib-{j}"),
                    ring(0., z - 0.16, h, r + t, collar),
                    [z - 0.16, z + 0.16],
                )?;
                for s in [-1., 1.] {
                    let mut p = [
                        [s * outer, 0.],
                        [s * (outer + 0.82), 0.],
                        [s * (outer + 0.14), h],
                        [s * outer, h],
                    ];
                    if s < 0. {
                        p.reverse()
                    }
                    a.prism(&format!("buttress-{j}-{s}"), &p, [z - 0.16, z + 0.16])?;
                }
            }
        }
    }
    a.step("洞口与加强构件 / Portal details");
    let end = ext + 0.27 * w;
    for (name, s) in [("wing-left", -1.), ("wing-right", 1.)] {
        let mut wing = [
            [s * ext, 0.],
            [s * end, 0.],
            [s * end, h * 0.28],
            [s * ext, h],
        ];
        if s < 0. {
            wing.reverse()
        }
        a.prism(name, &wing, [0., 0.5])?;
    }
    let front = if matches!(style, PortalType::Twin | PortalType::Facade) {
        0.92
    } else {
        0.5
    };
    a.prism("invert-slab", &rect(0., -t, ext, t), [-length, front])?;
    Ok(a.finish("翼墙与底板 / Wings and slab",json!({
  "section":solved.report,"radius_m":r,"clear_height_m":h+r,"portal_type":style,"bore_centers_m":centers,
  "clear_width_m":2.*r,"wall_height_m":h,"outer_radius_m":outer,
  "opening_m2":centers.len() as f32*(2.*r*h+FRAC_PI_2*r*r)
 })))
}
