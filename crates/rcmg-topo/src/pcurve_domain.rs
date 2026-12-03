//! 基于面边 p-curve 的参数面域构造与点分类。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

use crate::{BRepTopology, EdgeOrientation, FaceId, PCurveError, ParametricCurve2D};

mod tessellation;
use tessellation::{resolved_options, tessellate_loop};

mod boundary_roles;
pub use boundary_roles::connected_parameter_outer_boundary;
mod classifier;
use classifier::ParameterLoopClassifier;
mod prepared_loop;
pub use prepared_loop::PreparedParameterLoop;

mod f32_boundary;
mod interior_overlap;
pub use f32_boundary::ParameterF32BoundaryOverlapError;
mod interior_point;
pub use interior_overlap::ParameterInteriorOverlapError;

mod loop_area;
mod loop_geometry;
use loop_geometry::{
    distance, parameter_extent, point_segment_distance, point_segment_distance_squared,
    segment_intersection_parameter, signed_area,
};

mod surface_period;
pub use surface_period::surface_u_period;

#[cfg(test)]
mod tests;

/// 一条按面环方向遍历的参数曲线段。
#[derive(Debug, Clone, PartialEq)]
pub struct OrientedPCurveSegment {
    /// 二维参数曲线。
    pub curve: ParametricCurve2D,
    /// 三维边规范方向的原生参数范围。
    pub parameter_range: (f32, f32),
    /// 面环是否反向使用该边。
    pub reversed: bool,
}

/// 一个由精确 p-curve 构成的参数环。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactParameterLoop {
    /// 按环顺序排列的曲线段。
    pub segments: Vec<OrientedPCurveSegment>,
}

impl ExactParameterLoop {
    /// 按指定误差预算离散该闭合参数环，不重复末尾首点。
    pub fn tessellate(
        &self,
        options: PCurveDomainOptions,
    ) -> Result<Vec<[f32; 2]>, PCurveDomainError> {
        options.validate()?;
        tessellate_loop(self, options, 0.0)
    }

    /// 在 U 周期参数域中展开接缝并离散闭合环。
    pub fn tessellate_periodic(
        &self,
        options: PCurveDomainOptions,
        u_period: f32,
    ) -> Result<Vec<[f32; 2]>, PCurveDomainError> {
        options.validate()?;
        if !u_period.is_finite() || u_period <= 0.0 {
            return self.tessellate(options);
        }
        tessellate_loop(self, options, u_period)
    }
}

/// 一个面的完整参数域。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactParameterFaceDomain {
    /// 外边界环。
    pub outer: ExactParameterLoop,
    /// 孔洞边界环。
    pub holes: Vec<ExactParameterLoop>,
}

impl ExactParameterFaceDomain {
    /// 从 B-Rep 面的全部 p-curve 关联构造参数面域。
    pub fn from_topology(
        topology: &BRepTopology,
        face_id: FaceId,
    ) -> Result<Self, PCurveDomainError> {
        let face = topology
            .faces
            .get(face_id.0)
            .ok_or(PCurveDomainError::InvalidTopology)?;
        let outer = collect_loop(topology, face_id, face.outer_loop)?;
        let holes = face
            .inner_loops
            .iter()
            .map(|loop_id| collect_loop(topology, face_id, *loop_id))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { outer, holes })
    }

    /// 按指定误差预算生成可重复使用的参数域分类器。
    pub fn tessellate(
        &self,
        options: PCurveDomainOptions,
    ) -> Result<TessellatedParameterFace, PCurveDomainError> {
        options.validate()?;
        let mut options = resolved_options(&self.outer, options);
        for hole in &self.holes {
            options = resolved_options(hole, options);
        }
        let outer = tessellate_loop(&self.outer, options, 0.0)?;
        let holes = self
            .holes
            .iter()
            .map(|loop_item| tessellate_loop(loop_item, options, 0.0))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(TessellatedParameterFace::new(
            outer,
            holes,
            options.tolerance,
        ))
    }

    /// 按 U 周期语义展开全部接缝并生成可复用参数域分类器。
    pub fn tessellate_periodic(
        &self,
        options: PCurveDomainOptions,
        u_period: f32,
    ) -> Result<TessellatedParameterFace, PCurveDomainError> {
        if !u_period.is_finite() || u_period <= 0.0 {
            return self.tessellate(options);
        }
        options.validate()?;
        let mut options = resolved_options(&self.outer, options);
        for hole in &self.holes {
            options = resolved_options(hole, options);
        }
        let outer = tessellate_loop(&self.outer, options, u_period)?;
        let holes = self
            .holes
            .iter()
            .map(|loop_item| tessellate_loop(loop_item, options, u_period))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(TessellatedParameterFace::new(
            outer,
            holes,
            options.tolerance,
        ))
    }
}

