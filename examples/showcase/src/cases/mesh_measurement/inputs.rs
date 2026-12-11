//! 有限演示作者输入和解析形状；所有测度/三角化仍交唯一Owner。
use crate::model::number;
use rcmg_core::{Mat3, XYZ};
use serde_json::Value;
pub(super) type Prepared = (Vec<XYZ<f64>>, Vec<[usize; 3]>, Vec<Vec<XYZ<f64>>>);
pub(super) fn xyz(p: [f64; 3]) -> XYZ<f64> {
    XYZ::new(p[0], p[1], p[2])
}
pub(super) fn point(p: XYZ<f64>) -> [f64; 3] {
    [p.x, p.y, p.z]
}
pub(super) fn manual(v: &Value) -> Result<Option<Prepared>, String> {
    if v.get("vertices_m").is_none_or(Value::is_null) {
        return Ok(None);
    }
    let p = super::super::sample_geometry::points(v, "vertices_m", 256)?
        .into_iter()
        .map(xyz)
        .collect();
    let t = v["triangles"]
        .as_array()
        .filter(|a| a.len() <= 512)
        .ok_or("Expected at most512 triangles")?
        .iter()
        .map(|a| {
            let a = a
                .as_array()
                .filter(|a| a.len() == 3)
                .ok_or("Expected3 triangle indices")?;
            let mut out = [0; 3];
            for i in 0..3 {
                out[i] = a[i]
                    .as_u64()
                    .and_then(|i| usize::try_from(i).ok())
                    .ok_or("Expected usize index")?;
            }
            Ok(out)
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(Some((p, t, vec![])))
}
pub(super) fn surface(v: &Value) -> Result<Vec<Vec<XYZ<f64>>>, String> {
    let w = number(v, "width_m", 0.05, 10000.)?;
    let h = number(v, "height_m", 0.05, 10000.)?;
    let r = number(v, "cut_ratio", 0.1, 0.8)?;
    let shift = number(v, "shift_m", -1e6, 1e6)?;
    let angle = number(v, "tilt_degrees", -80., 80.)?.to_radians();
    let corners = match v["shape"].as_str().ok_or("Expected shape")? {
        "u" => vec![vec![
            [0., 0.],
            [w, 0.],
            [w, h],
            [w * (1. + r) * 0.5, h],
            [w * (1. + r) * 0.5, h * (1. - r)],
            [w * (1. - r) * 0.5, h * (1. - r)],
            [w * (1. - r) * 0.5, h],
            [0., h],
        ]],
        "hole" => vec![
            vec![[0., 0.], [w, 0.], [w, h], [0., h]],
            vec![
                [w * (1. - r) * 0.25, h * (1. - r) * 0.25],
                [w * (1. - r) * 0.25 + w * r, h * (1. - r) * 0.25],
                [w * (1. - r) * 0.25 + w * r, h * (1. - r) * 0.25 + h * r],
                [w * (1. - r) * 0.25, h * (1. - r) * 0.25 + h * r],
            ],
        ],
        "triangle" => vec![vec![[0., 0.], [w, 0.], [0., h]]],
        _ => return Err("Unknown surface shape".into()),
    };
    let rotation = Mat3::from_axis_angle(XYZ::new(1., 0., 0.), angle);
    Ok(corners
        .into_iter()
        .map(|ring| {
            ring.into_iter()
                .map(|p| rotation * XYZ::new(p[0], p[1], 0.) + XYZ::splat(shift))
                .collect()
        })
        .collect())
}
fn cube(size: XYZ<f64>, offset: XYZ<f64>) -> Prepared {
    let p = [
        [0., 0., 0.],
        [1., 0., 0.],
        [1., 1., 0.],
        [0., 1., 0.],
        [0., 0., 1.],
        [1., 0., 1.],
        [1., 1., 1.],
        [0., 1., 1.],
    ];
    let p: Vec<_> = p
        .into_iter()
        .map(|p| XYZ::new(p[0] * size.x, p[1] * size.y, p[2] * size.z) + offset)
        .collect();
    let faces = [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [3, 7, 6, 2],
        [0, 4, 7, 3],
        [1, 2, 6, 5],
    ];
    let triangles = faces
        .into_iter()
        .flat_map(|f| [[f[0], f[1], f[2]], [f[0], f[2], f[3]]])
        .collect();
    let rings = faces
        .into_iter()
        .map(|f| f.into_iter().map(|i| p[i]).collect())
        .collect();
    (p, triangles, rings)
}
pub(super) fn solid(v: &Value) -> Result<Prepared, String> {
    let size = XYZ::new(
        number(v, "width_m", 0.05, 10000.)?,
        number(v, "height_m", 0.05, 10000.)?,
        number(v, "depth_m", 0.05, 10000.)?,
    );
    let shift = XYZ::splat(number(v, "shift_m", -1e6, 1e6)?);
    let shape = v["shape"].as_str().ok_or("Expected shape")?;
    let (mut p, mut t, mut rings) = cube(size, shift);
    match shape {
        "cube" => {}
        "reversed" => {
            for t in &mut t {
                t.swap(1, 2);
            }
        }
        "open" => {
            t.drain(2..4);
        }
        "tetrahedron" => {
            p = vec![
                shift,
                shift + XYZ::new(size.x, 0., 0.),
                shift + XYZ::new(0., size.y, 0.),
                shift + XYZ::new(0., 0., size.z),
            ];
            t = vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
            rings = t
                .iter()
                .map(|f| f.iter().map(|&i| p[i]).collect())
                .collect();
        }
        "cavity" => {
            let r = number(v, "cut_ratio", 0.1, 0.8)?;
            let offset = number(v, "cavity_offset", 0.1, 0.9)?;
            let (q, u, b) = cube(size * r, shift + size * ((1. - r) * offset));
            let n = p.len();
            p.extend(q);
            t.extend(u.into_iter().map(|a| [a[0] + n, a[2] + n, a[1] + n]));
            rings.extend(b);
        }
        _ => return Err("Unknown solid shape".into()),
    }
    Ok((p, t, rings))
}
