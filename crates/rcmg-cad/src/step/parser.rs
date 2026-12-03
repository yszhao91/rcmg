//! STEP Part 21 文本解析调度。

use alloc::{collections::BTreeMap, format, string::String, vec::Vec};
use rcmg_core::{RcmgError, Result};

use super::{StepEntity, StepFile};

impl StepFile {
    /// 从字符串解析 STEP 文件
    pub fn parse(content: &str) -> Result<Self> {
        let mut file = Self::new();
        let mut in_data_section = false;
        let mut raw_entities = BTreeMap::<i32, String>::new();

        for statement in crate::step_lex::statements(content)? {
            let line = statement.trim();
            if line.eq_ignore_ascii_case("DATA;") {
                in_data_section = true;
                continue;
            }
            if line.eq_ignore_ascii_case("ENDSEC;") {
                in_data_section = false;
                continue;
            }
            if in_data_section
                && line.starts_with('#')
            {
                if let Some((id, raw)) = raw_entity(line)? {
                    raw_entities.insert(id, raw);
                }
                if let Some((id, entity)) = Self::parse_entity(line)? {
                    file.entities.insert(id, entity);
                }
            }
        }

        file.source_entity_count = raw_entities.len();
        file.embedded_length_unit = super::units::embedded_length_unit(&raw_entities);
        file.product_name = super::units::product_name(&raw_entities);

        Ok(file)
    }

    /// 解析单个实体
    fn parse_entity(line: &str) -> Result<Option<(i32, StepEntity)>> {
        // 格式：#123 = ENTITY_TYPE(...);
        let parts: Vec<&str> = line.splitn(2, '=').collect();
        if parts.len() != 2 {
            return Ok(None);
        }

        let id_str = parts[0].trim().trim_start_matches('#');
        let id = id_str
            .parse::<i32>()
            .map_err(|_| RcmgError::ParseError(format!("Invalid entity ID: {}", id_str)))?;

        let entity_str = parts[1].trim().trim_end_matches(';');

        // 解析基础几何实体
        if let Some(entity) = Self::parse_cartesian_point(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_direction(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_vector(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_line(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_circle(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_axis2_placement_3d(entity_str)? {
            return Ok(Some((id, entity)));
        }

        // 解析 B-Rep 拓扑实体
        if let Some(entity) = Self::parse_vertex_point(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_edge_curve(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_oriented_edge(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_edge_loop(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_face_bound(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_face_outer_bound(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_advanced_face(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_closed_shell(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_open_shell(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_manifold_solid_brep(entity_str)? {
            return Ok(Some((id, entity)));
        }

        // 解析曲面实体
        if let Some(entity) = Self::parse_plane(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_cylindrical_surface(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_spherical_surface(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_conical_surface(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_toroidal_surface(entity_str)? {
            return Ok(Some((id, entity)));
        }

        // 解析 B-spline 实体
        if let Some(entity) = Self::parse_bspline_curve(entity_str)? {
            return Ok(Some((id, entity)));
        }
        if let Some(entity) = Self::parse_bspline_surface(entity_str)? {
            return Ok(Some((id, entity)));
        }

        // 忽略不支持的实体类型
        Ok(None)
    }
}

fn raw_entity(line: &str) -> Result<Option<(i32, String)>> {
    let Some((id, entity)) = line.split_once('=') else {
        return Ok(None);
    };
    let id = id
        .trim()
        .trim_start_matches('#')
        .parse::<i32>()
        .map_err(|_| RcmgError::ParseError(format!("Invalid entity ID: {id}")))?;
    Ok(Some((
        id,
        entity.trim().trim_end_matches(';').to_string(),
    )))
}
