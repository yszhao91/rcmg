//! 平面原生参数域唯一适配；复用既有Gram对偶基、共面证书与点投影正文。
use super::{PlanarPCurveError, cross, dot, ensure_on_plane, normalized, project, project_curve};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{CurveGeometry, ParametricCurve2D};

mod frame_map;
pub(crate) use frame_map::PlanarFrameMap;

/// 已验证的平面原生坐标架；非单位、斜交U/V保留原参数尺度，不被归一化替换。
#[derive(Debug, Clone, Copy)]
pub struct PlanarCoordinates {
    origin: XYZ<f32>,
    axes: [XYZ<f32>; 2],
    dual_u: XYZ<f32>,
    dual_v: XYZ<f32>,
    normal: XYZ<f32>,
    tolerance: f32,
}

impl PlanarCoordinates {
    /// 验证原生平面并缓存对偶基；不修改传入的支撑面或其参数域。
    pub fn try_new(plane: PlaneSurface<f32>, tolerance: f32) -> Result<Self, PlanarPCurveError> {
        Self::try_from_axes(plane.origin, plane.u_axis, plane.v_axis, tolerance)
    }

    /// 直接从既有数值向量构造，避免业务为DTO额外依赖曲面crate。
    /// 拒绝非有限、Gram退化、法向或对偶基不可表示的坐标架。
    pub fn try_from_axes(
        origin: XYZ<f32>,
        u: XYZ<f32>,
        v: XYZ<f32>,
        tolerance: f32,
    ) -> Result<Self, PlanarPCurveError> {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            return Err(PlanarPCurveError::InvalidTolerance);
        }
        if [origin, u, v].into_iter().any(|value| !finite(value)) {
            return Err(PlanarPCurveError::InvalidFrame);
        }
        // 从原project_planar_curve原样抽取Gram逆基；它才是native UV的唯一正文。
        let uu = dot(u, u);
        let uv = dot(u, v);
        let vv = dot(v, v);
        let determinant = uu * vv - uv * uv;
        if !determinant.is_finite() || determinant <= 0.0 {
            return Err(PlanarPCurveError::InvalidFrame);
        }
        let dual_u = (u * vv - v * uv) / determinant;
        let dual_v = (v * uu - u * uv) / determinant;
        if !finite(dual_u) || !finite(dual_v) {
            return Err(PlanarPCurveError::InvalidFrame);
        }
        Ok(Self {
            origin,
            axes: [u, v],
            dual_u,
            dual_v,
            // U/V只是参数轴，其叉积有面积量纲，不能与模型的长度容差比较。
            normal: normalized(cross(u, v), 0.0)?,
            tolerance,
        })
    }

    /// 以原共面误差证书投影三维点，离面/非有限/UV溢出均显式失败。
    pub fn project_point(&self, point: XYZ<f32>) -> Result<[f32; 2], PlanarPCurveError> {
        ensure_on_plane(&[point], self.origin, self.normal, self.tolerance)?;
        let uv = project(point, self.origin, self.dual_u, self.dual_v);
        if uv.into_iter().all(f32::is_finite) {
            Ok(uv)
        } else {
            Err(PlanarPCurveError::EdgeOffPlane)
        }
    }

    /// 按原生U×V方向返回单位法向；原U/V的缩放不改变长度单位。
    pub fn normal(&self) -> XYZ<f32> {
        self.normal
    }

    /// 将三维长度预算保守映射到原生UV距离；使用对偶基Frobenius范数上界。
    /// 容差换算不可表示时显式失败，业务不再以世界长度直接比较非单位UV。
    pub fn parameter_tolerance(&self) -> Result<f32, PlanarPCurveError> {
        let squared = [self.dual_u, self.dual_v]
            .into_iter()
            .flat_map(|value| [value.x, value.y, value.z])
            .map(|value| f64::from(value) * f64::from(value))
            .sum::<f64>();
        let tolerance = (f64::from(self.tolerance) * libm::sqrt(squared)) as f32;
        if tolerance.is_finite() && tolerance > 0.0 {
            Ok(tolerance)
        } else {
            Err(PlanarPCurveError::InvalidTolerance)
        }
    }

    pub(super) fn project_curve(
        &self,
        curve: &CurveGeometry,
        range: (f32, f32),
    ) -> Result<ParametricCurve2D, PlanarPCurveError> {
        project_curve(
            curve,
            range,
            self.origin,
            self.dual_u,
            self.dual_v,
            self.normal,
            self.tolerance,
        )
    }
}

fn finite(value: XYZ<f32>) -> bool {
    [value.x, value.y, value.z].into_iter().all(f32::is_finite)
}

#[cfg(test)]
mod tests;
