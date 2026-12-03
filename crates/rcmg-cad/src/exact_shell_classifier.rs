//! 修剪解析 B-Rep 闭壳的射线奇偶分类与壳包含关系生成。

extern crate alloc;

use alloc::{sync::Arc, vec::Vec};
use core::fmt;
use rcmg_core::XYZ;
use rcmg_spatial::BvhIndex;
use rcmg_topo::{
    BRepTopology, FaceId, PCurveDomainError, PCurveDomainOptions, ParameterFaceLocation, ShellId,
    SurfaceGeometry, TessellatedParameterFace,
};

use crate::{
    AnalyticFacePreparationCache, ExactRay3, ExactRaySurfaceError, ExactRaySurfaceOptions,
    ExactShellContainment, FaceProbeError, intersect_ray_analytic_surface,
    exact_face_bounds::{FaceBounds, face_bounds},
};

/// 点相对于闭壳材料域的位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactShellPointLocation {
    /// 位于闭壳内部。
    Inside,
    /// 位于闭壳外部。
    Outside,
    /// 位于闭壳边界容差带内。
    Boundary,
}

/// 闭壳空间分类选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactShellClassifierOptions {
    /// p-curve 面域离散选项。
    pub domain: PCurveDomainOptions,
    /// 射线与支撑面求交选项。
    pub ray_surface: ExactRaySurfaceOptions,
    /// 判断切触的法向点积容差。
    pub angular_tolerance: f32,
}

impl Default for ExactShellClassifierOptions {
    fn default() -> Self {
        Self {
            domain: PCurveDomainOptions::default(),
            ray_surface: ExactRaySurfaceOptions::default(),
            angular_tolerance: 1.0e-6,
        }
    }
}

/// 闭壳空间分类错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactShellClassifierError {
    /// 输入拓扑、壳或选项无效。
    InvalidInput,
    /// 面域无法由 p-curve 构造。
    ParameterDomain {
        #[doc = "发生错误的面标识符。"]
        face_id: FaceId,
        #[doc = "底层操作返回的具体错误。"]
        error: PCurveDomainError,
    },
    /// 面内部探针构造失败。
    FaceProbe {
        #[doc = "发生错误的面标识符。"]
        face_id: FaceId,
        #[doc = "底层操作返回的具体错误。"]
        error: FaceProbeError,
    },
    /// 解析射线与支撑面求交失败。
    RaySurface {
        #[doc = "发生错误的面标识符。"]
        face_id: FaceId,
        #[doc = "底层操作返回的具体错误。"]
        error: ExactRaySurfaceError,
    },
    /// 所有确定性射线都命中切点、缝或修剪边界。
    AmbiguousPoint,
    /// 两个闭壳相交或穿插，不能建立严格包含关系。
    IntersectingShells {
        #[doc = "第一壳的标识符。"]
        first: ShellId,
        #[doc = "第二壳的标识符。"]
        second: ShellId,
    },
    /// 两个闭壳在容差内接触。
    TouchingShells {
        #[doc = "第一壳的标识符。"]
        first: ShellId,
        #[doc = "第二壳的标识符。"]
        second: ShellId,
    },
}

impl fmt::Display for ExactShellClassifierError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("闭壳空间分类输入无效"),
            Self::ParameterDomain { face_id, error } => {
                write!(formatter, "面 {:?} 参数域无效: {error}", face_id)
            }
            Self::FaceProbe { face_id, error } => {
                write!(formatter, "面 {:?} 内部探针无效: {error}", face_id)
            }
            Self::RaySurface { face_id, error } => {
                write!(formatter, "面 {:?} 射线求交失败: {error}", face_id)
            }
            Self::AmbiguousPoint => formatter.write_str("闭壳点分类的全部射线均退化"),
            Self::IntersectingShells { first, second } => {
                write!(formatter, "闭壳 {:?} 与 {:?} 相交或穿插", first, second)
            }
            Self::TouchingShells { first, second } => {
                write!(formatter, "闭壳 {:?} 与 {:?} 在容差内接触", first, second)
            }
        }
    }
}

#[derive(Debug, Clone)]
struct PreparedFace {
    face_id: FaceId,
    surface: SurfaceGeometry,
    domain: Arc<TessellatedParameterFace>,
    u_period: f32,
}

/// 可重复执行点分类的预处理解析闭壳。
#[derive(Debug, Clone)]
pub struct PreparedAnalyticShell {
    shell_id: ShellId,
    faces: Vec<PreparedFace>,
    bounded_faces: BvhIndex<usize>,
    unbounded_faces: Vec<usize>,
    certified_bounds: Option<FaceBounds>,
    options: ExactShellClassifierOptions,
}