/// 参数曲线自适应细分选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PCurveDomainOptions {
    /// 参数平面中的目标弦偏差；低于 f32 坐标分辨率时使用可表示精度下限。
    pub tolerance: f32,
    /// 单段最大递归深度。
    pub max_depth: u8,
}

impl PCurveDomainOptions {
    fn validate(self) -> Result<(), PCurveDomainError> {
        if !self.tolerance.is_finite() || self.tolerance <= 0.0 {
            return Err(PCurveDomainError::InvalidTolerance);
        }
        if self.max_depth == 0 {
            return Err(PCurveDomainError::InvalidDepth);
        }
        Ok(())
    }
}

impl Default for PCurveDomainOptions {
    fn default() -> Self {
        Self {
            tolerance: 1.0e-6,
            max_depth: 20,
        }
    }
}

/// 参数点相对于面域的位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterFaceLocation {
    /// 位于面域内部。
    Inside,
    /// 位于面域外部或孔洞内部。
    Outside,
    /// 位于外环或孔环的容差带内。
    Boundary,
}

/// 已按误差预算离散、可高频分类的参数面域。
#[derive(Debug, Clone)]
pub struct TessellatedParameterFace {
    outer: Vec<[f32; 2]>,
    holes: Vec<Vec<[f32; 2]>>,
    tolerance: f32,
    outer_classifier: ParameterLoopClassifier,
    hole_classifiers: Vec<ParameterLoopClassifier>,
}

impl TessellatedParameterFace {
    fn new(outer: Vec<[f32; 2]>, holes: Vec<Vec<[f32; 2]>>, tolerance: f32) -> Self {
        let outer_classifier = ParameterLoopClassifier::build(&outer, tolerance);
        let hole_classifiers = holes
            .iter()
            .map(|hole| ParameterLoopClassifier::build(hole, tolerance))
            .collect();
        Self {
            outer,
            holes,
            tolerance,
            outer_classifier,
            hole_classifiers,
        }
    }

    /// 返回外环参数域折线。
    pub fn outer_points(&self) -> &[[f32; 2]] {
        &self.outer
    }

    /// 迭代返回全部孔环参数域折线。
    pub fn hole_points(&self) -> impl Iterator<Item = &[[f32; 2]]> {
        self.holes.iter().map(Vec::as_slice)
    }

