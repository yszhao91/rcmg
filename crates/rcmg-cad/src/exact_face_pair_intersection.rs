//! 两张修剪解析 B-Rep 面之间的支撑面求交与双面域裁剪。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, FaceId, PCurveDomainError, PCurveDomainOptions, SurfaceGeometry,
    TessellatedParameterFace,
};

use crate::{
    ExactAnalyticSurface, ExactConicIntersectionError, ExactConicKind, ExactConicParameterError,
    ExactIntersectionCurve3, ExactIntersectionError, ExactIntersectionInterval,
    ExactIntersectionTrimError, ExactIntersectionTrimOptions, ExactLine,
    ExactQuadricIntersectionError, ExactSurfaceContactError, ExactSurfaceContactOptions,
    ExactSurfaceIntersectionSeedError, ExactSurfaceIntersectionSeedOptions,
    exact_brep_diagnostics::{ExactCurveKind, ExactSurfaceKind, curve_kind, surface_kind},
    exact_face_contact_filter::filter_contact_points,
    exact_face_support_intersection::{SupportIntersection, intersect_analytic_supports},
    exact_intersection_trim::{FaceParameterization, trim_intersection_curve_on_native_faces},
    find_analytic_face_contacts, trace_all_analytic_face_intersections,
};

/// 两张修剪面的拓扑关系。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactFacePairRelation {
    /// 修剪面没有交集。
    Disjoint,
    /// 修剪面横截并产生可用于分裂的交线。
    Transverse,
    /// 修剪面只产生点或曲线切触。
    Tangent,
    /// 两张支撑面重合，需要独立共面区域处理。
    Coincident,
}

/// 一段经过双面参数域裁剪的交线。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactTrimmedFaceIntersection {
    /// 权威解析支撑曲线。
    pub curve: ExactIntersectionCurve3,
    /// 曲线原生参数区间。
    pub interval: ExactIntersectionInterval,
}

/// 一对修剪面的完整求交结果。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactFacePairIntersection {
    /// 第一张面。
    pub first_face: FaceId,
    /// 第二张面。
    pub second_face: FaceId,
    /// 面对关系。
    pub relation: ExactFacePairRelation,
    /// 横截或切触曲线的裁剪区间。
    pub curves: Vec<ExactTrimmedFaceIntersection>,
    /// 离散切触点。
    pub contact_points: Vec<XYZ<f32>>,
}

/// 面面对解析求交选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactFacePairIntersectionOptions {
    /// p-curve 面域离散选项。
    pub domain: PCurveDomainOptions,
    /// 双面交线裁剪选项。
    pub trim: ExactIntersectionTrimOptions,
    /// 支撑面关系与参数退化容差。
    pub geometric_tolerance: f32,
    /// 没有闭式求交器时使用的通用曲面交线种子与追踪选项。
    pub numerical: ExactSurfaceIntersectionSeedOptions,
    /// 通用曲面对没有横截交线时使用的切触搜索选项。
    pub contact: ExactSurfaceContactOptions,
}

impl Default for ExactFacePairIntersectionOptions {
    fn default() -> Self {
        Self {
            domain: PCurveDomainOptions::default(),
            trim: ExactIntersectionTrimOptions::default(),
            geometric_tolerance: 1.0e-6,
            numerical: ExactSurfaceIntersectionSeedOptions::default(),
            contact: ExactSurfaceContactOptions::default(),
        }
    }
}

/// 面面对解析求交错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactFacePairIntersectionError {
    /// 面引用或选项无效。
    InvalidInput,
    /// 面参数域构造失败。
    ParameterDomain {
        #[doc = "发生错误的面标识符。"]
        face_id: FaceId,
        #[doc = "底层操作返回的具体错误。"]
        error: PCurveDomainError,
    },
    /// 当前曲面对没有注册解析求交器。
    UnsupportedSurfacePair {
        /// 第一张面的曲面类型。
        first: ExactSurfaceKind,
        /// 第二张面的曲面类型。
        second: ExactSurfaceKind,
        /// 第一张程序化曲面的母线类型。
        first_profile: Option<ExactCurveKind>,
        /// 第二张程序化曲面的母线类型。
        second_profile: Option<ExactCurveKind>,
    },
    /// 平面基础求交失败。
    Plane(ExactIntersectionError),
    /// 二次曲面求交失败。
    Quadric(ExactQuadricIntersectionError),
    /// 圆锥求交失败。
    Conic(ExactConicIntersectionError),
    /// 椭圆型圆锥截线参数化失败。
    ConicParameter(ExactConicParameterError),
    /// 当前圆锥截线尚未进入交线曲线协议。
    UnsupportedConic(ExactConicKind),
    /// 双面参数域裁剪失败。
    Trim(ExactIntersectionTrimError),
    /// 通用曲面交线种子搜索或追踪失败。
    NumericalTrace(ExactSurfaceIntersectionSeedError),
    /// 通用曲面切触搜索失败。
    NumericalContact(ExactSurfaceContactError),
    /// 原曲线对搜索的输入或数值合同失败。
    CurveSearch(rcmg_curve::CurveIntersectionError),
    /// 曲线对存在未解决区间，不能据此发布完整支撑关系或Disjoint。
    CurveSearchIncomplete {
        /// 第一个未解决区域的原因。
        reason: rcmg_curve::UnresolvedReason,
        /// 未解决参数矩形数量。
        unresolved_regions: usize,
        /// 实际访问参数矩形数量。
        visited_regions: usize,
    },
}

