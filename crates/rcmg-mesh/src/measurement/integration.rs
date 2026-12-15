//! 共享积分驱动；局部坐标和统一尺度避免世界平移直接污染矩积分。
use super::moments::Moments;
use super::validation::{Frame, Work, finite, rescale};
use super::{
    BoundaryMassProperties, MeshMeasureError as Error, MeshMeasureOptions,
    MeshMeasureWorkError as Failure, SurfaceProperties,
};
use core::convert::Infallible;
use rcmg_core::{FloatScalar, Mat3, XYZ};

pub(super) fn unwrap_infallible<T>(result: Result<T, Failure<Infallible>>) -> Result<T, Error> {
    result.map_err(|e| match e {
        Failure::Measure(e) => e,
        Failure::Work(e) => match e {},
    })
}
/// 面片面积及面积加权质心；允许开放网格，零面积项贡献零。
pub fn measure_triangle_surface<T: FloatScalar + Into<f64>>(
    vertices: &[XYZ<T>],
    triangles: &[[usize; 3]],
    options: MeshMeasureOptions,
) -> Result<SurfaceProperties, Error> {
    unwrap_infallible(measure_triangle_surface_with_work(
        vertices,
        triangles,
        options,
        || Ok(()),
    ))
}
/// 同一表面积入口，逐工作单元传播调用方取消/错误。
pub fn measure_triangle_surface_with_work<T, F, E>(
    vertices: &[XYZ<T>],
    triangles: &[[usize; 3]],
    options: MeshMeasureOptions,
    work: F,
) -> Result<SurfaceProperties, Failure<E>>
where
    T: FloatScalar + Into<f64>,
    F: FnMut() -> Result<(), E>,
{
    let (frame, moments) = accumulate(vertices, triangles, options, false, work)?;
    finish_surface(&frame, &moments, triangles.len()).map_err(Failure::Measure)
}
/// 对调用方已认证的闭合有向三角边界积分；不认证闭合/无自交，不自动焊接。
/// f32 输入提升到 f64；空腔须反向，整体反向保留 signed volume 并统一正质量。
pub fn integrate_triangle_boundary<T: FloatScalar + Into<f64>>(
    vertices: &[XYZ<T>],
    triangles: &[[usize; 3]],
    options: MeshMeasureOptions,
) -> Result<BoundaryMassProperties, Error> {
    unwrap_infallible(integrate_triangle_boundary_with_work(
        vertices,
        triangles,
        options,
        || Ok(()),
    ))
}
/// 与便捷入口同一积分正文，回调拒绝时不返回部分质量属性。
pub fn integrate_triangle_boundary_with_work<T, F, E>(
    vertices: &[XYZ<T>],
    triangles: &[[usize; 3]],
    options: MeshMeasureOptions,
    work: F,
) -> Result<BoundaryMassProperties, Failure<E>>
where
    T: FloatScalar + Into<f64>,
    F: FnMut() -> Result<(), E>,
{
    let (frame, moments) = accumulate(vertices, triangles, options, true, work)?;
    finish_volume(&frame, &moments, triangles.len(), options.volume_tolerance)
        .map_err(Failure::Measure)
}
fn accumulate<T, F, E>(
    vertices: &[XYZ<T>],
    triangles: &[[usize; 3]],
    options: MeshMeasureOptions,
    volume: bool,
    work: F,
) -> Result<(Frame, Moments), Failure<E>>
where
    T: FloatScalar + Into<f64>,
    F: FnMut() -> Result<(), E>,
{
    let mut work = Work::new(work, options.maximum_work);
    let frame = super::validation::validate(vertices, triangles, options, &mut work)?;
    let mut moments = Moments::default();
    for triangle in triangles {
        work.tick()?;
        let points = triangle.map(|i| frame.point(vertices[i]));
        let [a, b, c] = points;
        moments.add(
            [
                a.map_err(Failure::Measure)?,
                b.map_err(Failure::Measure)?,
                c.map_err(Failure::Measure)?,
            ],
            volume,
        );
    }
    Ok((frame, moments))
}
fn finish_surface(frame: &Frame, m: &Moments, count: usize) -> Result<SurfaceProperties, Error> {
    let area = m.area.total();
    if !area.is_finite() {
        return Err(Error::NumericalRange);
    }
    if area == 0.0 {
        return Err(Error::DegenerateSurface);
    }
    let p = m.surface_first.map(|x| x.total() / area * frame.scale);
    let centroid = frame.origin + XYZ::new(p[0], p[1], p[2]);
    if !finite(centroid) {
        return Err(Error::NumericalRange);
    }
    Ok(SurfaceProperties {
        area: rescale(area, frame.scale, 2)?,
        centroid,
        triangle_count: count,
    })
}
fn finish_volume(
    frame: &Frame,
    m: &Moments,
    count: usize,
    tolerance: f64,
) -> Result<BoundaryMassProperties, Error> {
    let surface = finish_surface(frame, m, count)?;
    let signed = m.volume.total();
    if !signed.is_finite() {
        return Err(Error::NumericalRange);
    }
    let signed_world = rescale(signed, frame.scale, 3)?;
    if signed_world.abs() <= tolerance {
        return Err(Error::DegenerateVolume);
    }
    let sign = if signed < 0.0 { -1.0 } else { 1.0 };
    let local = m.first.map(|x| x.total() / signed);
    let centroid = frame.origin + XYZ::new(local[0], local[1], local[2]) * frame.scale;
    let q = m.square.map(|x| x.total() * sign);
    let p = m.product.map(|x| x.total() * sign);
    let mut tensor = [
        q[1] + q[2],
        -p[0],
        -p[1],
        -p[0],
        q[0] + q[2],
        -p[2],
        -p[1],
        -p[2],
        q[0] + q[1],
    ];
    let shift = parallel_axis(signed.abs(), XYZ::new(local[0], local[1], local[2]));
    for i in 0..9 {
        tensor[i] = rescale(tensor[i] - shift[i], frame.scale, 5)?;
    }
    let volume = signed_world.abs();
    let world_shift = parallel_axis(volume, centroid);
    let world = core::array::from_fn(|i| tensor[i] + world_shift[i]);
    if !finite(centroid) || !world.iter().all(|x| x.is_finite()) {
        return Err(Error::NumericalRange);
    }
    Ok(BoundaryMassProperties {
        boundary_signed_volume: signed_world,
        volume,
        surface_area: surface.area,
        centroid,
        inertia_about_origin: matrix(world),
        inertia_about_centroid: matrix(tensor),
        triangle_count: count,
    })
}
fn matrix(m: [f64; 9]) -> Mat3<f64> {
    Mat3::from_cols(
        XYZ::new(m[0], m[3], m[6]),
        XYZ::new(m[1], m[4], m[7]),
        XYZ::new(m[2], m[5], m[8]),
    )
}
fn parallel_axis(mass: f64, p: XYZ<f64>) -> [f64; 9] {
    let a = [p.x, p.y, p.z];
    core::array::from_fn(|i| {
        let (r, c) = (i / 3, i % 3);
        if r == c {
            let j = (r + 1) % 3;
            let k = (r + 2) % 3;
            mass * a[j] * a[j] + mass * a[k] * a[k]
        } else {
            -mass * a[r] * a[c]
        }
    })
}
