//! IGES 目录记录与参数记录解析调度。

use alloc::{format, vec::Vec};
use rcmg_core::{RcmgError, Result, XYZ};

use super::{IgesEntity, IgesFile};

impl IgesFile {
    /// 从字符串解析 IGES 文件
    pub fn parse(content: &str) -> Result<Self> {
        let records = crate::iges_lex::parse_records(content)?;
        let mut file = Self::new();
        file.header = records.start_text;
        file.global = crate::iges_global::parse_global(&records.global_text)?;
        for entry in records.directory {
            file.directory_metadata.insert(
                entry.sequence,
                super::IgesDirectoryMetadata {
                    level: entry.level,
                    label: entry.label.clone(),
                },
            );
            if let Some(reference) = entry.transformation_pointer {
                file.transformation_references.insert(entry.sequence, reference);
            }
            file.parse_entity(
                entry.entity_type, entry.form_number, entry.sequence, &entry.parameter_data,
            )?;
        }
        Ok(file)
    }

    /// 解析单个实体
    fn parse_entity(
        &mut self,
        entity_type: i32,
        form_number: i32,
        sequence: i32,
        param_data: &str,
    ) -> Result<()> {
        // 移除末尾的分号
        let data = param_data.trim_end_matches(self.global.record_delimiter);
        let params: Vec<&str> = data.split(self.global.parameter_delimiter).map(str::trim).collect();
        let minimum = match entity_type {
            100 => Some(8),
            108 => Some(5),
            110 => Some(7),
            116 => Some(4),
            192 | 194 => Some(8),
            196 => Some(5),
            198 => Some(9),
            _ => None,
        };
        if minimum.is_some_and(|required| params.len() < required) {
            return Err(RcmgError::ParseError(format!(
                "IGES Type {entity_type} 参数不足：需要至少 {} 个，实际 {} 个",
                minimum.unwrap_or_default(), params.len(),
            )));
        }

        match entity_type {
            124 => {
                let transformation = crate::iges_transform::parse_transformation(&params)?;
                self.transformations.insert(sequence, transformation);
            }
            104 => {
                let conic = crate::iges_conic::parse_conic(sequence, &params)?;
                self.entities.insert(sequence, IgesEntity::ConicArc(conic));
            }
            100 => {
                // Circular Arc
                if params.len() >= 8 {
                    let z = Self::parse_float(params[1])?;
                    let center = XYZ::new(
                        Self::parse_float(params[2])?,
                        Self::parse_float(params[3])?,
                        z,
                    );
                    let start = XYZ::new(
                        Self::parse_float(params[4])?,
                        Self::parse_float(params[5])?,
                        z,
                    );
                    let end = XYZ::new(
                        Self::parse_float(params[6])?,
                        Self::parse_float(params[7])?,
                        z,
                    );
                    self.add_circular_arc(sequence, center, start, end);
                }
            }
            108 => {
                // Plane
                if params.len() >= 5 {
                    let a = Self::parse_float(params[1])?;
                    let b = Self::parse_float(params[2])?;
                    let c = Self::parse_float(params[3])?;
                    let d = Self::parse_float(params[4])?;
                    let boundary = if params.len() > 5 {
                        Self::parse_int(params[5]).ok()
                    } else {
                        None
                    };
                    self.add_plane(sequence, a, b, c, d, boundary);
                }
            }
            110 => {
                // Line
                if params.len() >= 7 {
                    let start = XYZ::new(
                        Self::parse_float(params[1])?,
                        Self::parse_float(params[2])?,
                        Self::parse_float(params[3])?,
                    );
                    let end = XYZ::new(
                        Self::parse_float(params[4])?,
                        Self::parse_float(params[5])?,
                        Self::parse_float(params[6])?,
                    );
                    self.add_line(sequence, start, end);
                }
            }
            116 => {
                // Point
                if params.len() >= 4 {
                    let coords = XYZ::new(
                        Self::parse_float(params[1])?,
                        Self::parse_float(params[2])?,
                        Self::parse_float(params[3])?,
                    );
                    self.add_point(sequence, coords);
                }
            }
            126 => {
                // NURBS Curve
                self.parse_nurbs_curve(sequence, &params)?;
            }
            128 => {
                // NURBS Surface
                self.parse_nurbs_surface(sequence, &params)?;
            }
            192 => {
                // Cylindrical Surface
                if params.len() >= 8 {
                    let axis_point = XYZ::new(
                        Self::parse_float(params[1])?,
                        Self::parse_float(params[2])?,
                        Self::parse_float(params[3])?,
                    );
                    let axis_direction = XYZ::new(
                        Self::parse_float(params[4])?,
                        Self::parse_float(params[5])?,
                        Self::parse_float(params[6])?,
                    );
                    let radius = Self::parse_float(params[7])?;
                    self.add_cylindrical_surface(sequence, axis_point, axis_direction, radius);
                }
            }
            194 => {
                // Conical Surface
                if params.len() >= 8 {
                    let apex = XYZ::new(
                        Self::parse_float(params[1])?,
                        Self::parse_float(params[2])?,
                        Self::parse_float(params[3])?,
                    );
                    let axis_direction = XYZ::new(
                        Self::parse_float(params[4])?,
                        Self::parse_float(params[5])?,
                        Self::parse_float(params[6])?,
                    );
                    let semi_angle = Self::parse_float(params[7])?;
                    self.add_conical_surface(sequence, apex, axis_direction, semi_angle);
                }
            }
            196 => {
                // Spherical Surface
                if params.len() >= 5 {
                    let center = XYZ::new(
                        Self::parse_float(params[1])?,
                        Self::parse_float(params[2])?,
                        Self::parse_float(params[3])?,
                    );
                    let radius = Self::parse_float(params[4])?;
                    self.add_spherical_surface(sequence, center, radius);
                }
            }
            198 if params.len() >= 9 => {
                // Toroidal Surface
                let center = XYZ::new(
                    Self::parse_float(params[1])?,
                    Self::parse_float(params[2])?,
                    Self::parse_float(params[3])?,
                );
                let axis_direction = XYZ::new(
                    Self::parse_float(params[4])?,
                    Self::parse_float(params[5])?,
                    Self::parse_float(params[6])?,
                );
                let major_radius = Self::parse_float(params[7])?;
                let minor_radius = Self::parse_float(params[8])?;
                self.add_toroidal_surface(
                    sequence,
                    center,
                    axis_direction,
                    major_radius,
                    minor_radius,
                );
            }
            186 | 502 | 504 | 508 | 510 | 514 => {
                let entity = crate::iges_topology_entities::parse(
                    entity_type, form_number, sequence, &params,
                )?;
                self.entities.insert(sequence, entity);
            }
            _ => {
                // Unsupported entity type - skip
            }
        }

        Ok(())
    }
}
