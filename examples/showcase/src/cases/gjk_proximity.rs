//! 两个独立能力示例；只构造球/盒作者输入并调用真实 Collision Owner。
use crate::model::{Output, count, line, number};
use rcmg_collision::{GJK, GjkOptions, GjkReport, GjkStatus};
use rcmg_core::XYZ;
use rcmg_geometry::{AABB, Point3, Sphere};
use serde_json::{Value, json};

pub fn run(id: &str, v: &Value) -> Result<Output, String> {
    let offset = XYZ::new(
        number(v, "offset_x_m", -6., 6.)? as f32,
        number(v, "offset_y_m", -6., 6.)? as f32,
        number(v, "offset_z_m", -6., 6.)? as f32,
    );
    let size = number(v, "size_m", 0.01, 2.)? as f32;
    let options = GjkOptions {
        tolerance_m: number(v, "tolerance_m", 0., 1.)?,
        maximum_iterations: count(v, "maximum_iterations", 0, 256)? as u32,
    };
    let zero = XYZ::new(0., 0., 0.);
    let (report, gap, lines, shapes) = if id == "gjk-spheres" {
        let a = Sphere::new(Point3::new(0., 0., 0.), size);
        let b = Sphere::new(Point3::from_xyz(offset), size);
        let report = GJK::query(&a, &b, options).map_err(|e| e.to_string())?;
        let gap = ((f64::from(offset.x).powi(2)
            + f64::from(offset.y).powi(2)
            + f64::from(offset.z).powi(2))
        .sqrt()
            - 2. * f64::from(size))
        .max(0.);
        let mut lines = sphere_lines(zero, size, "#285ed0");
        lines.extend(sphere_lines(offset, size, "#bd3657"));
        (
            report,
            gap,
            lines,
            json!({"kind":"sphere","centers_m":[[0.,0.,0.],xyz(offset)],"radius_m":size}),
        )
    } else if id == "gjk-boxes" {
        let flat = number(v, "thickness_ratio", 0., 1.)? as f32;
        let half = XYZ::new(size, size, size * flat);
        let a = AABB::from_min_max(-half, half);
        let b = AABB::from_min_max(offset - half, offset + half);
        let report = GJK::query(&a, &b, options).map_err(|e| e.to_string())?;
        // 解析 oracle 读取构造后实际作者端点，不能用未舍入的 offset 反推范围。
        let (amin, amax, bmin, bmax) = (xyz(a.min), xyz(a.max), xyz(b.min), xyz(b.max));
        let gap = (0..3)
            .map(|i| (bmin[i] - amax[i]).max(amin[i] - bmax[i]).max(0.).powi(2))
            .sum::<f64>()
            .sqrt();
        let mut lines = box_lines(&a, "#285ed0");
        lines.extend(box_lines(&b, "#bd3657"));
        (
            report,
            gap,
            lines,
            json!({"kind":"aabb","min_m":[xyz(a.min),xyz(b.min)],"max_m":[xyz(a.max),xyz(b.max)]}),
        )
    } else {
        return Err("Unknown GJK example".into());
    };
    let mut out = Output::plot(receipt(report, gap, options, shapes), lines);
    out.scene.dimension = 3;
    Ok(out)
}

fn receipt(r: GjkReport, gap: f64, o: GjkOptions, shapes: Value) -> Value {
    let (status, reason) = match r.status {
        GjkStatus::Separated => ("separated", None),
        GjkStatus::WithinTolerance => ("within_tolerance", None),
        GjkStatus::Unresolved(reason) => ("unresolved", Some(format!("{reason:?}"))),
    };
    json!({"status":status,"stop_reason":reason,"iterations":r.iterations,"lower_distance_m":r.lower_distance_m,
        "upper_distance_m":r.upper_distance_m,"analytic_gap_m":gap,"tolerance_m":o.tolerance_m,
        "analytic_within_tolerance":gap<=o.tolerance_m,"shapes":shapes,
        "scope":"f32 author shapes, f64 relative computation; tolerance proximity, not penetration or strict interval certification"})
}

fn xyz(p: XYZ<f32>) -> [f64; 3] {
    [f64::from(p.x), f64::from(p.y), f64::from(p.z)]
}

// 只生成球面的三条显示大圆；不是碰撞多边形或 GJK 的离散替代输入。
fn sphere_lines(center: XYZ<f32>, radius: f32, color: &'static str) -> Vec<crate::model::Path> {
    (0..3)
        .map(|axis| {
            line(
                (0..=96)
                    .map(|i| {
                        let t = f64::from(i) * core::f64::consts::TAU / 96.;
                        let mut p = xyz(center);
                        p[axis] += f64::from(radius) * t.cos();
                        p[(axis + 1) % 3] += f64::from(radius) * t.sin();
                        p
                    })
                    .collect(),
                color,
            )
        })
        .collect()
}

// 原盒端点的显示投影；十二条原棱不含任何渲染三角对角线。
fn box_lines(b: &AABB, color: &'static str) -> Vec<crate::model::Path> {
    let point = |i: usize| {
        XYZ::new(
            if i & 1 == 0 { b.min.x } else { b.max.x },
            if i & 2 == 0 { b.min.y } else { b.max.y },
            if i & 4 == 0 { b.min.z } else { b.max.z },
        )
    };
    (0..8)
        .flat_map(|i| {
            (0..3).filter_map(move |axis| {
                if i & (1 << axis) == 0 {
                    Some(line(
                        vec![xyz(point(i)), xyz(point(i | (1 << axis)))],
                        color,
                    ))
                } else {
                    None
                }
            })
        })
        .collect()
}
