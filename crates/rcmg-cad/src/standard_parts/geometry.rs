//! 标准件名义包络到精确 B-Rep 的通用物化。

extern crate alloc;

use alloc::{format, string::String, vec::Vec};
use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry};

use crate::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion};

use super::{StandardPartCatalog, StandardPartDefinition, StandardPartEnvelope};

/// 标准件几何表示的细节层级。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardPartRepresentationKind {
    /// 保留名义尺寸、孔和装配接口，不展开滚珠或真实牙型。
    NominalEnvelope,
}

/// 已物化的标准件几何。
#[derive(Debug, Clone)]
pub struct MaterializedStandardPart {
    /// 目录定义。
    pub definition: &'static StandardPartDefinition,
    /// 当前几何细节层级。
    pub representation: StandardPartRepresentationKind,
    /// 可渲染、可查询和可参与空间分析的精确拓扑。
    pub topology: BRepTopology,
}

/// 标准件物化错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StandardPartGeometryError {
    /// 目录 ID 不存在。
    NotFound(String),
    /// 物化容差非法。
    InvalidTolerance,
    /// 目录包络尺寸非法。
    InvalidDimensions,
    /// 精确 B-Rep 构造失败。
    Kernel(&'static str),
}

impl fmt::Display for StandardPartGeometryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => write!(formatter, "标准件目录 ID 不存在: {id}"),
            Self::InvalidTolerance => formatter.write_str("标准件物化容差必须是有限正数"),
            Self::InvalidDimensions => formatter.write_str("标准件名义包络尺寸无效"),
            Self::Kernel(message) => write!(formatter, "标准件精确几何构造失败: {message}"),
        }
    }
}

/// 标准件名义几何工厂。
pub struct StandardPartGeometryFactory;

impl StandardPartGeometryFactory {
    /// 按稳定目录 ID 生成名义包络 B-Rep。
    pub fn materialize(
        catalog_id: &str,
        tolerance: f32,
    ) -> Result<MaterializedStandardPart, StandardPartGeometryError> {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            return Err(StandardPartGeometryError::InvalidTolerance);
        }
        let definition = StandardPartCatalog::get(catalog_id)
            .ok_or_else(|| StandardPartGeometryError::NotFound(catalog_id.into()))?;
        let topology = match definition.envelope {
            StandardPartEnvelope::Ring {
                bore_diameter,
                outer_diameter,
                width,
            } => revolve_annulus(bore_diameter, outer_diameter, width, tolerance)?,
            StandardPartEnvelope::Cylinder {
                outer_diameter,
                length,
                bore_diameter,
            } => revolve_annulus(
                bore_diameter.unwrap_or(0.0),
                outer_diameter,
                length,
                tolerance,
            )?,
            StandardPartEnvelope::SocketHeadScrew {
                thread_nominal_diameter,
                length,
                head_diameter,
                head_height,
            } => revolve_stepped_screw(
                thread_nominal_diameter,
                length,
                head_diameter,
                head_height,
                tolerance,
            )?,
            StandardPartEnvelope::RectangularPrism {
                length,
                width,
                height,
            } => extrude_prism(length, width, height, tolerance)?,
        };
        Ok(MaterializedStandardPart {
            definition,
            representation: StandardPartRepresentationKind::NominalEnvelope,
            topology,
        })
    }
}

fn revolve_annulus(
    bore_diameter: f64,
    outer_diameter: f64,
    width: f64,
    tolerance: f32,
) -> Result<BRepTopology, StandardPartGeometryError> {
    if !valid_positive(outer_diameter)
        || !valid_positive(width)
        || !bore_diameter.is_finite()
        || bore_diameter < 0.0
        || bore_diameter >= outer_diameter
    {
        return Err(StandardPartGeometryError::InvalidDimensions);
    }
    let inner = bore_diameter as f32 * 0.5;
    let outer = outer_diameter as f32 * 0.5;
    let width = width as f32;
    revolve_profile(
        &[[inner, 0.0], [outer, 0.0], [outer, width], [inner, width]],
        tolerance,
    )
}