impl fmt::Display for ExactFacePairIntersectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("面面对解析求交输入无效"),
            Self::ParameterDomain { face_id, error } => {
                write!(formatter, "面 {:?} 参数域无效: {error}", face_id)
            }
            Self::UnsupportedSurfacePair {
                first,
                second,
                first_profile,
                second_profile,
            } => write!(
                formatter,
                "当前解析曲面对没有求交实现: first={first:?}/{first_profile:?}, second={second:?}/{second_profile:?}"
            ),
            Self::Plane(error) => write!(formatter, "平面求交失败: {error}"),
            Self::Quadric(error) => write!(formatter, "二次曲面求交失败: {error}"),
            Self::Conic(error) => write!(formatter, "圆锥求交失败: {error}"),
            Self::ConicParameter(error) => write!(formatter, "圆锥截线参数化失败: {error}"),
            Self::UnsupportedConic(kind) => {
                write!(formatter, "圆锥截线类型 {kind:?} 尚未进入交线协议")
            }
            Self::Trim(error) => write!(formatter, "双面交线裁剪失败: {error}"),
            Self::NumericalTrace(error) => write!(formatter, "通用曲面交线追踪失败: {error}"),
            Self::NumericalContact(error) => write!(formatter, "通用曲面切触搜索失败: {error}"),
            Self::CurveSearch(error) => write!(formatter, "曲线母线求交失败: {error}"),
            Self::CurveSearchIncomplete {
                reason,
                unresolved_regions,
                visited_regions,
            } => write!(
                formatter,
                "曲线母线求交尚未完整覆盖: {reason:?}, 未解决={unresolved_regions}, 已访问={visited_regions}"
            ),
        }
    }
}

/// 计算两张修剪解析面的完整关系和裁剪交线。
pub fn intersect_analytic_face_pair(
    first_topology: &BRepTopology,
    first_face: FaceId,
    second_topology: &BRepTopology,
    second_face: FaceId,
    options: ExactFacePairIntersectionOptions,
) -> Result<ExactFacePairIntersection, ExactFacePairIntersectionError> {
    if !options.geometric_tolerance.is_finite()
        || options.geometric_tolerance <= 0.0
        || first_topology.faces.get(first_face.0).is_none()
        || second_topology.faces.get(second_face.0).is_none()
    {
        return Err(ExactFacePairIntersectionError::InvalidInput);
    }
    let first_domain = domain(first_topology, first_face, options.domain)?;
    let second_domain = domain(second_topology, second_face, options.domain)?;
    intersect_analytic_face_pair_with_prepared_domains(
        first_topology,
        first_face,
        &first_domain,
        second_topology,
        second_face,
        &second_domain,
        options,
    )
}