impl PreparedAnalyticShell {
    /// 从闭合 B-Rep 壳构造参数面域缓存。
    pub fn from_topology(
        topology: &BRepTopology,
        shell_id: ShellId,
        options: ExactShellClassifierOptions,
    ) -> Result<Self, ExactShellClassifierError> {
        let mut cache = AnalyticFacePreparationCache::default();
        Self::from_topology_with_cache(topology, shell_id, options, &mut cache)
    }

    /// 使用共享面准备缓存构造闭壳分类器。
    pub fn from_topology_with_cache(
        topology: &BRepTopology,
        shell_id: ShellId,
        options: ExactShellClassifierOptions,
        cache: &mut AnalyticFacePreparationCache,
    ) -> Result<Self, ExactShellClassifierError> {
        if !options.angular_tolerance.is_finite() || options.angular_tolerance <= 0.0 {
            return Err(ExactShellClassifierError::InvalidInput);
        }
        let shell = topology
            .shells
            .get(shell_id.0)
            .ok_or(ExactShellClassifierError::InvalidInput)?;
        if !shell.closed || shell.faces.is_empty() {
            return Err(ExactShellClassifierError::InvalidInput);
        }
        let certified_bounds = certified_shell_bounds(topology, &shell.faces);
        let mut faces = Vec::with_capacity(shell.faces.len());
        let mut bounded_faces = Vec::new();
        let mut unbounded_faces = Vec::new();
        for face_id in shell.faces.iter().copied() {
            let face = topology
                .faces
                .get(face_id.0)
                .ok_or(ExactShellClassifierError::InvalidInput)?;
            let u_period = crate::exact_ray_surface::ray_surface_u_period(
                &face.surface,
                options.ray_surface.geometric_tolerance,
            )
            .ok_or(ExactShellClassifierError::RaySurface {
                face_id,
                error: ExactRaySurfaceError::UnsupportedSurface,
            })?;
            let domain = cache
                .prepare_domain(topology, face_id, options.domain)
                .map_err(|error| ExactShellClassifierError::ParameterDomain { face_id, error })?;
            let face_index = faces.len();
            match certified_face_bounds(topology, face_id) {
                Some(bounds) => bounded_faces.push((
                    face_index,
                    bounds
                        .aabb()
                        .expand(options.ray_surface.geometric_tolerance),
                )),
                None => unbounded_faces.push(face_index),
            }
            faces.push(PreparedFace {
                face_id,
                surface: face.surface.clone(),
                domain,
                u_period,
            });
        }
        Ok(Self {
            shell_id,
            faces,
            bounded_faces: BvhIndex::build(bounded_faces),
            unbounded_faces,
            certified_bounds,
            options,
        })
    }

    /// 返回来源壳 ID。
    pub const fn shell_id(&self) -> ShellId {
        self.shell_id
    }

