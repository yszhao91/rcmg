//! 无限平面的解析求交唯一实现；不包含有限面的裁剪或材料域语义。
use crate::{Plane, Ray, primitives::Line3};
use rcmg_core::{FloatScalar, XYZ};

/// 无限支撑平面的交集；重合平面是二维交集，不是空集或一条直线。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlanePlaneRelation<T: FloatScalar = f32> {
    /// 唯一无限直线。
    Line(Line3<T>),
    /// 按请求的角度阈值平行，且间距超过距离容差。
    Parallel,
    /// 按请求角度阈值平行，且间距在距离容差内。
    Coincident,
}

/// 平面求交失败；错误不能与平行或重合混淆。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanePlaneError {
    /// 距离容差须有限非负；正弦角度阈值须位于 `[0,1]`。
    InvalidTolerance,
    /// 输入包含非有限系数。
    NonFiniteGeometry,
    /// 法向量为零，不能定义平面。
    DegenerateNormal,
    /// 当前标量数值范围无法保留支撑系数，或不能有限表达交线中间值/结果。
    NonFiniteResult,
}

/// 旧便捷入口，返回无限交线的点和单位方向；保留平行/重合返回None。
/// 无效输入也返回None，需要失败分类时使用 [`plane_plane_checked`]。
pub fn plane_plane(first: &Plane, second: &Plane) -> Option<(XYZ<f32>, XYZ<f32>)> {
    match plane_plane_checked(first, second, 1e-6, 1e-5) {
        Ok(PlanePlaneRelation::Line(line)) => Some((line.origin, line.direction)),
        _ => None,
    }
}

/// 两个无限平面的解析关系，复用 `Plane<T>` 与 `Line3<T>` 数据合同。
///
/// `distance_tolerance` 与原点坐标同长度单位，仅用于近共面分类；
/// `angular_sine_tolerance` 无量纲，控制单位法向叉积的平行阈值，0表示不主动
/// 合并近乎平行的支撑。原点不必是离世界零点最近的点；法向允许非单位长度。
/// 若归一化下溢丢失非零法向分量，显式返回数值范围错误，不能伪报平行/重合。
/// 有限面边界、孔洞、裁剪及精确二进制支撑证书由各自Owner处理。
pub fn plane_plane_checked<T: FloatScalar>(
    first: &Plane<T>,
    second: &Plane<T>,
    distance_tolerance: T,
    angular_sine_tolerance: T,
) -> Result<PlanePlaneRelation<T>, PlanePlaneError> {
    validate_tolerances(distance_tolerance, angular_sine_tolerance)?;
    if ![first.origin, second.origin, first.normal, second.normal]
        .into_iter()
        .all(finite_vector)
    {
        return Err(PlanePlaneError::NonFiniteGeometry);
    }
    // 在归一化之后投影origin，防止原法向尺度先污染平面常数。
    let a = prepare_normal(first.normal)?.0;
    let b = prepare_normal(second.normal)?.0;
    let offsets = [a.dot(first.origin), b.dot(second.origin)];
    solve_planes(a, b, offsets, distance_tolerance, angular_sine_tolerance)
}

/// 由原隐式系数 n·x=d 求两张无限平面的交集。
/// 法向和offset可同时缩放；offset是权威方程常数，不从其它参考原点重算。
/// 距离与角度阈值含义与 plane_plane_checked 一致，仍由同一个解析核求解。
pub fn plane_plane_equations_checked<T: FloatScalar>(
    first: (XYZ<T>, T),
    second: (XYZ<T>, T),
    distance_tolerance: T,
    angular_sine_tolerance: T,
) -> Result<PlanePlaneRelation<T>, PlanePlaneError> {
    validate_tolerances(distance_tolerance, angular_sine_tolerance)?;
    if ![first.1, second.1].into_iter().all(finite) {
        return Err(PlanePlaneError::NonFiniteGeometry);
    }
    let (a, scale_a, length_a) = prepare_normal(first.0)?;
    let (b, scale_b, length_b) = prepare_normal(second.0)?;
    let offsets = [
        normalize_offset(first.1, scale_a, length_a),
        normalize_offset(second.1, scale_b, length_b),
    ];
    if [first.1, second.1]
        .into_iter()
        .zip(offsets)
        .any(|(original, normalized)| original != T::zero() && normalized == T::zero())
    {
        // 隐式常数也属于支撑身份，不能下溢后把两张不同平面当成同一张。
        return Err(PlanePlaneError::NonFiniteResult);
    }
    solve_planes(a, b, offsets, distance_tolerance, angular_sine_tolerance)
}