/// 使用已准备参数域计算面对关系，供批量求交避免重复离散同一修剪面。
pub(crate) fn intersect_analytic_face_pair_with_prepared_domains(
    first_topology: &BRepTopology,
    first_face: FaceId,
    first_domain: &TessellatedParameterFace,
    second_topology: &BRepTopology,
    second_face: FaceId,
    second_domain: &TessellatedParameterFace,
    options: ExactFacePairIntersectionOptions,
) -> Result<ExactFacePairIntersection, ExactFacePairIntersectionError> {
    if !options.geometric_tolerance.is_finite() || options.geometric_tolerance <= 0.0 {
        return Err(ExactFacePairIntersectionError::InvalidInput);
    }
    let first_geometry = &first_topology
        .faces
        .get(first_face.0)
        .ok_or(ExactFacePairIntersectionError::InvalidInput)?
        .surface;
    let second_geometry = &second_topology
        .faces
        .get(second_face.0)
        .ok_or(ExactFacePairIntersectionError::InvalidInput)?
        .surface;
    let unsupported = || unsupported_surface_pair(first_geometry, second_geometry);
    let analytic_surfaces = ExactAnalyticSurface::from_geometry(first_geometry)
        .zip(ExactAnalyticSurface::from_geometry(second_geometry));
    let extrusion_support = if analytic_surfaces.is_none() {
        crate::exact_curve_extrusion_intersection::intersect(
            first_geometry,
            second_geometry,
            options.geometric_tolerance,
        )?
    } else {
        None
    };
    if analytic_surfaces.is_none() && extrusion_support.is_none() {
        return Err(unsupported());
    }
    let mut trim_options = options.trim;
    let coordinate_scale = topology_scale(first_topology).max(topology_scale(second_topology));
    let numerical_floor = f32::EPSILON * coordinate_scale.max(1.0) * 32.0;
    trim_options.geometric_tolerance = trim_options.geometric_tolerance.max(numerical_floor);
    trim_options.parameter_tolerance = trim_options.parameter_tolerance.max(numerical_floor);
    trim_options.surface_tolerance = trim_options.surface_tolerance.max(numerical_floor);
    let support = if let Some(support) = extrusion_support {
        support
    } else {
        let (first_surface, second_surface) = analytic_surfaces.ok_or_else(unsupported)?;
        let first_support = canonical_support(first_surface);
        let second_support = canonical_support(second_surface);
        match intersect_analytic_supports(
            &first_support,
            &second_support,
            options.geometric_tolerance,
        ) {
            Ok(value) => value,
            Err(ExactFacePairIntersectionError::UnsupportedSurfacePair { .. }) => {
                let mut numerical = options.numerical;
                numerical.trace.geometric_tolerance = trim_options.geometric_tolerance;
                numerical.trace.singular_tolerance = trim_options.surface_tolerance;
                numerical.trace.closure_tolerance = numerical
                    .trace
                    .closure_tolerance
                    .max(trim_options.geometric_tolerance * 4.0);
                numerical.residual_tolerance = numerical
                    .residual_tolerance
                    .max(trim_options.surface_tolerance);
                numerical.deduplication_tolerance = numerical
                    .deduplication_tolerance
                    .max(trim_options.geometric_tolerance * 4.0);
                let splines = trace_all_analytic_face_intersections(
                    first_surface,
                    first_domain,
                    second_surface,
                    second_domain,
                    numerical,
                )
                .map_err(ExactFacePairIntersectionError::NumericalTrace)?;
                let mut contact_options = options.contact;
                contact_options.distance_tolerance = options.geometric_tolerance;
                let contacts = find_analytic_face_contacts(
                    first_surface,
                    first_domain,
                    second_surface,
                    second_domain,
                    contact_options,
                )
                .map_err(ExactFacePairIntersectionError::NumericalContact)?;
                SupportIntersection {
                    relation: if splines.is_empty() {
                        if contacts.is_empty() {
                            ExactFacePairRelation::Disjoint
                        } else {
                            ExactFacePairRelation::Tangent
                        }
                    } else {
                        ExactFacePairRelation::Transverse
                    },
                    curves: splines
                        .into_iter()
                        .map(ExactIntersectionCurve3::Spline)
                        .collect(),
                    contact_points: contacts,
                }
            }
            Err(error) => return Err(error),
        }
    };
    let contact_points = if let Some((first_surface, second_surface)) = analytic_surfaces {
        filter_contact_points(
            support.contact_points,
            crate::exact_face_contact_filter::FaceContactFilterTarget {
                topology: first_topology,
                face: first_face,
                surface: first_surface,
                domain: first_domain,
            },
            crate::exact_face_contact_filter::FaceContactFilterTarget {
                topology: second_topology,
                face: second_face,
                surface: second_surface,
                domain: second_domain,
            },
            options.trim.surface_tolerance,
        )?
    } else {
        support.contact_points
    };
    let mut curves = Vec::new();
    for curve in support.curves {
        let Some(range) = candidate_range(
            &curve,
            FaceParameterization::from_geometry(first_geometry).ok_or_else(unsupported)?,
            first_domain,
            FaceParameterization::from_geometry(second_geometry).ok_or_else(unsupported)?,
            second_domain,
            options.geometric_tolerance,
        ) else {
            continue;
        };
        let intervals = trim_intersection_curve_on_native_faces(
            &curve,
            range,
            (first_topology, first_face, first_domain),
            (second_topology, second_face, second_domain),
            trim_options,
            options.geometric_tolerance,
        )
        .map_err(ExactFacePairIntersectionError::Trim)?;
        curves.extend(
            intervals
                .into_iter()
                .map(|interval| ExactTrimmedFaceIntersection {
                    curve: curve.clone(),
                    interval,
                }),
        );
    }
    let relation = match support.relation {
        ExactFacePairRelation::Transverse if curves.is_empty() => ExactFacePairRelation::Disjoint,
        ExactFacePairRelation::Tangent if curves.is_empty() && contact_points.is_empty() => {
            ExactFacePairRelation::Disjoint
        }
        relation => relation,
    };
    Ok(ExactFacePairIntersection {
        first_face,
        second_face,
        relation,
        curves,
        contact_points,
    })
}

