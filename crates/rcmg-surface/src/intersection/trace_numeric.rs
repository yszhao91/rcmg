//! 交线局部方程与预测方向；所有消元仍由 Linalg 唯一内核执行。
use super::{IntersectionError as Error, Surface, numeric as n};
use alloc::{vec, vec::Vec};
use rcmg_core::{FloatScalar, XYZ};

fn tangent_basis<T: FloatScalar>(
    surface: &dyn Surface<T>,
    uv: (T, T),
) -> Result<[XYZ<T>; 3], Error> {
    let [_, du, dv] = surface.differential(uv.0, uv.1)?;
    let a = n::norm(du)?;
    let b = n::norm(dv)?;
    if a == T::zero() || b == T::zero() {
        return Err(Error::SingularJacobian);
    }
    let cross = (du / a).cross(dv / b);
    let length = n::norm(cross)?;
    if length <= T::from_f32(1.0e-10) {
        return Err(Error::SingularJacobian);
    }
    Ok([du, dv, cross / length])
}
pub(super) fn direction<T: FloatScalar>(
    a: &dyn Surface<T>,
    b: &dyn Surface<T>,
    x: [T; 4],
) -> Result<XYZ<T>, Error> {
    let na = tangent_basis(a, (x[0], x[1]))?[2];
    let nb = tangent_basis(b, (x[2], x[3]))?[2];
    let cross = na.cross(nb);
    let length = n::norm(cross)?;
    if length <= T::from_f32(1.0e-10) {
        return Err(Error::SingularJacobian);
    }
    Ok(cross / length)
}
pub(super) fn parameter_step<T: FloatScalar>(
    surface: &dyn Surface<T>,
    uv: (T, T),
    tangent: XYZ<T>,
) -> Result<Vec<T>, Error> {
    n::solve(
        n::columns(&tangent_basis(surface, uv)?),
        &[tangent.x, tangent.y, tangent.z],
    )
}

/// 第四约束：内部步进截面，或确切的参数边界。边界残差按空间尺度计量。
#[derive(Clone, Copy)]
pub(super) enum Constraint<T: FloatScalar> {
    Plane { anchor: XYZ<T>, normal: XYZ<T> },
    Boundary { index: usize, value: T, scale: T },
}
impl<T: FloatScalar> Constraint<T> {
    fn residual(self, p: XYZ<T>, x: [T; 4]) -> T {
        match self {
            Self::Plane { anchor, normal } => (anchor - p).dot(normal),
            Self::Boundary {
                index,
                value,
                scale,
            } => (value - x[index]) * scale,
        }
    }
    fn row(self, du: XYZ<T>, dv: XYZ<T>) -> Vec<T> {
        match self {
            Self::Plane { normal, .. } => {
                vec![du.dot(normal), dv.dot(normal), T::zero(), T::zero()]
            }
            Self::Boundary { index, scale, .. } => {
                let mut row = vec![T::zero(); 4];
                row[index] = scale;
                row
            }
        }
    }
    fn pin(self, x: &mut [T; 4]) {
        if let Self::Boundary { index, value, .. } = self {
            x[index] = value;
        }
    }
}

pub(super) fn correct<T: FloatScalar>(
    a: &dyn Surface<T>,
    b: &dyn Surface<T>,
    mut x: [T; 4],
    ranges: [(T, T); 4],
    constraint: Constraint<T>,
    tolerance: T,
) -> Result<[T; 4], Error> {
    constraint.pin(&mut x);
    for _ in 0..32 {
        let [p, du, dv] = a.differential(x[0], x[1])?;
        let [q, bu, bv] = b.differential(x[2], x[3])?;
        let residual = q - p;
        let plane = constraint.residual(p, x);
        if !n::finite(plane) {
            return Err(Error::NonFinite);
        }
        let error = n::norm(residual)?.max(plane.abs());
        let minus = T::zero() - T::one();
        let cols = [du, dv, bu * minus, bv * minus];
        if cols.iter().any(|v| !n::vector(*v)) {
            return Err(Error::NonFinite);
        }
        let mut matrix = n::columns(&cols);
        matrix.push(constraint.row(du, dv));
        let delta = n::solve(matrix, &[residual.x, residual.y, residual.z, plane])?;
        // 即使种子零残差，也必须核对横截秩；相切/重合不能伪装成正则交线。
        if error <= tolerance {
            return Ok(x);
        }
        let mut factor = T::one();
        let mut accepted = None;
        for _ in 0..16 {
            let mut next = core::array::from_fn(|i| x[i] + delta[i] * factor);
            if next.iter().any(|v| !n::finite(*v)) {
                return Err(Error::NonFinite);
            }
            for i in 0..4 {
                next[i] = next[i].clamp(ranges[i].0, ranges[i].1);
            }
            constraint.pin(&mut next);
            let p = a.evaluate(next[0], next[1]);
            let q = b.evaluate(next[2], next[3]);
            let plane = constraint.residual(p, next);
            if !n::finite(plane) {
                return Err(Error::NonFinite);
            }
            if n::norm(q - p)?.max(plane.abs()) < error {
                accepted = Some(next);
                break;
            }
            factor = factor * T::from_f32(0.5);
        }
        x = accepted.ok_or(Error::NoConvergence)?;
    }
    Err(Error::NoConvergence)
}
