//! 同一不可变Frame/tol的批次准备；只有原一份展开式残差正文，不拥有Source证明。
use super::PlanarParameterRelationError;
use crate::plane_frame_relation::same_oriented_plane_support_f32;
use rcmg_core::XYZ;
use rcmg_scalar::Expansion64;

/// 原f32 Frame/tolerance的一次严格准备；借用期间Frame不可被调用方修改。
/// 方法不接收替换Frame/tolerance；所有点/线/参数仍逐条检查与认证。
/// 这不是Source、拓扑身份或跨Frame的证书，也不作为持久缓存。
#[derive(Debug)]
pub struct PreparedPlanarParameterRelationsF32<'a> {
    frame: &'a [XYZ<f32>; 3],
    tolerance: f32,
}
impl<'a> PreparedPlanarParameterRelationsF32<'a> {
    /// 按旧API相同顺序检查正有限长度预算与原严格非退化Frame。
    /// tolerance与Frame/point/line使用原调用者同一长度单位；不改写任何系数。
    pub fn new(
        frame: &'a [XYZ<f32>; 3],
        tolerance: f32,
    ) -> Result<Self, PlanarParameterRelationError> {
        validate(*frame, tolerance)?;
        Ok(Self { frame, tolerance })
    }
    /// 逐条原native点残差；长度单位与构造时Frame/tolerance一致。
    pub fn certify_point(
        &self,
        uv: [f32; 2],
        point: XYZ<f32>,
    ) -> Result<bool, PlanarParameterRelationError> {
        let frame = *self.frame;
        let tolerance = self.tolerance;
        if uv.into_iter().any(|x| !x.is_finite()) || !finite(point) {
            return Err(PlanarParameterRelationError::InvalidInput);
        }
        Ok(within(
            core::array::from_fn(|axis| {
                let [o, u, v] = frame.map(|p| component(p, axis));
                scalar(o)
                    .add(&scalar(u).mul(&scalar(uv[0])))
                    .add(&scalar(v).mul(&scalar(uv[1])))
                    .sub(&scalar(component(point, axis)))
            }),
            tolerance,
        ))
    }

    /// 逐条原UV关系的源长度残差；不按舍入后world相等放行。
    pub fn certify_parameters(
        &self,
        first: [f32; 2],
        second: [f32; 2],
    ) -> Result<bool, PlanarParameterRelationError> {
        let frame = *self.frame;
        let tolerance = self.tolerance;
        if first.into_iter().chain(second).any(|x| !x.is_finite()) {
            return Err(PlanarParameterRelationError::InvalidInput);
        }
        let du = Expansion64::difference(f64::from(first[0]), f64::from(second[0]));
        let dv = Expansion64::difference(f64::from(first[1]), f64::from(second[1]));
        Ok(within(
            core::array::from_fn(|axis| {
                scalar(component(frame[1], axis))
                    .mul(&du)
                    .add(&scalar(component(frame[2], axis)).mul(&dv))
            }),
            tolerance,
        ))
    }

    /// 整个原有向native区间的Line残差；每条输入仍查finite/非退化，不改参数域。
    pub fn certify_line(
        &self,
        uv: [[f32; 2]; 2],
        line: [XYZ<f32>; 2],
        range: [f32; 2],
    ) -> Result<bool, PlanarParameterRelationError> {
        let frame = *self.frame;
        let tolerance = self.tolerance;
        if uv
            .into_iter()
            .flatten()
            .chain(range)
            .any(|x| !x.is_finite())
            || line.into_iter().any(|p| !finite(p))
            || range[0] == range[1]
        {
            return Err(PlanarParameterRelationError::InvalidInput);
        }
        let coefficients: [(Expansion64, Expansion64); 3] = core::array::from_fn(|axis| {
            let [o, u, v] = frame.map(|p| component(p, axis));
            let a = component(line[0], axis);
            let b = component(line[1], axis);
            let origin = scalar(o)
                .add(&scalar(u).mul(&scalar(uv[0][0])))
                .add(&scalar(v).mul(&scalar(uv[0][1])))
                .sub(&scalar(a));
            let direction = scalar(u)
                .mul(&scalar(uv[1][0]))
                .add(&scalar(v).mul(&scalar(uv[1][1])))
                .sub(&Expansion64::difference(f64::from(b), f64::from(a)));
            (origin, direction)
        });
        Ok(range.into_iter().all(|t| {
            within(
                core::array::from_fn(|axis| {
                    coefficients[axis]
                        .0
                        .add(&coefficients[axis].1.mul(&scalar(t)))
                }),
                tolerance,
            )
        }))
    }
}

fn validate(frame: [XYZ<f32>; 3], tolerance: f32) -> Result<(), PlanarParameterRelationError> {
    if !tolerance.is_finite() || tolerance <= 0. {
        return Err(PlanarParameterRelationError::InvalidInput);
    }
    same_oriented_plane_support_f32(frame, frame).map_err(PlanarParameterRelationError::Frame)?;
    Ok(())
}
fn scalar(value: f32) -> Expansion64 {
    Expansion64::scalar(f64::from(value))
}
fn component(value: XYZ<f32>, axis: usize) -> f32 {
    [value.x, value.y, value.z][axis]
}
fn finite(p: XYZ<f32>) -> bool {
    [p.x, p.y, p.z].into_iter().all(f32::is_finite)
}
fn within(delta: [Expansion64; 3], tolerance: f32) -> bool {
    let squared = delta
        .into_iter()
        .fold(Expansion64::scalar(0.), |sum, value| {
            sum.add(&value.square())
        });
    squared.sub(&scalar(tolerance).square()).sign() <= 0
}