    /// 遍历外环和全部孔环的参数边界采样点。
    pub fn boundary_samples(&self) -> impl Iterator<Item = [f32; 2]> + '_ {
        self.outer
            .iter()
            .chain(self.holes.iter().flat_map(|hole| hole.iter()))
            .copied()
    }

    /// 分类一个参数点。
    pub fn classify(&self, point: [f32; 2]) -> ParameterFaceLocation {
        self.classify_with_tolerance(point, self.tolerance)
    }

    fn classify_with_tolerance(&self, point: [f32; 2], tolerance: f32) -> ParameterFaceLocation {
        match self
            .outer_classifier
            .classify(point, &self.outer, tolerance)
        {
            ParameterFaceLocation::Outside => return ParameterFaceLocation::Outside,
            ParameterFaceLocation::Boundary => return ParameterFaceLocation::Boundary,
            ParameterFaceLocation::Inside => {}
        }
        for (hole, classifier) in self.holes.iter().zip(&self.hole_classifiers) {
            match classifier.classify(point, hole, tolerance) {
                ParameterFaceLocation::Inside => return ParameterFaceLocation::Outside,
                ParameterFaceLocation::Boundary => return ParameterFaceLocation::Boundary,
                ParameterFaceLocation::Outside => {}
            }
        }
        ParameterFaceLocation::Inside
    }

    /// 对 U 周期曲面分类参数点，并自动移动到最接近外环的周期副本。
    pub fn classify_periodic(&self, mut point: [f32; 2], u_period: f32) -> ParameterFaceLocation {
        if u_period.is_finite() && u_period > 0.0 {
            let center =
                self.outer.iter().map(|value| value[0]).sum::<f32>() / self.outer.len() as f32;
            point[0] += ((center - point[0]) / u_period).round() * u_period;
        }
        self.classify(point)
    }

    /// 返回参数线段穿过外环或孔环边界时在线段上的归一化参数。
    pub fn segment_crossings(&self, start: [f32; 2], mut end: [f32; 2], u_period: f32) -> Vec<f32> {
        if u_period.is_finite() && u_period > 0.0 {
            end[0] += ((start[0] - end[0]) / u_period).round() * u_period;
        }
        let center_u = (start[0] + end[0]) * 0.5;
        let mut result: Vec<f32> = Vec::new();
        for (boundary, classifier) in core::iter::once(&self.outer)
            .chain(self.holes.iter())
            .zip(core::iter::once(&self.outer_classifier).chain(self.hole_classifiers.iter()))
        {
            let candidates = classifier.segment_candidates(start, end);
            let edge_indices = if classifier.is_indexed() {
                candidates
            } else {
                (0..boundary.len()).collect()
            };
            for index in edge_indices {
                let mut first = boundary[index];
                let mut second = boundary[(index + 1) % boundary.len()];
                if u_period.is_finite() && u_period > 0.0 {
                    first[0] += ((center_u - first[0]) / u_period).round() * u_period;
                    second[0] += ((first[0] - second[0]) / u_period).round() * u_period;
                }
                if let Some(parameter) =
                    segment_intersection_parameter(start, end, first, second, self.tolerance)
                    && result
                        .iter()
                        .all(|value| (*value - parameter).abs() > self.tolerance)
                {
                    result.push(parameter);
                }
            }
        }
        result.sort_by(f32::total_cmp);
        result
    }

    /// 寻找一个严格位于面域内部且避开孔洞的参数点。
    pub fn interior_point(&self) -> Option<[f32; 2]> {
        interior_point::find(self)
    }
}

impl PartialEq for TessellatedParameterFace {
    fn eq(&self, other: &Self) -> bool {
        self.outer == other.outer && self.holes == other.holes && self.tolerance == other.tolerance
    }
}

/// 参数面域构造或细分错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PCurveDomainError {
    /// 面、环或边引用失效。
    InvalidTopology,
    /// 面环缺少对应 p-curve。
    MissingPCurve,
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 最大递归深度为零。
    InvalidDepth,
    /// p-curve 求值失败。
    Curve {
        /// 失败参数的 IEEE 754 位模式。
        parameter_bits: u32,
        /// 有限原生定义域的 IEEE 754 位模式。
        native_range_bits: Option<[u32; 2]>,
        /// 底层求值错误。
        error: PCurveError,
    },
    /// 环端点不能在容差内闭合。
    OpenLoop {
        /// 超差接缝；`0` 表示第一、第二段之间，末值表示尾段到首段。
        junction: usize,
        /// 接缝前一段终点的 IEEE 754 位级快照。
        previous_end_bits: Option<[u32; 2]>,
        /// 接缝后一段起点的 IEEE 754 位级快照。
        next_start_bits: Option<[u32; 2]>,
        /// 实际参数距离的 `f32` 位模式。
        gap_bits: u32,
        /// 允许参数距离的 `f32` 位模式。
        tolerance_bits: u32,
    },
    /// 达到递归深度后仍不满足弦偏差。
    SubdivisionLimit,
}