fn revolve_stepped_screw(
    nominal_diameter: f64,
    length: f64,
    head_diameter: f64,
    head_height: f64,
    tolerance: f32,
) -> Result<BRepTopology, StandardPartGeometryError> {
    if [nominal_diameter, length, head_diameter, head_height]
        .into_iter()
        .any(|value| !valid_positive(value))
        || head_diameter <= nominal_diameter
    {
        return Err(StandardPartGeometryError::InvalidDimensions);
    }
    let shaft = nominal_diameter as f32 * 0.5;
    let head = head_diameter as f32 * 0.5;
    revolve_profile(
        &[
            [0.0, -(head_height as f32)],
            [head, -(head_height as f32)],
            [head, 0.0],
            [shaft, 0.0],
            [shaft, length as f32],
            [0.0, length as f32],
        ],
        tolerance,
    )
}

fn revolve_profile(
    points: &[[f32; 2]],
    tolerance: f32,
) -> Result<BRepTopology, StandardPartGeometryError> {
    let region = ExactProfileRegion {
        source_name: "standard_part_envelope".into(),
        outer: profile_loop_xz(points),
        holes: Vec::new(),
    };
    let mut result = crate::revolve_exact_regions(
        &[region],
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
        core::f32::consts::TAU,
        tolerance,
    )
    .map_err(StandardPartGeometryError::Kernel)?;
    crate::exact_revolved_line_canonicalization::canonicalize_revolved_line_surfaces(
        &mut result.topology,
        tolerance,
    )
    .map_err(StandardPartGeometryError::Kernel)?;
    Ok(result.topology)
}

fn extrude_prism(
    length: f64,
    width: f64,
    height: f64,
    tolerance: f32,
) -> Result<BRepTopology, StandardPartGeometryError> {
    if [length, width, height]
        .into_iter()
        .any(|value| !valid_positive(value))
    {
        return Err(StandardPartGeometryError::InvalidDimensions);
    }
    let region = ExactProfileRegion {
        source_name: "standard_part_envelope".into(),
        outer: profile_loop_xy(&[
            [0.0, 0.0],
            [length as f32, 0.0],
            [length as f32, width as f32],
            [0.0, width as f32],
        ]),
        holes: Vec::new(),
    };
    crate::extrude_exact_regions(
        &[region],
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, height as f32),
        tolerance,
    )
    .map(|result| result.topology)
    .map_err(StandardPartGeometryError::Kernel)
}

fn profile_loop_xz(points: &[[f32; 2]]) -> ExactProfileLoop {
    let edges = (0..points.len())
        .map(|index| {
            let next = (index + 1) % points.len();
            let start = XYZ::new(points[index][0], 0.0, points[index][1]);
            let end = XYZ::new(points[next][0], 0.0, points[next][1]);
            ExactProfileEdge {
                source_name: format!("edge_{index}"),
                start,
                end,
                curve: CurveGeometry::Line { start, end },
                parameter_range: (0.0, 1.0),
            }
        })
        .collect();
    ExactProfileLoop {
        source_name: "standard_part_loop".into(),
        edges,
    }
}

fn profile_loop_xy(points: &[[f32; 2]]) -> ExactProfileLoop {
    let edges = (0..points.len())
        .map(|index| {
            let next = (index + 1) % points.len();
            let start = XYZ::new(points[index][0], points[index][1], 0.0);
            let end = XYZ::new(points[next][0], points[next][1], 0.0);
            ExactProfileEdge {
                source_name: format!("edge_{index}"),
                start,
                end,
                curve: CurveGeometry::Line { start, end },
                parameter_range: (0.0, 1.0),
            }
        })
        .collect();
    ExactProfileLoop {
        source_name: "standard_part_loop".into(),
        edges,
    }
}

fn valid_positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_catalog_entry_materializes_as_one_valid_exact_solid() {
        for definition in StandardPartCatalog::all() {
            let part = StandardPartGeometryFactory::materialize(definition.catalog_id, 1.0e-5)
                .unwrap_or_else(|error| panic!("{}: {error}", definition.catalog_id));
            part.topology.validate().unwrap();
            assert_eq!(part.topology.solids.len(), 1, "{}", definition.catalog_id);
            assert!(!part.topology.faces.is_empty());
        }
    }
}
