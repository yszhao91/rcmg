//! 局部坐标绘制已选曲面边界，瓦片定位、包围体和选择均由公共库求值。
use crate::model::{Output, line};
use rcmg_geometry::geodesy::{GeodeticPosition, ReferenceEllipsoid};
use rcmg_spatial::tile_hierarchy::{
    GeographicTile, TileFocus, TileProjection, TileSelectionBudget, TileView,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    axes_m: [f64; 2],
    longitude_rad: f64,
    latitude_rad: f64,
    eye_height_m: f64,
    level: u32,
    heights_m: [f64; 2],
    errors_m: Vec<f64>,
    missing: Vec<usize>,
    max_visited: usize,
    max_requests: Option<usize>,
    opaque_radius_m: Option<f64>,
    visible_keep_m: Option<f64>,
    #[serde(default)]
    progressive: bool,
    relative_clip_columns: Option<[[f32; 4]; 4]>,
    max_error_pixels: f64,
    fov_rad: f64,
    height_pixels: u32,
}

pub(super) fn run(v: &Value) -> Result<Output, String> {
    let p: Input = serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
    if p.errors_m.len() > 5 {
        return Err("Web 预览最多显示五层".into());
    }
    let body = ReferenceEllipsoid::new(p.axes_m[0], p.axes_m[1]).map_err(|e| e.to_string())?;
    let camera = GeodeticPosition {
        longitude_rad: p.longitude_rad,
        latitude_rad: p.latitude_rad,
        height_m: p.eye_height_m,
    };
    let frame = body.enu_frame(camera).map_err(|e| e.to_string())?;
    let eye = frame.origin;
    let root = GeographicTile::locate(p.level, p.longitude_rad, p.latitude_rad)?;
    let (tree, keys) = root.hierarchy(body, p.heights_m, &p.errors_m)?;
    let mut ready = vec![true; keys.len()];
    for i in p.missing {
        if i >= ready.len() || !ready[i] {
            return Err("未就绪节点索引越界或重复".into());
        }
        ready[i] = false;
    }
    let view = TileView {
        position: [eye.x, eye.y, eye.z],
        height_pixels: p.height_pixels,
        projection: TileProjection::Perspective {
            vertical_fov_radians: p.fov_rad,
        },
        maximum_error_pixels: p.max_error_pixels,
    };
    let mut focus = TileFocus {
        relative_frustum: None,
        opaque_radius_m: p.opaque_radius_m,
    };
    if let Some(columns) = p.relative_clip_columns {
        let [x, y, z, w] = columns.map(|[x, y, z, w]| rcmg_core::XYZW::new(x, y, z, w));
        focus.relative_frustum = Some(
            rcmg_geometry::Frustum::try_from_matrix_with_depth(
                rcmg_core::Mat4::from_cols(x, y, z, w),
                rcmg_geometry::ClipDepthRange::ZeroToOne,
            )
            .map_err(|e| e.to_string())?,
        );
    }
    let budget = TileSelectionBudget {
        maximum_visited: p.max_visited,
        maximum_requests: p
            .max_requests
            .unwrap_or(TileSelectionBudget::default().maximum_requests),
    };
    if p.visible_keep_m.is_some()
        && p.opaque_radius_m
            .is_some_and(|radius| radius > p.axes_m[1] + p.heights_m[0])
    {
        return Err("内球超过极半径与最低高程之和".into());
    }
    let result = if p.progressive {
        let cut = p
            .visible_keep_m
            .map(|keep| focus.visibility(&view, keep))
            .transpose()?;
        tree.select_progressive(
            &[view],
            &[focus],
            budget,
            |i| ready[i],
            |i, _| {
                let n = &tree.nodes()[i];
                cut.as_ref()
                    .is_none_or(|f| f.intersects(n.center, n.radius))
            },
        )
    } else if let Some(keep) = p.visible_keep_m {
        tree.select_visible(&[view], &[focus], budget, |i| ready[i], keep)
    } else {
        tree.select_focused(&[view], &[focus], budget, |i| ready[i], |_, _| true)
    }?;
    let mut lines = Vec::new();
    let mut draw = |tile: GeographicTile, color| -> Result<(), String> {
        let [w, s, e, n] = tile.bounds_rad();
        let corners = [(w, s), (e, s), (e, n), (w, n), (w, s)];
        let mut points = Vec::new();
        for pair in corners.windows(2) {
            let ((x, y), (a, b)) = (pair[0], pair[1]);
            for i in 0..8 {
                let t = f64::from(i) / 8.;
                let q = body
                    .to_fixed(GeodeticPosition {
                        longitude_rad: x + (a - x) * t,
                        latitude_rad: y + (b - y) * t,
                        height_m: 0.,
                    })
                    .map_err(|e| e.to_string())?;
                let c = frame.to_local(q);
                points.push([c.x, c.z, -c.y]);
            }
        }
        points.push(points[0]);
        lines.push(line(points, color));
        Ok(())
    };
    if !result.complete {
        draw(root, "#bf4a26")?;
    }
    for &index in &result.selected {
        draw(
            keys[index],
            ["#be661e", "#3372ac", "#127c60", "#784abb", "#087990"]
                [(keys[index].key()[0] - p.level) as usize],
        )?;
    }
    Ok(Output::mesh(
        json!({
            "selected_count":result.selected.len(),"visited":result.visited,"coarse_tiles":result.coarse_tiles,"complete":result.complete,
            "unresolved_leaves":result.unresolved_leaves,"budget_limited":result.budget_limited,"root":root.key(),
            "eye_fixed_m":view.position,"requests":result.requests,"selected":result.selected.iter().map(|&i|keys[i].key()).collect::<Vec<_>>()
        }),
        vec![],
        lines,
    ))
}