impl fmt::Display for PCurveDomainError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidTopology => "参数面域拓扑引用失效",
            Self::MissingPCurve => "参数面域缺少边出现位置对应的 p-curve",
            Self::InvalidTolerance => "参数面域容差必须是有限正数",
            Self::InvalidDepth => "参数面域细分深度必须大于零",
            Self::Curve {
                parameter_bits,
                native_range_bits,
                error,
            } => {
                return write!(
                    formatter,
                    "参数曲线求值失败: parameter={}, native_range={:?}, {error}",
                    f32::from_bits(*parameter_bits),
                    native_range_bits.map(|range| range.map(f32::from_bits)),
                );
            }
            Self::OpenLoop {
                junction,
                previous_end_bits,
                next_start_bits,
                gap_bits,
                tolerance_bits,
            } => {
                return write!(
                    formatter,
                    "参数曲线环在接缝 {junction} 不能闭合: 前段终点={:?}, 后段起点={:?}, 间隙={}, 允许={}",
                    previous_end_bits.map(|value| value.map(f32::from_bits)),
                    next_start_bits.map(|value| value.map(f32::from_bits)),
                    f32::from_bits(*gap_bits),
                    f32::from_bits(*tolerance_bits)
                );
            }
            Self::SubdivisionLimit => "参数曲线达到细分深度后仍超过误差预算",
        };
        formatter.write_str(message)
    }
}

fn collect_loop(
    topology: &BRepTopology,
    face_id: FaceId,
    loop_id: crate::LoopId,
) -> Result<ExactParameterLoop, PCurveDomainError> {
    let loop_item = topology
        .loops
        .get(loop_id.0)
        .ok_or(PCurveDomainError::InvalidTopology)?;
    let segments = loop_item
        .edges
        .iter()
        .enumerate()
        .map(|(edge_index, occurrence)| {
            let pcurve = topology
                .pcurve(face_id, loop_id, edge_index)
                .ok_or(PCurveDomainError::MissingPCurve)?;
            Ok(OrientedPCurveSegment {
                curve: pcurve.curve.clone(),
                parameter_range: pcurve.parameter_range,
                reversed: occurrence.orientation == EdgeOrientation::Reversed,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if segments.is_empty() {
        return Err(PCurveDomainError::InvalidTopology);
    }
    Ok(ExactParameterLoop { segments })
}

fn classify_loop(point: [f32; 2], boundary: &[[f32; 2]], tolerance: f32) -> ParameterFaceLocation {
    let mut inside = false;
    let tolerance_squared = tolerance * tolerance;
    for index in 0..boundary.len() {
        let start = boundary[index];
        let end = boundary[(index + 1) % boundary.len()];
        let may_touch_boundary = point[0] >= start[0].min(end[0]) - tolerance
            && point[0] <= start[0].max(end[0]) + tolerance
            && point[1] >= start[1].min(end[1]) - tolerance
            && point[1] <= start[1].max(end[1]) + tolerance;
        if may_touch_boundary
            && point_segment_distance_squared(point, start, end) <= tolerance_squared
        {
            return ParameterFaceLocation::Boundary;
        }
        if (start[1] > point[1]) != (end[1] > point[1]) {
            let crossing =
                start[0] + (point[1] - start[1]) * (end[0] - start[0]) / (end[1] - start[1]);
            if crossing > point[0] {
                inside = !inside;
            }
        }
    }
    if inside {
        ParameterFaceLocation::Inside
    } else {
        ParameterFaceLocation::Outside
    }
}

/// 按奇偶规则分类点与一个离散闭合参数环的关系。
pub fn classify_parameter_loop(
    point: [f32; 2],
    boundary: &[[f32; 2]],
    u_period: f32,
    tolerance: f32,
) -> ParameterFaceLocation {
    if boundary.len() < 3 || !tolerance.is_finite() || tolerance <= 0.0 {
        return ParameterFaceLocation::Outside;
    }
    let point = prepared_loop::align_periodic_point(
        point,
        u_period,
        prepared_loop::periodic_center(boundary, u_period),
    );
    classify_loop(point, boundary, tolerance)
}