    /// 使用多方向判歧射线分类一个三维点。
    pub fn classify_point(
        &self,
        point: XYZ<f32>,
    ) -> Result<ExactShellPointLocation, ExactShellClassifierError> {
        if !finite(point) {
            return Err(ExactShellClassifierError::InvalidInput);
        }
        let tolerance = self.options.ray_surface.geometric_tolerance.max(0.0);
        if self
            .certified_bounds
            .is_some_and(|bounds| !bounds.contains(point, tolerance))
        {
            return Ok(ExactShellPointLocation::Outside);
        }
        let mut inside_votes = 0_usize;
        let mut outside_votes = 0_usize;
        let preferred_axis = self
            .certified_bounds
            .map(FaceBounds::shortest_axis)
            .unwrap_or_else(|| XYZ::new(0.0, 0.0, 1.0));
        for direction in ray_directions(preferred_axis) {
            let classification = self.classify_with_ray(point, direction);
            if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
                std::eprintln!(
                    "RCMG shell ray classification: shell={:?}, point={point:?}, direction={direction:?}, result={classification:?}",
                    self.shell_id,
                );
            }
            match classification {
                Ok(Some(ExactShellPointLocation::Boundary)) => {
                    return Ok(ExactShellPointLocation::Boundary);
                }
                Ok(Some(ExactShellPointLocation::Inside)) => inside_votes += 1,
                Ok(Some(ExactShellPointLocation::Outside)) => outside_votes += 1,
                Ok(None) => {}
                Err(error) => return Err(error),
            }
            if let Some(location) = unanimous_ray_consensus(inside_votes, outside_votes) {
                return Ok(location);
            }
        }
        resolve_ray_votes(inside_votes, outside_votes)
    }

    fn classify_with_ray(
        &self,
        point: XYZ<f32>,
        direction: XYZ<f32>,
    ) -> Result<Option<ExactShellPointLocation>, ExactShellClassifierError> {
        let ray = ExactRay3::new(point, direction).map_err(|error| {
            ExactShellClassifierError::RaySurface {
                face_id: self.faces[0].face_id,
                error,
            }
        })?;
        let tolerance = self.options.ray_surface.geometric_tolerance;
        let mut crossings = Vec::new();
        let mut candidate_faces = self
            .bounded_faces
            .query_ray(point, ray.direction)
            .into_iter()
            .copied()
            .collect::<Vec<_>>();
        candidate_faces.extend_from_slice(&self.unbounded_faces);
        candidate_faces.sort_unstable();
        for face_index in candidate_faces {
            let face = &self.faces[face_index];
            let hits = match intersect_ray_analytic_surface(
                ray,
                &face.surface,
                self.options.ray_surface,
            ) {
                Ok(hits) => hits,
                Err(ExactRaySurfaceError::CoincidentRay) => return Ok(None),
                Err(error) => {
                    return Err(ExactShellClassifierError::RaySurface {
                        face_id: face.face_id,
                        error,
                    });
                }
            };
            for hit in hits {
                let location = face.domain.classify_periodic(hit.uv, face.u_period);
                if hit.parameter.abs() <= tolerance && location != ParameterFaceLocation::Outside {
                    return Ok(Some(ExactShellPointLocation::Boundary));
                }
                if hit.parameter <= tolerance || location == ParameterFaceLocation::Outside {
                    continue;
                }
                if location == ParameterFaceLocation::Boundary
                    || hit.normal.dot(ray.direction).abs() <= self.options.angular_tolerance
                {
                    return Ok(None);
                }
                crossings.push(hit.parameter);
            }
        }
        crossings.sort_by(f32::total_cmp);
        crossings.dedup_by(|first, second| (*first - *second).abs() <= tolerance);
        Ok(Some(if crossings.len() % 2 == 1 {
            ExactShellPointLocation::Inside
        } else {
            ExactShellPointLocation::Outside
        }))
    }
}

/// 仅为边界曲线包围盒可证明覆盖完整面的曲面族建立壳级早退证书。
/// 其他曲面保持 `None`，分类器自动回退完整解析射线流程。
fn certified_shell_bounds(topology: &BRepTopology, faces: &[FaceId]) -> Option<FaceBounds> {
    let mut bounds: Option<FaceBounds> = None;
    for face_id in faces {
        let face_bounds = certified_face_bounds(topology, *face_id)?;
        bounds = Some(match bounds {
            Some(bounds) => bounds.union(face_bounds),
            None => face_bounds,
        });
    }
    bounds
}

/// 仅对边界包围盒可证明覆盖整个修剪面的曲面返回裁剪证书。
fn certified_face_bounds(topology: &BRepTopology, face_id: FaceId) -> Option<FaceBounds> {
    let face = topology.faces.get(face_id.0)?;
    matches!(
        face.surface,
        SurfaceGeometry::Plane(_) | SurfaceGeometry::CurveExtrusion { .. }
    )
    .then(|| face_bounds(topology, face_id))?
}

/// 为一组互不相交的闭壳生成严格包含关系。
pub fn classify_shell_containment(
    topology: &BRepTopology,
    shell_ids: &[ShellId],
    options: ExactShellClassifierOptions,
) -> Result<Vec<ExactShellContainment>, ExactShellClassifierError> {
    let mut cache = AnalyticFacePreparationCache::default();
    classify_shell_containment_with_cache(topology, shell_ids, options, &mut cache)
}

/// 使用共享面准备缓存为闭壳生成严格包含关系。
pub fn classify_shell_containment_with_cache(
    topology: &BRepTopology,
    shell_ids: &[ShellId],
    options: ExactShellClassifierOptions,
    cache: &mut AnalyticFacePreparationCache,
) -> Result<Vec<ExactShellContainment>, ExactShellClassifierError> {
    let prepared = shell_ids
        .iter()
        .map(|shell_id| {
            PreparedAnalyticShell::from_topology_with_cache(topology, *shell_id, options, cache)
        })
        .collect::<Result<Vec<_>, _>>()?;
    classify_prepared_shell_containment(topology, &prepared)
}

