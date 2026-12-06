//! 原生精度、解析几何及角关系的多尺度消费者；不复制几何算法。
use crate::model::{Output, line};
use rcmg_core::{FloatScalar, Vec3, XY, XYZ};
use rcmg_curve::{CircleArc, CurveJet, EllipseArc, NurbsCurve};
use rcmg_geometry::{Axis2, Cylinder, Direction2, Direction3, Point3, Sphere};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    precision: String,
    scale_m: f64,
}

pub fn run(value: &Value) -> Result<Output, String> {
    let input: Input = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    if !input.scale_m.is_finite() || input.scale_m <= 0.0 {
        return Err("scale_m必须为有限正长度（m）".into());
    }
    match input.precision.as_str() {
        "f64" => evaluate(input.scale_m, 1e-12_f64, "f64"),
        "f32" => {
            let scale_m = input.scale_m as f32;
            if !scale_m.is_finite() || scale_m <= 0.0 {
                return Err("scale_m不能在f32中表示为有限正长度".into());
            }
            evaluate(scale_m, 1e-6_f32, "f32")
        }
        _ => Err("precision必须为f32或f64".into()),
    }
}

fn evaluate<T: FloatScalar + Into<f64>>(
    scale_m: T,
    tolerance_rad: T,
    precision: &str,
) -> Result<Output, String> {
    let zero = T::ZERO;
    let one = T::ONE;
    let radius_m = scale_m * T::from_f32(0.5);
    let normal = XYZ::new(zero, zero, one);
    let circle = CircleArc::full_circle(XYZ::ZERO, radius_m, normal);
    let ellipse = EllipseArc::full_ellipse(XYZ::ZERO, scale_m, radius_m, normal);
    let sphere = Sphere::new(Point3::origin(), radius_m);
    let cylinder = Cylinder::new(
        Point3::origin(),
        Vec3::new(zero, zero, one),
        radius_m,
        scale_m,
    );
    let circle_gap_m: f64 = (circle.evaluate(one) - circle.evaluate(zero))
        .length()
        .into();
    let ellipse_gap_m: f64 = (ellipse.evaluate(one) - ellipse.evaluate(zero))
        .length()
        .into();
    let quantities: [f64; 4] = [
        sphere.surface_area().into(),
        sphere.volume().into(),
        cylinder.surface_area().into(),
        cylinder.volume().into(),
    ];
    if quantities.iter().any(|v| !v.is_finite() || *v <= 0.0)
        || !circle_gap_m.is_finite()
        || !ellipse_gap_m.is_finite()
    {
        return Err("解析量超出当前精度的有限非零表示范围".into());
    }
    let direction = Direction2::new(one, zero);
    let spatial = Direction3::new(one, zero, zero);
    let axis = Axis2::new(XY::ZERO, XY::new(one, zero));
    let jet = quadratic_jet(scale_m);
    let vector = |v: XYZ<T>| [Into::<f64>::into(v.x), v.y.into(), v.z.into()];
    let summary = json!({
        "precision":precision,"scale_m":Into::<f64>::into(scale_m),
        "radius_m":Into::<f64>::into(radius_m),"tolerance_rad":Into::<f64>::into(tolerance_rad),
        "constants":{"pi":Into::<f64>::into(T::PI),"tau":Into::<f64>::into(T::TAU),"e":Into::<f64>::into(T::E)},
        "nurbs_jet":{"parameter":0.5,"parameter_unit":"1",
            "point_m":vector(jet.point),"first_m_per_parameter":vector(jet.first),
            "second_m_per_parameter2":vector(jet.second)},
        "circle_gap_m":circle_gap_m,"ellipse_gap_m":ellipse_gap_m,
        "sphere_area_m2":quantities[0],"sphere_volume_m3":quantities[1],
        "cylinder_area_m2":quantities[2],"cylinder_volume_m3":quantities[3],
        "direction2_parallel":direction.is_parallel(&Direction2::new(zero-one,zero),tolerance_rad),
        "direction2_perpendicular":direction.is_perpendicular(&Direction2::new(zero,one),tolerance_rad),
        "direction3_parallel":spatial.is_parallel(&Direction3::new(zero-one,zero,zero),tolerance_rad),
        "direction3_perpendicular":spatial.is_perpendicular(&Direction3::new(zero,zero,one),tolerance_rad),
        "axis_parallel":axis.is_parallel(&Axis2::new(XY::ZERO,XY::new(zero-one,zero)),tolerance_rad),
        "axis_perpendicular":axis.is_perpendicular(&Axis2::new(XY::ZERO,XY::new(zero,one)),tolerance_rad),
        "units":{"length":"m","area":"m²","volume":"m³","angle":"rad"},
        "scope":"同一原图元/曲线按原生精度计算；绘图平移只作对比，不改变源回执。"
    });
    let shift = Into::<f64>::into(scale_m) * 1.5;
    let display =
        |point: XYZ<T>, offset: f64| [point.x.into() + offset, point.y.into(), point.z.into()];
    let circle_points = (0..=64)
        .map(|i| display(circle.evaluate(T::from_f32(i as f32 / 64.0)), -shift))
        .collect();
    let ellipse_points = (0..=64)
        .map(|i| display(ellipse.evaluate(T::from_f32(i as f32 / 64.0)), shift))
        .collect();
    Ok(Output::plot(
        summary,
        vec![
            line(circle_points, "#245eae"),
            line(ellipse_points, "#148563"),
        ],
    ))
}

/// 同一公共Jet直接承接已有原生NURBS运算；不复制求值或导数算法。
fn quadratic_jet<T: FloatScalar>(scale_m: T) -> CurveJet<T> {
    let zero = T::ZERO;
    let one = T::ONE;
    let curve = NurbsCurve::new(
        vec![
            XYZ::ZERO,
            XYZ::new(scale_m * T::from_f32(0.5), scale_m, zero),
            XYZ::new(scale_m, zero, zero),
        ],
        vec![one; 3],
        vec![zero, zero, zero, one, one, one],
        2,
    );
    let t = T::from_f32(0.5);
    CurveJet {
        point: curve.evaluate(t),
        first: curve.derivative(t, 1),
        second: curve.derivative(t, 2),
    }
}
