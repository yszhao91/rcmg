//! 双线铁路圆端形实体墩。参照黄冈至黄梅铁路图 4.3-6 的标注尺寸，
//! 其余尺寸为演示参数。Y=0 位于承台顶，支承垫石顶不计入墩高。
mod crown;
use super::{
    CivilAssembly, assembly::Assembly, flared::RoundLoft, pier::rect, section::section,
    spec::dimension,
};
use rcmg_core::XYZ;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// 铁路圆端实体墩。横桥向 X、顺桥向 Z，长度单位 m。
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RailwayPier {
    /// 承台顶至顶帽顶，5–14 m。
    pub height_m: f32,
    /// 下部圆端截面总宽，5.6–6.6 m。
    pub body_width_m: f32,
    /// 下部圆端直径，1.8–2.4 m。
    pub body_depth_m: f32,
    /// 内凹弧段的垂直高度，2.4–4.3 m。
    pub transition_m: f32,
    /// 左右垫石轴距，4.2–5.0 m。
    pub pad_spacing_m: f32,
    /// 承台下方显示的桩段长度，0–5 m，0 表示不显示桩段。
    pub pile_stub_m: f32,
}

const TOP_WIDTH: f32 = 7.8;
const TOP_DEPTH: f32 = 3.;
const LIP: f32 = 0.32;
const PAD_HEIGHT: f32 = 0.35;
const PAD_WIDTH: f32 = 1.2;
const PAD_LENGTH: f32 = 2.4;
const RECESS: f32 = 1.5;
const BEVEL: f32 = 0.16;
const FOOT: [f32; 3] = [9.4, 1.6, 4.6];

// 两立面弧在同一标高展开，直段半长由两条母线之差确定。
struct Generator {
    base: f64,
    radius: f64,
}
impl Generator {
    fn new(bottom: f32, top: f32, h: f64) -> Self {
        let d = (top as f64 - bottom as f64) * 0.5;
        Self {
            base: bottom as f64 * 0.5,
            radius: (h * h + d * d) / (2. * d),
        }
    }
    fn at(&self, t: f64) -> (f64, f64) {
        let a = (self.radius * self.radius - t * t).sqrt();
        (self.base + t * t / (self.radius + a), t / a)
    }
}

