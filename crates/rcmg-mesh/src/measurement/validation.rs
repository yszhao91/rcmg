//! 入口只读验证和有界工作；身份始终是借用快照的原下标。
use super::{MeshMeasureError as Error, MeshMeasureOptions, MeshMeasureWorkError as Failure};
use rcmg_core::{FloatScalar, XYZ};

pub(super) struct Work<F> {
    pub call: F,
    used: usize,
    maximum: usize,
}
impl<F> Work<F> {
    pub fn new(call: F, maximum: usize) -> Self {
        Self {
            call,
            used: 0,
            maximum,
        }
    }
    pub fn tick<E>(&mut self) -> Result<(), Failure<E>>
    where
        F: FnMut() -> Result<(), E>,
    {
        if self.used == self.maximum {
            return Err(Failure::Measure(Error::WorkBudget));
        }
        self.used += 1;
        (self.call)().map_err(Failure::Work)
    }
}
pub(super) struct Frame {
    pub origin: XYZ<f64>,
    pub scale: f64,
}
pub(super) fn widen<T: Copy + Into<f64>>(p: XYZ<T>) -> XYZ<f64> {
    XYZ::new(p.x.into(), p.y.into(), p.z.into())
}
pub(super) fn finite(p: XYZ<f64>) -> bool {
    p.x.is_finite() && p.y.is_finite() && p.z.is_finite()
}
impl Frame {
    pub fn point<T: Copy + Into<f64>>(&self, p: XYZ<T>) -> Result<XYZ<f64>, Error> {
        let delta = widen(p) - self.origin;
        let result = delta / self.scale;
        if !finite(result)
            || [
                (delta.x, result.x),
                (delta.y, result.y),
                (delta.z, result.z),
            ]
            .iter()
            .any(|(d, r)| *d != 0.0 && *r == 0.0)
        {
            return Err(Error::NumericalRange);
        }
        Ok(result)
    }
}
pub(super) fn validate<T, F, E>(
    vertices: &[XYZ<T>],
    triangles: &[[usize; 3]],
    options: MeshMeasureOptions,
    work: &mut Work<F>,
) -> Result<Frame, Failure<E>>
where
    T: FloatScalar + Into<f64>,
    F: FnMut() -> Result<(), E>,
{
    let fail = Failure::Measure;
    if !options.volume_tolerance.is_finite() || options.volume_tolerance < 0.0 {
        return Err(fail(Error::InvalidOptions));
    }
    if vertices.len() > options.maximum_vertices || triangles.len() > options.maximum_triangles {
        return Err(fail(Error::InputBudget));
    }
    if vertices.is_empty() || triangles.is_empty() {
        return Err(fail(Error::Empty));
    }
    for (i, p) in vertices.iter().copied().enumerate() {
        work.tick()?;
        if !finite(widen(p)) {
            return Err(fail(Error::NonFiniteVertex(i)));
        }
    }
    let first = triangles[0][0];
    let origin = widen(*vertices.get(first).ok_or(fail(Error::InvalidTriangle(0)))?);
    let mut scale = 0.0_f64;
    for (i, triangle) in triangles.iter().enumerate() {
        work.tick()?;
        for &id in triangle {
            let delta = widen(*vertices.get(id).ok_or(fail(Error::InvalidTriangle(i)))?) - origin;
            if !finite(delta) {
                return Err(fail(Error::NumericalRange));
            }
            scale = scale
                .max(delta.x.abs())
                .max(delta.y.abs())
                .max(delta.z.abs());
        }
    }
    if scale == 0.0 {
        return Err(fail(Error::DegenerateSurface));
    }
    Ok(Frame { origin, scale })
}
pub(super) fn rescale(mut value: f64, scale: f64, power: usize) -> Result<f64, Error> {
    let nonzero = value != 0.0;
    for _ in 0..power {
        value *= scale;
    }
    if !value.is_finite() || (nonzero && value == 0.0) {
        Err(Error::NumericalRange)
    } else {
        Ok(value)
    }
}
