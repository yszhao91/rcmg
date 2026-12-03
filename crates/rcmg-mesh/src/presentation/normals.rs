//! 显示法线的标量准入；算术复用原Core XYZ，旧f32与源几何f64共用正文。
use rcmg_core::{FloatScalar, XYZ};
use rcmg_geometry::{PredicateSign, orient2d_sign};

pub(super) trait PresentationScalar: FloatScalar {
    const SOURCE: bool;
    fn accepts_length(length: Self) -> bool;
    fn output(self) -> f32;
    fn wide(self) -> f64;
}
impl PresentationScalar for f32 {
    const SOURCE: bool = false;
    fn accepts_length(length: Self) -> bool {
        length > 1.0e-12
    }
    fn output(self) -> f32 {
        self
    }
    fn wide(self) -> f64 {
        f64::from(self)
    }
}
impl PresentationScalar for f64 {
    const SOURCE: bool = true;
    fn accepts_length(length: Self) -> bool {
        length.is_finite() && length > 0.
    }
    fn output(self) -> f32 {
        self as f32
    }
    fn wide(self) -> f64 {
        self
    }
}

pub(super) fn point<S: PresentationScalar>(value: [f32; 3]) -> XYZ<S> {
    XYZ::new(
        S::from_f32(value[0]),
        S::from_f32(value[1]),
        S::from_f32(value[2]),
    )
}

pub(super) fn weighted<S: PresentationScalar>(values: [[f32; 3]; 3]) -> Option<XYZ<S>> {
    let [a, b, c] = values.map(point::<S>);
    let normal = (b - a).cross(c - a);
    // 宽标量可避免f32差/乘及长度平方溢出/下溢，但不冒称任意消去已精确。
    // 三投影符号与原Geometry证书不一致时明确拒绝，不伪造极端三角的方向。
    if S::SOURCE && !signs_match(values, [normal.x.wide(), normal.y.wide(), normal.z.wide()]) {
        return None;
    }
    Some(normal)
}

pub(super) fn unit<S: PresentationScalar>(value: XYZ<S>) -> Option<XYZ<S>> {
    let length = value.length();
    S::accepts_length(length).then(|| value / length)
}

pub(super) fn output<S: PresentationScalar>(value: XYZ<S>) -> [f32; 3] {
    [value.x.output(), value.y.output(), value.z.output()]
}

fn signs_match(points: [[f32; 3]; 3], normal: [f64; 3]) -> bool {
    for ((x, y), component) in [(1, 2), (2, 0), (0, 1)].into_iter().zip(normal) {
        if !component.is_finite() {
            return false;
        }
        let projected = points.map(|p| [f64::from(p[x]), f64::from(p[y])]);
        let actual = if component > 0. {
            PredicateSign::Positive
        } else if component < 0. {
            PredicateSign::Negative
        } else {
            PredicateSign::Zero
        };
        if !orient2d_sign(projected[0], projected[1], projected[2]).is_ok_and(|certificate| {
            certificate.sign == actual
                && (certificate.sign == PredicateSign::Zero || !certificate.used_exact_path)
        }) {
            return false;
        }
    }
    true
}
