//! v3支撑身份只读表；不产生拓扑ID或按近似坐标合并圆。
use super::*;
use alloc::collections::{BTreeMap, BTreeSet};
use rcmg_topo::CurveGeometry;

pub(in crate::direct_body_source) fn decode_curve(
    value: &DirectBodyAnalyticCurve,
) -> Result<CurveGeometry, Error> {
    let finite = value
        .center
        .into_iter()
        .chain(value.normal)
        .chain(value.reference_direction)
        .chain([value.radius, value.start_angle, value.end_angle])
        .all(f32::is_finite);
    let normal = super::super::validate::xyz(value.normal);
    let reference = super::super::validate::xyz(value.reference_direction);
    let cross = normal.cross(reference);
    let length = libm::hypotf(libm::hypotf(cross.x, cross.y), cross.z);
    if !finite
        || value.radius <= 0.
        || value.start_angle != 0.
        || value.end_angle != core::f32::consts::TAU
        || !length.is_finite()
        || length == 0.
    {
        return Err(Error::InvalidTopology(
            "解析支撑须有效且保持首片完整圆0..f32::TAU角域",
        ));
    }
    rcmg_topo::tessellation::try_circular_arc_axes(normal, reference).ok_or(
        Error::InvalidTopology("圆支撑不能使用原求值器退化坐标架回退"),
    )?;
    let curve = CurveGeometry::CircularArc {
        center: super::super::validate::xyz(value.center),
        normal,
        reference_direction: reference,
        radius: value.radius,
        start_angle: value.start_angle,
        end_angle: value.end_angle,
    };
    if rcmg_topo::analytic_curve_bounds(&curve, (value.start_angle, value.end_angle)).is_none() {
        return Err(Error::InvalidTopology("圆支撑不能形成有限保守范围"));
    }
    Ok(curve)
}

pub(in crate::direct_body_source) fn validate_encoding<'a>(
    source: &'a DirectBodySource,
    index: &DirectBodyIndex,
) -> Result<BTreeMap<&'a str, &'a DirectBodyAnalyticCurve>, Error> {
    let old = matches!(
        source.version,
        LEGACY_DIRECT_BODY_SOURCE_VERSION | DIRECT_BODY_SOURCE_VERSION
    );
    if old {
        if source.analytic_curves.is_some()
            || source
                .edges
                .iter()
                .any(|x| !matches!(x.geometry, DirectBodyEdgeGeometry::Line(_)))
            || source
                .faces
                .iter()
                .any(|x| !matches!(x.surface, DirectBodyFaceSurface::Plane(_)))
            || source
                .pcurves
                .iter()
                .any(|x| !matches!(x.geometry, DirectBodyPCurveGeometry::Line { .. }))
        {
            return Err(Error::UnsupportedGeometry("旧v1/v2不能包含v3解析表示"));
        }
        return Ok(BTreeMap::new());
    }
    if !direct_body_source_version_capabilities(source.version)?.analytic_curves {
        return Err(Error::UnsupportedVersion(source.version));
    }
    let curves = source
        .analytic_curves
        .as_ref()
        .ok_or(Error::InvalidTopology("v3必须显式共享解析支撑表"))?;
    if curves.len() > 4096 {
        return Err(Error::InvalidTopology("解析支撑超过4096项预算"));
    }
    let mut map = BTreeMap::new();
    for curve in curves {
        super::super::index::validate_id(&curve.id)?;
        if index.contains_key(&curve.id) || map.insert(curve.id.as_str(), curve).is_some() {
            return Err(Error::InvalidStableId(curve.id.clone()));
        }
        decode_curve(curve)?;
    }
    let mut used = BTreeSet::new();
    for edge in &source.edges {
        if let DirectBodyEdgeGeometry::CircularArc { curve_id } = &edge.geometry {
            let curve = map
                .get(curve_id.as_str())
                .ok_or_else(|| Error::MissingReference(curve_id.clone()))?;
            if edge.parameter_range[0] < curve.start_angle
                || edge.parameter_range[1] > curve.end_angle
            {
                return Err(Error::InvalidTopology("原生圆弧裁剪超出声明支撑角域"));
            }
            used.insert(curve_id.as_str());
        }
    }
    for face in &source.faces {
        if let DirectBodyFaceSurface::CurveExtrusion {
            curve_id,
            direction,
        } = &face.surface
        {
            if !map.contains_key(curve_id.as_str()) {
                return Err(Error::MissingReference(curve_id.clone()));
            }
            if direction.iter().any(|x| !x.is_finite()) || *direction == [0.; 3] {
                return Err(Error::InvalidTopology("解析拉伸方向无效"));
            }
            used.insert(curve_id.as_str());
        }
    }
    if used.len() != map.len() {
        return Err(Error::InvalidTopology(
            "解析支撑表存在未被边/面拥有的孤立定义",
        ));
    }
    Ok(map)
}