pub(crate) fn classify_prepared_shell_containment(
    topology: &BRepTopology,
    prepared: &[PreparedAnalyticShell],
) -> Result<Vec<ExactShellContainment>, ExactShellClassifierError> {
    let mut relations = Vec::new();
    for first in 0..prepared.len() {
        for second in first + 1..prepared.len() {
            let first_in_second = shell_location(topology, &prepared[first], &prepared[second])?;
            let second_in_first = shell_location(topology, &prepared[second], &prepared[first])?;
            match (first_in_second, second_in_first) {
                (ShellRelation::Inside, ShellRelation::Outside) => {
                    relations.push(ExactShellContainment {
                        outer: prepared[second].shell_id(),
                        inner: prepared[first].shell_id(),
                    })
                }
                (ShellRelation::Outside, ShellRelation::Inside) => {
                    relations.push(ExactShellContainment {
                        outer: prepared[first].shell_id(),
                        inner: prepared[second].shell_id(),
                    })
                }
                (ShellRelation::Outside, ShellRelation::Outside) => {}
                (ShellRelation::Touching, _) | (_, ShellRelation::Touching) => {
                    return Err(ExactShellClassifierError::TouchingShells {
                        first: prepared[first].shell_id(),
                        second: prepared[second].shell_id(),
                    });
                }
                _ => {
                    return Err(ExactShellClassifierError::IntersectingShells {
                        first: prepared[first].shell_id(),
                        second: prepared[second].shell_id(),
                    });
                }
            }
        }
    }
    Ok(relations)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShellRelation {
    Inside,
    Outside,
    Touching,
    Mixed,
}

fn shell_location(
    topology: &BRepTopology,
    sampled: &PreparedAnalyticShell,
    container: &PreparedAnalyticShell,
) -> Result<ShellRelation, ExactShellClassifierError> {
    let mut inside = false;
    let mut outside = false;
    for prepared_face in &sampled.faces {
        let face_id = prepared_face.face_id;
        let face = topology
            .faces
            .get(face_id.0)
            .ok_or(ExactShellClassifierError::InvalidInput)?;
        let probe = crate::exact_face_probe::probe_analytic_face_from_domain(
            face_id,
            face,
            &prepared_face.domain,
        )
        .map_err(|error| ExactShellClassifierError::FaceProbe { face_id, error })?;
        match container.classify_point(probe.point)? {
            ExactShellPointLocation::Inside => inside = true,
            ExactShellPointLocation::Outside => outside = true,
            ExactShellPointLocation::Boundary => return Ok(ShellRelation::Touching),
        }
        if inside && outside {
            return Ok(ShellRelation::Mixed);
        }
    }
    Ok(if inside {
        ShellRelation::Inside
    } else {
        ShellRelation::Outside
    })
}

fn ray_directions(preferred_axis: XYZ<f32>) -> [XYZ<f32>; 7] {
    let (secondary, tertiary) = if preferred_axis.x.abs() > 0.5 {
        (XYZ::new(0.0, 1.0, 0.0), XYZ::new(0.0, 0.0, 1.0))
    } else if preferred_axis.y.abs() > 0.5 {
        (XYZ::new(0.0, 0.0, 1.0), XYZ::new(1.0, 0.0, 0.0))
    } else {
        (XYZ::new(1.0, 0.0, 0.0), XYZ::new(0.0, 1.0, 0.0))
    };
    [
        preferred_axis,
        -preferred_axis,
        (preferred_axis + secondary * 0.173 + tertiary * 0.097).normalize(),
        XYZ::new(1.0, 0.733, -0.419).normalize(),
        XYZ::new(-0.611, 1.0, -0.271).normalize(),
        XYZ::new(0.487, 0.193, -1.0).normalize(),
        XYZ::new(-0.577, -0.577, -0.577).normalize(),
    ]
}

/// 多方向奇偶结果必须形成可审计的严格多数，不能由第一条可用射线决定实体成员关系。
fn resolve_ray_votes(
    inside_votes: usize,
    outside_votes: usize,
) -> Result<ExactShellPointLocation, ExactShellClassifierError> {
    let evidence_count = inside_votes + outside_votes;
    if evidence_count < 3 || inside_votes == outside_votes {
        return Err(ExactShellClassifierError::AmbiguousPoint);
    }
    Ok(if inside_votes > outside_votes {
        ExactShellPointLocation::Inside
    } else {
        ExactShellPointLocation::Outside
    })
}

/// 三条以上有效射线完全一致时可以提前认证；出现任何分歧后必须继续完整投票。
fn unanimous_ray_consensus(
    inside_votes: usize,
    outside_votes: usize,
) -> Option<ExactShellPointLocation> {
    match (inside_votes, outside_votes) {
        (inside, 0) if inside >= 3 => Some(ExactShellPointLocation::Inside),
        (0, outside) if outside >= 3 => Some(ExactShellPointLocation::Outside),
        _ => None,
    }
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}

#[cfg(test)]
mod ray_vote_tests;