fn solve_planes<T: FloatScalar>(
    a: XYZ<T>,
    b: XYZ<T>,
    offsets: [T; 2],
    distance_tolerance: T,
    angular_sine_tolerance: T,
) -> Result<PlanePlaneRelation<T>, PlanePlaneError> {
    if !offsets.into_iter().all(finite) {
        return Err(PlanePlaneError::NonFiniteResult);
    }
    let cross = a.cross(b);
    let scale = cross.x.abs().max(cross.y.abs()).max(cross.z.abs());
    let sine = if scale == T::zero() {
        T::zero()
    } else {
        (cross / scale).length() * scale
    };
    if sine <= angular_sine_tolerance {
        let separation = if a.dot(b) < T::zero() {
            (offsets[0] + offsets[1]).abs()
        } else {
            (offsets[0] - offsets[1]).abs()
        };
        return Ok(if separation <= distance_tolerance {
            PlanePlaneRelation::Coincident
        } else {
            PlanePlaneRelation::Parallel
        });
    }
    let direction = (cross / scale).normalize();
    // 沿最大叉积分量固定一坐标为0，其余两坐标直接用解析二阶行列式。
    // 这是平面闭式几何公式，不新增通用线性求解器。
    let (i, j) = if cross.x.abs() >= cross.y.abs() && cross.x.abs() >= cross.z.abs() {
        (1, 2)
    } else if cross.y.abs() >= cross.z.abs() {
        (2, 0)
    } else {
        (0, 1)
    };
    let av = [a.x, a.y, a.z];
    let bv = [b.x, b.y, b.z];
    let denominator = av[i] * bv[j] - av[j] * bv[i];
    let mut point = [T::zero(); 3];
    point[i] = (offsets[0] * bv[j] - offsets[1] * av[j]) / denominator;
    point[j] = (av[i] * offsets[1] - bv[i] * offsets[0]) / denominator;
    let origin = XYZ::new(point[0], point[1], point[2]);
    if !finite_vector(origin) || !finite_vector(direction) {
        return Err(PlanePlaneError::NonFiniteResult);
    }
    Ok(PlanePlaneRelation::Line(Line3 { origin, direction }))
}

fn validate_tolerances<T: FloatScalar>(distance: T, angular: T) -> Result<(), PlanePlaneError> {
    if !finite(distance)
        || distance < T::zero()
        || !finite(angular)
        || angular < T::zero()
        || angular > T::one()
    {
        Err(PlanePlaneError::InvalidTolerance)
    } else {
        Ok(())
    }
}

fn prepare_normal<T: FloatScalar>(normal: XYZ<T>) -> Result<(XYZ<T>, T, T), PlanePlaneError> {
    if !finite_vector(normal) {
        return Err(PlanePlaneError::NonFiniteGeometry);
    }
    let scale = normal.x.abs().max(normal.y.abs()).max(normal.z.abs());
    if scale == T::zero() {
        return Err(PlanePlaneError::DegenerateNormal);
    }
    let scaled = normal / scale;
    let length = scaled.length();
    let unit = scaled / length;
    // 有限输入也可能因分量动态范围过大下溢；丢失分量会改变平面方程，
    // 特别是角度阈值为0时会把真实交线伪装为共面，必须显式拒绝。
    if [normal.x, normal.y, normal.z]
        .into_iter()
        .zip([unit.x, unit.y, unit.z])
        .any(|(original, normalized)| original != T::zero() && normalized == T::zero())
    {
        return Err(PlanePlaneError::NonFiniteResult);
    }
    Ok((unit, scale, length))
}

fn normalize_offset<T: FloatScalar>(offset: T, scale: T, length: T) -> T {
    // 优先消掉原法向尺度，保留同为极小数的offset/scale；仅中间溢出时
    // 先除[1,sqrt(3)]的长度，避免有限最终常数被错误拒绝。
    let scaled = offset / scale;
    if finite(scaled) {
        scaled / length
    } else {
        (offset / length) / scale
    }
}

fn finite<T: FloatScalar>(value: T) -> bool {
    value.abs() < T::one() / T::zero()
}
fn finite_vector<T: FloatScalar>(value: XYZ<T>) -> bool {
    [value.x, value.y, value.z].into_iter().all(finite)
}

/// 射线与平面相交测试
///
/// 返回相交点的 t 值（如果相交）
pub fn ray_plane(ray: &Ray, plane: &Plane) -> Option<f32> {
    let denom = ray.direction.dot(plane.normal);

    // 射线平行于平面
    if denom.abs() < 1e-6 {
        return None;
    }

    let t = (plane.origin - ray.origin).dot(plane.normal) / denom;

    // 射线背向平面
    if t < 0.0 {
        return None;
    }

    Some(t)
}

/// 线段与平面相交测试
///
/// 返回相交点的 t 值 [0, 1]（如果相交）
pub fn segment_plane(start: XYZ<f32>, end: XYZ<f32>, plane: &Plane) -> Option<f32> {
    let direction = end - start;
    let denom = direction.dot(plane.normal);

    if denom.abs() < 1e-8 {
        return None;
    }

    let t = (plane.origin - start).dot(plane.normal) / denom;

    if (0.0..=1.0).contains(&t) {
        Some(t)
    } else {
        None
    }
}
