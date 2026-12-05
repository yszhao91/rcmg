//! 原生Frame之间的有限仿射构造；复用既有缓存对偶基，不投影旧World顶点猜身份。
use super::{PlanarCoordinates, PlanarPCurveError};
use rcmg_surface::PlaneSurface;
use rcmg_topo::ParametricCurve2D;

/// 已通过严格同支撑谓词的native UV到目标UV映射；仍须对每条真实trim认证误差。
#[derive(Debug, Clone, Copy)]
pub(crate) struct PlanarFrameMap {
    offset: [f32; 2],
    axes: [[f32; 2]; 2],
}
impl PlanarCoordinates {
    /// 只转换原Frame系数；精确支撑资格与有限构造分开，不扩大源长度容差。
    pub(crate) fn frame_map(
        &self,
        source: PlaneSurface<f32>,
    ) -> Result<PlanarFrameMap, PlanarPCurveError> {
        use rcmg_geometry::plane_frame_relation::same_oriented_plane_support_f32 as relation;
        let target = [self.origin, self.axes[0], self.axes[1]];
        let other = [source.origin, source.u_axis, source.v_axis];
        let same = relation(target, other).map_err(|_| PlanarPCurveError::InvalidFrame)?;
        let reversed = relation(target, [other[0], other[1], -other[2]])
            .map_err(|_| PlanarPCurveError::InvalidFrame)?;
        if !same && !reversed {
            return Err(PlanarPCurveError::EdgeOffPlane);
        }
        if target == other {
            return Ok(PlanarFrameMap {
                offset: [0., 0.],
                axes: [[1., 0.], [0., 1.]],
            });
        }
        let project_vector = |v: [f64; 3]| {
            [self.dual_u, self.dual_v].map(|dual| {
                // 原f32系数先升格做有限construction，避免两个有限Frame原点相减先溢出。
                // 这里不重算Gram逆，也不冒充精确反求；整trim仍按原证书审核。
                (f64::from(dual.x) * v[0] + f64::from(dual.y) * v[1] + f64::from(dual.z) * v[2])
                    as f32
            })
        };
        let xyz = |p: rcmg_core::XYZ<f32>| [f64::from(p.x), f64::from(p.y), f64::from(p.z)];
        let source_origin = xyz(source.origin);
        let target_origin = xyz(self.origin);
        let offset = project_vector(core::array::from_fn(|at| {
            source_origin[at] - target_origin[at]
        }));
        let axes = [source.u_axis, source.v_axis].map(|axis| project_vector(xyz(axis)));
        if offset
            .into_iter()
            .chain(axes.into_iter().flatten())
            .any(|x| !x.is_finite())
        {
            return Err(PlanarPCurveError::InvalidFrame);
        }
        Ok(PlanarFrameMap { offset, axes })
    }
}
impl PlanarFrameMap {
    /// 映射真实原生UV；调用者保同一VertexId，不能据此聚类不同顶点。
    pub(crate) fn point(&self, uv: [f32; 2]) -> Result<[f32; 2], PlanarPCurveError> {
        self.apply(uv, self.offset)
    }
    /// 仿射只改变二维表示，完整保留Edge一维参数t/trim。
    pub(crate) fn curve(
        &self,
        curve: &ParametricCurve2D,
    ) -> Result<ParametricCurve2D, PlanarPCurveError> {
        let v = |axis: [f32; 2], z| rcmg_core::XYZ::new(f64::from(axis[0]), f64::from(axis[1]), z);
        let map = rcmg_core::Mat3::from_cols(
            v(self.axes[0], 0.0),
            v(self.axes[1], 0.0),
            v(self.offset, 1.0),
        );
        curve
            .spatial_affine_transformed(map)
            .map_err(|_| PlanarPCurveError::InvalidFrame)
    }
    fn apply(&self, uv: [f32; 2], offset: [f32; 2]) -> Result<[f32; 2], PlanarPCurveError> {
        if self.axes == [[1., 0.], [0., 1.]]
            && offset == [0.; 2]
            && uv.into_iter().all(f32::is_finite)
        {
            return Ok(uv); // identity保原位值，包含作者声明中的±0。
        }
        let value = core::array::from_fn(|at| {
            (f64::from(offset[at])
                + f64::from(self.axes[0][at]) * f64::from(uv[0])
                + f64::from(self.axes[1][at]) * f64::from(uv[1])) as f32
        });
        if value.into_iter().all(f32::is_finite) {
            Ok(value)
        } else {
            Err(PlanarPCurveError::EdgeOffPlane)
        }
    }
}
