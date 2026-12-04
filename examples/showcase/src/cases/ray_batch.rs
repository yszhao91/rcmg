use crate::model::*;
use rcmg_core::XYZ;
use serde_json::{Value, json};

/// RCMG 混合图元射线批查；射线方向会归一化，命中距离与坐标均以 m 表示。
pub fn run(v: &Value) -> Result<Output, String> {
    use rcmg_geometry::ray_query::{Ray3, RayQueryLimits, RayTarget3, ray_query};

    let direction_scale = number(v, "direction_scale", 0.001, 1000.)?;
    let aabb_near = number(v, "aabb_near", 0.25, 30.)?;
    let sphere_center_z = number(v, "sphere_center_z", 0.25, 30.)?;
    let sphere_radius = number(v, "sphere_radius", 0.05, 3.)?;
    let triangle_z = number(v, "triangle_z", 0., 30.)?;
    let plane_z = number(v, "plane_z", 0., 30.)?;
    let plane_normal_z = if v.get("plane_normal_z").is_some() {
        number(v, "plane_normal_z", -4., 4.)?
    } else {
        1.
    };
    let max_targets = count(v, "max_targets", 4, 32)?;

    let ray = Ray3::new(XYZ::<f64>::ZERO, XYZ::new(0.0, 0.0, direction_scale))
        .map_err(|error| error.to_string())?;
    let aabb_far = aabb_near + 1.0;
    let triangle = [
        XYZ::new(-1.0, -1.0, triangle_z),
        XYZ::new(1.0, -1.0, triangle_z),
        XYZ::new(0.0, 1.0, triangle_z),
    ];
    let targets = [
        RayTarget3::Aabb {
            min: XYZ::new(-0.75, -0.75, aabb_near),
            max: XYZ::new(0.75, 0.75, aabb_far),
        },
        RayTarget3::Sphere {
            center: XYZ::new(0.0, 0.0, sphere_center_z),
            radius: sphere_radius,
        },
        RayTarget3::Triangle {
            a: triangle[0],
            b: triangle[1],
            c: triangle[2],
        },
        RayTarget3::Plane {
            point: XYZ::new(0.0, 0.0, plane_z),
            normal: XYZ::new(0., 0., plane_normal_z),
        },
    ];
    let hits = ray_query(&ray, &targets, RayQueryLimits { max_targets })
        .map_err(|error| error.to_string())?;

    let aabb_corners = [
        [-0.75, -0.75, aabb_near],
        [0.75, -0.75, aabb_near],
        [0.75, 0.75, aabb_near],
        [-0.75, 0.75, aabb_near],
        [-0.75, -0.75, aabb_far],
        [0.75, -0.75, aabb_far],
        [0.75, 0.75, aabb_far],
        [-0.75, 0.75, aabb_far],
    ];
    let mut lines = Vec::new();
    for (a, b) in [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0),
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 4),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ] {
        lines.push(line(vec![aabb_corners[a], aabb_corners[b]], "#f59e0b"));
    }

    for plane in [0_u8, 1] {
        let ring = (0..=32)
            .map(|sample| {
                let angle = std::f64::consts::TAU * sample as f64 / 32.0;
                if plane == 0 {
                    [
                        sphere_radius * angle.cos(),
                        sphere_radius * angle.sin(),
                        sphere_center_z,
                    ]
                } else {
                    [
                        sphere_radius * angle.cos(),
                        0.0,
                        sphere_center_z + sphere_radius * angle.sin(),
                    ]
                }
            })
            .collect();
        lines.push(line(ring, "#22c55e"));
    }
    lines.push(line(
        vec![
            [triangle[0].x, triangle[0].y, triangle[0].z],
            [triangle[1].x, triangle[1].y, triangle[1].z],
            [triangle[2].x, triangle[2].y, triangle[2].z],
            [triangle[0].x, triangle[0].y, triangle[0].z],
        ],
        "#a855f7",
    ));
    lines.push(line(
        vec![
            [-1.5, -1.5, plane_z],
            [1.5, -1.5, plane_z],
            [1.5, 1.5, plane_z],
            [-1.5, 1.5, plane_z],
            [-1.5, -1.5, plane_z],
        ],
        "#64748b",
    ));

    let ray_end = plane_z
        .max(aabb_far)
        .max(sphere_center_z + sphere_radius)
        .max(triangle_z)
        + 2.0;
    let endpoint = ray.point_at(ray_end).map_err(|error| error.to_string())?;
    lines.push(line(
        vec![
            [ray.origin().x, ray.origin().y, ray.origin().z],
            [endpoint.x, endpoint.y, endpoint.z],
        ],
        "#2563eb",
    ));
    for hit in &hits {
        let point = [hit.point.x, hit.point.y, hit.point.z];
        let radius = 0.16;
        lines.push(line(
            vec![
                [point[0] - radius, point[1], point[2]],
                [point[0] + radius, point[1], point[2]],
            ],
            "#ef4444",
        ));
        lines.push(line(
            vec![
                [point[0], point[1] - radius, point[2]],
                [point[0], point[1] + radius, point[2]],
            ],
            "#ef4444",
        ));
    }

    let hit_receipts = hits
        .iter()
        .map(|hit| {
            json!({
                "target_index": hit.target_index,
                "kind": match hit.kind {
                    rcmg_geometry::ray_query::RayTargetKind::Aabb => "aabb",
                    rcmg_geometry::ray_query::RayTargetKind::Sphere => "sphere",
                    rcmg_geometry::ray_query::RayTargetKind::Triangle => "triangle",
                    rcmg_geometry::ray_query::RayTargetKind::Plane => "plane",
                },
                "distance_m": hit.distance,
                "point_m": [hit.point.x, hit.point.y, hit.point.z],
                "barycentric": hit.barycentric,
            })
        })
        .collect::<Vec<_>>();
    Ok(Output::mesh(
        json!({
            "ray_origin_m": [ray.origin().x, ray.origin().y, ray.origin().z],
            "direction_input_scale": direction_scale,
            "plane_normal_z": plane_normal_z,
            "ray_direction_normalized": [ray.direction().x, ray.direction().y, ray.direction().z],
            "input_order": ["aabb", "sphere", "triangle", "plane"],
            "max_targets": max_targets,
            "hit_count": hits.len(),
            "hits_sorted_by": ["distance_m", "target_index"],
            "stable_tie_break": "target_index",
            "batch_is_atomic": true,
            "hits": hit_receipts,
        }),
        vec![],
        lines,
    ))
}
