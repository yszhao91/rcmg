//! 双柱桥墩与多跨装配共用一套截面。高度从承台顶量到盖梁底，尺寸和桩号为 m。
use super::{BridgeType, CivilAssembly, Deck, PierType, span, spec::dimension};
use super::{assembly::Assembly, section::section};
use serde_json::json;

pub(super) fn rect(x: f32, y: f32, half: f32, h: f32) -> [[f32; 2]; 4] {
    [
        [x - half, y],
        [x + half, y],
        [x + half, y + h],
        [x - half, y + h],
    ]
}

pub(super) fn bridge(
    style: PierType,
    spacing: f32,
    height: f32,
    (shaft, straight, flare): (f32, Option<f32>, Option<f32>),
    overhang: f32,
    depth: f32,
    deck: Option<Deck>,
) -> Result<CivilAssembly, String> {
    dimension("column_spacing_m", spacing, 3., 7.)?;
    dimension("height_m", height, 3., 10.)?;
    dimension("shaft_m", shaft, 0.7, 1.5)?;
    dimension("overhang_m", overhang, 1.4, 3.)?;
    dimension("cap_depth_m", depth, 0.7, 1.6)?;
    let (n, span, kind, ratio) = if let Some(d) = deck {
        if !(1..=3).contains(&d.span_count) {
            return Err("span_count outside [1,3]".into());
        }
        if d.rise_ratio.is_some()
            && !matches!(d.bridge_type, BridgeType::ThroughArch | BridgeType::Truss)
        {
            return Err("rise_ratio requires through_arch or truss".into());
        }
        (
            d.span_count,
            dimension("span_m", d.span_m, 8., 22.)?,
            d.bridge_type,
            dimension("rise_ratio", d.rise_ratio.unwrap_or(0.24), 0.16, 0.35)?,
        )
    } else {
        (0, 0., BridgeType::Girder, 0.)
    };
    let solved = section(spacing, height, false)?;
    let (x, h) = (solved.half, solved.height);
    let b = x + overhang;
    if style != PierType::Hammerhead && (straight.is_some() || flare.is_some()) {
        return Err("shaft_flat_m and flare_m require hammerhead".into());
    }
    let stem = if style == PierType::Hammerhead {
        super::flared::Shaft {
            flat: dimension("shaft_flat_m", straight.unwrap_or(1.6), 0.5, 1.8)?,
            radius: shaft * 0.5,
            flare: dimension("flare_m", flare.unwrap_or(1.08), 0.35, 1.2)?,
            rise: h * 0.57,
            height: h,
        }
    } else {
        super::flared::Shaft {
            flat: shaft * 0.4,
            radius: shaft * 0.5,
            flare: 0.16 * shaft,
            rise: 0.22 * h,
            height: h,
        }
    };
    let extent = stem.flat * 0.5 + stem.radius + stem.flare;
    if style == PierType::Hammerhead && extent > x + 0.85 * overhang {
        return Err("Crown exceeds cap underside. Reduce shaft_flat_m or flare_m".into());
    }
    let cap_z = if style == PierType::VFrame {
        0.9
    } else {
        (stem.radius + stem.flare + 0.13).max(0.9)
    };
    let l = span * n as f32;
    // 按起点顺序分配稳定支点名。改变跨径只更新位置，改变跨数只增减末端。
    let stations = (0..=n)
        .map(|i| span * i as f32 - l * 0.5)
        .collect::<Vec<_>>();
    let mut a = Assembly::default();
    for (i, &z) in stations.iter().enumerate() {
        a.prism(
            &format!("pier-{i}/footing"),
            &rect(0., -0.8, x + shaft, 0.8),
            [z - shaft - 0.5, z + shaft + 0.5],
        )?;
        let r = shaft * 0.5;
        let range = [z - r, z + r];
        if style == PierType::Hammerhead {
            stem.add(&mut a, &format!("pier-{i}/stem"), 0., z)?;
        } else if style == PierType::VFrame {
            let knee = h * 0.29;
            let w = shaft * 0.82;
            a.prism(&format!("pier-{i}/base"), &rect(0., 0., w, knee), range)?;
            for s in [-1., 1.] {
                let mut p = [
                    [0., knee],
                    [s * w, knee],
                    [s * (x + r), h],
                    [s * (x - r), h],
                ];
                if s < 0. {
                    p.reverse()
                }
                a.prism(&format!("pier-{i}/inclined-{s}"), &p, range)?;
            }
        } else {
            for (side, c) in [("left", -x), ("right", x)] {
                stem.add(&mut a, &format!("pier-{i}/shaft-{side}"), c, z)?;
            }
            if style == PierType::Trestle {
                for (j, f) in [0.21, 0.56].into_iter().enumerate() {
                    super::flared::tie(
                        &mut a,
                        &format!("pier-{i}/tie-{j}"),
                        x - stem.flat * 0.5,
                        z,
                        h * f,
                        r,
                        0.38 * shaft,
                    )?;
                }
            }
        }
    }
    a.step("承台与墩柱 / Footings and shafts");
    let top = h + depth;
    let bevel = 0.42 * depth;
    let bearings = [-x, 0., x];
    for (i, &z) in stations.iter().enumerate() {
        let flat = x + overhang * 0.85;
        a.prism(
            &format!("pier-{i}/cap"),
            &[
                [-flat, h],
                [flat, h],
                [b, h + bevel],
                [b, top],
                [-b, top],
                [-b, h + bevel],
            ],
            [z - cap_z, z + cap_z],
        )?;
        for (j, &c) in bearings.iter().enumerate() {
            a.prism(
                &format!("pier-{i}/bearing-{j}"),
                &rect(c, top, 0.34, 0.18),
                [z - 0.38, z + 0.38],
            )?;
        }
    }
    let mut arch_report = None;
    let mut title = "盖梁与支座 / Cap and bearings";
    if deck.is_some() {
        a.step(title);
        let y = top + 0.18;
        let girder = span * 0.072;
        for (i, z) in stations.windows(2).enumerate() {
            if kind == BridgeType::BoxGirder {
                span::box_girder(&mut a, i, [z[0], z[1]], x, y, girder)?;
                continue;
            }
            for (j, &c) in bearings.iter().enumerate() {
                let (p, q) = (y + 0.14, y + girder - 0.14);
                let end = y + girder;
                a.prism(
                    &format!("span-{i}/girder-{j}"),
                    &[
                        [c - 0.38, y],
                        [c + 0.38, y],
                        [c + 0.38, p],
                        [c + 0.11, p],
                        [c + 0.11, q],
                        [c + 0.5, q],
                        [c + 0.5, end],
                        [c - 0.5, end],
                        [c - 0.5, q],
                        [c - 0.11, q],
                        [c - 0.11, p],
                        [c - 0.38, p],
                    ],
                    [z[0], z[1]],
                )?;
            }
        }
        a.step("按跨径排梁 / Girders per span");
        let longitudinal = [-l * 0.5 - 0.5, l * 0.5 + 0.5];
        a.prism("deck", &rect(0., y + girder, b, 0.24), longitudinal)?;
        for (name, c) in [("west", -b + 0.12), ("east", b - 0.12)] {
            a.prism(
                &format!("parapet-{name}"),
                &rect(c, y + girder + 0.24, 0.12, 0.72),
                longitudinal,
            )?;
        }
        if matches!(kind, BridgeType::ThroughArch | BridgeType::Truss) {
            a.step("桥面与护栏 / Deck and parapets");
            arch_report =
                span::superstructure(&mut a, kind, &stations, b - 0.52, y + girder + 0.24, ratio)?;
        }
        title = match kind {
            BridgeType::ThroughArch => "圆拱与吊杆 / Ribs and hangers",
            BridgeType::Truss => "双侧桁架 / Through trusses",
            _ => "桥面与护栏 / Deck and parapets",
        };
    }
    Ok(a.finish(title,json!({
        "shaft":(style!=PierType::VFrame).then(||stem.report()),"cap_z_m":2.*cap_z,"pier_type":style,"bridge_type":deck.map(|v|v.bridge_type),"arch":arch_report,"section":solved.report,
        "column_spacing_m":x*2.,"height_m":h,"cap_width_m":2.*b,"cap_top_m":top,
        "support_count":stations.len(),"stations_m":stations,"span_count":n,"length_m":l
    })))
}