pub(crate) fn unsupported_surface_pair(
    first: &SurfaceGeometry,
    second: &SurfaceGeometry,
) -> ExactFacePairIntersectionError {
    ExactFacePairIntersectionError::UnsupportedSurfacePair {
        first: surface_kind(first),
        second: surface_kind(second),
        first_profile: surface_profile_kind(first),
        second_profile: surface_profile_kind(second),
    }
}

fn surface_profile_kind(surface: &SurfaceGeometry) -> Option<ExactCurveKind> {
    match surface {
        SurfaceGeometry::CurveExtrusion { profile, .. }
        | SurfaceGeometry::CurveRevolution { profile, .. }
        | SurfaceGeometry::CurveSweep { profile, .. } => Some(curve_kind(profile)),
        _ => None,
    }
}

fn canonical_support(surface: ExactAnalyticSurface) -> SurfaceGeometry {
    match surface {
        ExactAnalyticSurface::Plane(value) => SurfaceGeometry::Plane(value),
        ExactAnalyticSurface::Cylinder(value) => SurfaceGeometry::Cylinder(value),
        ExactAnalyticSurface::Cone(value) => SurfaceGeometry::Cone(value),
        ExactAnalyticSurface::Sphere(value) => SurfaceGeometry::Sphere(value),
        ExactAnalyticSurface::Torus(value) => SurfaceGeometry::Torus(value),
    }
}

fn topology_scale(topology: &BRepTopology) -> f32 {
    topology
        .vertices
        .iter()
        .flat_map(|vertex| {
            [
                vertex.point.x.abs(),
                vertex.point.y.abs(),
                vertex.point.z.abs(),
            ]
        })
        .fold(0.0_f32, f32::max)
}

fn domain(
    topology: &BRepTopology,
    face_id: FaceId,
    options: PCurveDomainOptions,
) -> Result<TessellatedParameterFace, ExactFacePairIntersectionError> {
    crate::exact_face_preparation::prepare_tessellated_face_domain(topology, face_id, options)
        .map_err(|error| ExactFacePairIntersectionError::ParameterDomain { face_id, error })
}

#[cfg(test)]
mod tests;

fn candidate_range(
    curve: &ExactIntersectionCurve3,
    first_surface: FaceParameterization<'_>,
    first_domain: &TessellatedParameterFace,
    second_surface: FaceParameterization<'_>,
    second_domain: &TessellatedParameterFace,
    tolerance: f32,
) -> Option<(f32, f32)> {
    match curve {
        ExactIntersectionCurve3::Circle(_) | ExactIntersectionCurve3::Ellipse(_) => {
            Some((0.0, core::f32::consts::TAU))
        }
        ExactIntersectionCurve3::Line(line) => {
            let first = line_bounds(*line, first_surface, first_domain)?;
            let second = line_bounds(*line, second_surface, second_domain)?;
            let range = (
                first.0.max(second.0) - tolerance,
                first.1.min(second.1) + tolerance,
            );
            (range.1 - range.0 > tolerance).then_some(range)
        }
        ExactIntersectionCurve3::Spline(spline) => Some(spline.parameter_range()),
    }
}

fn line_bounds(
    line: ExactLine,
    surface: FaceParameterization<'_>,
    domain: &TessellatedParameterFace,
) -> Option<(f32, f32)> {
    let mut values = domain
        .boundary_samples()
        .map(|uv| (surface.evaluate(uv) - line.origin).dot(line.direction));
    let first = values.next()?;
    Some(values.fold((first, first), |bounds, value| {
        (bounds.0.min(value), bounds.1.max(value))
    }))
}