impl RailwayPier {
    // 两个半径不同的圆弧不能共用同一有理二次高度参数。按标高分段，
    // 以两端解析切向构造三次 Hermite 母线。横断面始终为精确有理半圆。
    fn shaft(self, neck: f64, x: &Generator, z: &Generator) -> RoundLoft {
        const N: usize = 20;
        let h = self.transition_m as f64;
        let dy = h / N as f64;
        let mut levels = Vec::with_capacity(4 + 3 * N);
        let mut knots = vec![0.; 4];
        let mut control = |y: f64, t: f64, offset: f64| {
            let (w, dw) = x.at(t);
            let (r, dr) = z.at(t);
            let end = r + dr * offset;
            levels.push((
                (y + offset) as f32,
                end as f32,
                (w + dw * offset - end) as f32,
            ));
        };
        for i in 0..=3 {
            control(neck * i as f64 / 3., 0., 0.);
        }
        for i in 0..N {
            let t = i as f64 * dy;
            knots.extend([0.5 + 0.5 * i as f32 / N as f32; 3]);
            control(neck + t, t, dy / 3.);
            control(neck + t + dy, t + dy, -dy / 3.);
            control(neck + t + dy, t + dy, 0.);
        }
        knots.extend([1.; 4]);
        // 以独立圆弧截面面积求积校核 B-Rep 的闭壳体积。
        let area = |t| {
            let r = z.at(t).0;
            r * (4. * (x.at(t).0 - r) + std::f64::consts::PI * r)
        };
        let volume = area(0.) * neck
            + (0..512)
                .map(|i| area(h * (i as f64 + 0.5) / 512.))
                .sum::<f64>()
                * h
                / 512.;
        RoundLoft {
            weights: vec![1.; levels.len()],
            levels,
            knots,
            degree: 3,
            volume,
        }
    }
    pub(super) fn build(self) -> Result<CivilAssembly, String> {
        let h = dimension("height_m", self.height_m, 5., 14.)?;
        let w = dimension("body_width_m", self.body_width_m, 5.6, 6.6)?;
        let d = dimension("body_depth_m", self.body_depth_m, 1.8, 2.4)?;
        let rise = dimension("transition_m", self.transition_m, 2.4, 4.3)?;
        let spacing = dimension("pad_spacing_m", self.pad_spacing_m, 4.2, 5.)?;
        let stub = dimension("pile_stub_m", self.pile_stub_m, 0., 5.)?;
        if stub > 0. && stub < 0.05 {
            return Err("pile_stub_m must be zero or at least 0.05 m".into());
        }
        let solved = section(spacing, h, false)?;
        let center = solved.half;
        let top = solved.height;
        let out = (center + PAD_WIDTH * 0.5 - (TOP_WIDTH - TOP_DEPTH) * 0.5).max(0.);
        let clearance = TOP_DEPTH * 0.5 - out.hypot(PAD_LENGTH * 0.5);
        if clearance <= 0. || center - PAD_WIDTH * 0.5 <= RECESS * 0.5 {
            return Err("Pad outside cap or over central recess".into());
        }
        let mut a = Assembly::default();
        let mut piles = vec![];
        if stub > 0. {
            for i in 0..4 {
                for j in 0..2 {
                    let start = XYZ::new(
                        (i as f32 - 1.5) * 2.45,
                        -FOOT[1] - stub,
                        (j as f32 - 0.5) * 2.65,
                    );
                    crown::pile(&mut a, &format!("pier-0/pile-{i}-{j}"), start, stub)?;
                    piles.push([start.x, start.z]);
                }
            }
        }
        a.prism(
            "pier-0/footing",
            &rect(0., -FOOT[1], FOOT[0] * 0.5, FOOT[1]),
            [-FOOT[2] * 0.5, FOOT[2] * 0.5],
        )?;
        a.step("承台与基础 / Foundation");
        let neck = (top - LIP) as f64 - rise as f64;
        let x = Generator::new(w, TOP_WIDTH, rise as f64);
        let z = Generator::new(d, TOP_DEPTH, rise as f64);
        self.shaft(neck, &x, &z)
            .add(&mut a, "pier-0/stem", XYZ::ZERO)?;
        a.step("圆端墩身与弧形托盘 / Solid pier");
        for (side, s) in [("left", -1.), ("right", 1.)] {
            crown::cap(&mut a, &format!("pier-0/cap-{side}"), s, top)?;
        }
        a.step("圆端顶帽与中央凹槽 / Recessed cap");
        for (side, s) in [("left", -1.), ("right", 1.)] {
            a.prism(
                &format!("pier-0/pad-{side}"),
                &rect(s * center, top, PAD_WIDTH * 0.5, PAD_HEIGHT),
                [-PAD_LENGTH * 0.5, PAD_LENGTH * 0.5],
            )?;
        }
        Ok(a.finish(
            "两侧支承垫石 / Bearing plinths",
            json!({
                "pier_type":"railway","height_m":top,"section":solved.report,
                "body_width_m":w,"body_depth_m":d,"body_flat_m":w-d,
                "cap_width_m":TOP_WIDTH,"cap_z_m":TOP_DEPTH,"cap_depth_m":LIP,
                "recess_m":RECESS,"bevel_m":BEVEL,"neck_m":neck,"transition_m":rise,
                "front_radius_m":x.radius,"side_radius_m":z.radius,
                "pad_spacing_m":center*2.,"pad_centers_x_m":[-center,center],
                "pad_width_m":PAD_WIDTH,"pad_length_m":PAD_LENGTH,"pad_height_m":PAD_HEIGHT,
                "pad_edge_clearance_m":clearance,"footing_xyz_m":FOOT,
                "pile_centers_xz_m":piles,"pile_diameter_m":1.,"pile_stub_m":stub
            }),
        ))
    }
}
