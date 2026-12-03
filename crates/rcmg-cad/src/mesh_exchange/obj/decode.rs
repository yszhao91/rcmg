//! OBJ 文本解析与规范三角网格构建。

extern crate alloc;

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec::Vec,
};
use rcmg_core::{XY, XYZ};

use super::{ObjCorner, ObjDocument, ObjPolygon, mtl};
use crate::mesh_exchange::{
    ExchangeMaterial, ExchangeMesh, ExchangeMeshAttributes, ExchangeSubmesh,
    MeshAttributeLoss, MeshExchangeAttachment, MeshExchangeError, MeshExchangeMetadata,
};

pub(crate) fn parse_document(bytes: &[u8]) -> Result<ObjDocument, MeshExchangeError> {
    let text = core::str::from_utf8(bytes).map_err(|_| MeshExchangeError::InvalidUtf8)?;
    let mut document = ObjDocument::default();
    let mut group = String::from("default");
    let mut material = None;
    for (line_index, source) in text.lines().enumerate() {
        let line = source.split('#').next().unwrap_or_default().trim();
        if line.is_empty() { continue; }
        let mut fields = line.split_whitespace();
        let command = fields.next().unwrap_or_default();
        let values: Vec<&str> = fields.collect();
        let result = match command {
            "v" => parse_position(&mut document, &values),
            "vt" => parse_tex_coord(&mut document, &values),
            "vn" => parse_normal(&mut document, &values),
            "o" => { document.name = values.join(" "); Ok(()) }
            "g" => { group = nonempty_name(&values.join(" "), "default"); Ok(()) }
            "usemtl" => { material = Some(values.join(" ")).filter(|value| !value.is_empty()); Ok(()) }
            "f" => parse_polygon(&mut document, &values, &group, material.as_deref()),
            _ => Ok(()),
        };
        result.map_err(|error| MeshExchangeError::Parse(alloc::format!("第 {} 行: {error}", line_index + 1)))?;
    }
    Ok(document)
}

pub(crate) fn referenced_attachment_names(
    bytes: &[u8],
) -> Result<Vec<String>, MeshExchangeError> {
    let text = core::str::from_utf8(bytes).map_err(|_| MeshExchangeError::InvalidUtf8)?;
    let mut names = Vec::new();
    for source in text.lines() {
        let line = source.split('#').next().unwrap_or_default().trim();
        let mut fields = line.split_whitespace();
        if fields.next() != Some("mtllib") {
            continue;
        }
        for name in fields {
            let name = name.to_string();
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    Ok(names)
}

pub(crate) fn decode(
    bytes: &[u8],
    attachments: &[MeshExchangeAttachment],
) -> Result<ExchangeMesh, MeshExchangeError> {
    let document = parse_document(bytes)?;
    let mut materials = mtl::decode_attachments(attachments)?;
    let mut material_indices = materials.iter().enumerate()
        .map(|(index, material)| (material.name.clone(), index as u32))
        .collect::<BTreeMap<_, _>>();
    for polygon in &document.polygons {
        if let Some(name) = &polygon.material && !material_indices.contains_key(name) {
            let index = materials.len() as u32;
            material_indices.insert(name.clone(), index);
            materials.push(ExchangeMaterial::named(name.clone()));
        }
    }
    canonicalize(document, materials, &material_indices)
}

fn canonicalize(
    document: ObjDocument,
    materials: Vec<ExchangeMaterial>,
    material_indices: &BTreeMap<String, u32>,
) -> Result<ExchangeMesh, MeshExchangeError> {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut tex_coords = Vec::new();
    let mut colors = Vec::new();
    let mut has_normal = false;
    let mut missing_normal = false;
    let mut has_tex_coord = false;
    let mut missing_tex_coord = false;
    let mut has_color = false;
    let mut missing_color = false;
    let mut vertex_map = BTreeMap::new();
    let mut indices = Vec::new();
    let mut submeshes = Vec::new();
    let mut active: Option<(String, Option<u32>, u32)> = None;
    for polygon in &document.polygons {
        if polygon.corners.len() < 3 {
            return Err(MeshExchangeError::Parse("OBJ 面少于三个顶点".into()));
        }
        let material = polygon.material.as_ref().and_then(|name| material_indices.get(name).copied());
        begin_submesh(&mut active, &mut submeshes, &polygon.group, material, indices.len())?;
        let mut face = Vec::with_capacity(polygon.corners.len());
        for corner in &polygon.corners {
            let key = (corner.position, corner.tex_coord, corner.normal);
            let index = if let Some(&index) = vertex_map.get(&key) {
                index
            } else {
                let index = u32::try_from(positions.len()).map_err(|_| MeshExchangeError::IndexOverflow)?;
                positions.push(document.positions[corner.position]);
                push_optional(&mut normals, corner.normal.map(|value| document.normals[value]), XYZ::new(0.0, 0.0, 0.0), &mut has_normal, &mut missing_normal);
                push_optional(&mut tex_coords, corner.tex_coord.map(|value| document.tex_coords[value]), XY::new(0.0, 0.0), &mut has_tex_coord, &mut missing_tex_coord);
                push_optional(&mut colors, document.colors[corner.position], [1.0; 4], &mut has_color, &mut missing_color);
                vertex_map.insert(key, index);
                index
            };
            face.push(index);
        }
        for offset in 1..face.len() - 1 {
            indices.extend_from_slice(&[face[0], face[offset], face[offset + 1]]);
        }
    }
    finish_submesh(active, &mut submeshes, indices.len())?;
    let sparse = (has_normal && missing_normal) || (has_tex_coord && missing_tex_coord) || (has_color && missing_color);
    let mut losses = Vec::new();
    if sparse { losses.push(MeshAttributeLoss::SparseAttributes); }
    let name = nonempty_name(&document.name, "obj");
    Ok(ExchangeMesh {
        name: name.clone(),
        positions,
        attributes: ExchangeMeshAttributes {
            normals: has_normal.then_some(normals),
            tex_coords: has_tex_coord.then_some(tex_coords),
            colors: has_color.then_some(colors),
        },
        indices,
        submeshes,
        materials,
        metadata: MeshExchangeMetadata { source_name: Some(name), losses, ..MeshExchangeMetadata::default() },
    })
}

fn parse_position(document: &mut ObjDocument, values: &[&str]) -> Result<(), String> {
    if values.len() < 3 { return Err("顶点坐标不足".into()); }
    document.positions.push(XYZ::new(number(values[0])?, number(values[1])?, number(values[2])?));
    let color = if values.len() >= 6 {
        Some([number(values[3])?, number(values[4])?, number(values[5])?, values.get(6).map_or(Ok(1.0), |value| number(value))?])
    } else { None };
    document.colors.push(color);
    Ok(())
}

fn parse_tex_coord(document: &mut ObjDocument, values: &[&str]) -> Result<(), String> {
    if values.len() < 2 { return Err("纹理坐标不足".into()); }
    document.tex_coords.push(XY::new(number(values[0])?, number(values[1])?));
    Ok(())
}

fn parse_normal(document: &mut ObjDocument, values: &[&str]) -> Result<(), String> {
    if values.len() < 3 { return Err("法线坐标不足".into()); }
    document.normals.push(XYZ::new(number(values[0])?, number(values[1])?, number(values[2])?));
    Ok(())
}

fn parse_polygon(document: &mut ObjDocument, values: &[&str], group: &str, material: Option<&str>) -> Result<(), String> {
    let mut corners = Vec::with_capacity(values.len());
    for value in values {
        let mut fields = value.split('/');
        let position = index(fields.next().unwrap_or_default(), document.positions.len())?;
        let tex_coord = optional_index(fields.next(), document.tex_coords.len())?;
        let normal = optional_index(fields.next(), document.normals.len())?;
        corners.push(ObjCorner { position, tex_coord, normal });
    }
    document.polygons.push(ObjPolygon { corners, group: group.into(), material: material.map(str::to_string) });
    Ok(())
}

fn optional_index(value: Option<&str>, count: usize) -> Result<Option<usize>, String> {
    value.filter(|value| !value.is_empty()).map(|value| index(value, count)).transpose()
}

fn index(value: &str, count: usize) -> Result<usize, String> {
    let parsed = value.parse::<i64>().map_err(|_| alloc::format!("无效索引 {value}"))?;
    let resolved = if parsed > 0 { parsed - 1 } else if parsed < 0 { count as i64 + parsed } else { -1 };
    if resolved < 0 || resolved as usize >= count {
        Err(alloc::format!("索引 {value} 越界"))
    } else {
        Ok(resolved as usize)
    }
}

fn number(value: &str) -> Result<f32, String> {
    value.parse::<f32>().ok().filter(|value| value.is_finite()).ok_or_else(|| alloc::format!("无效浮点数 {value}"))
}

fn nonempty_name(value: &str, fallback: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() { fallback.into() } else { trimmed.into() }
}

fn push_optional<T: Copy>(target: &mut Vec<T>, value: Option<T>, fallback: T, present: &mut bool, missing: &mut bool) {
    *present |= value.is_some();
    *missing |= value.is_none();
    target.push(value.unwrap_or(fallback));
}

fn begin_submesh(
    active: &mut Option<(String, Option<u32>, u32)>,
    output: &mut Vec<ExchangeSubmesh>,
    name: &str,
    material: Option<u32>,
    index_count: usize,
) -> Result<(), MeshExchangeError> {
    let start = u32::try_from(index_count).map_err(|_| MeshExchangeError::IndexOverflow)?;
    if active.as_ref().is_some_and(|(old_name, old_material, _)| old_name != name || *old_material != material) {
        finish_submesh(active.take(), output, index_count)?;
    }
    if active.is_none() { *active = Some((name.into(), material, start)); }
    Ok(())
}

fn finish_submesh(
    active: Option<(String, Option<u32>, u32)>,
    output: &mut Vec<ExchangeSubmesh>,
    index_count: usize,
) -> Result<(), MeshExchangeError> {
    if let Some((name, material, start)) = active {
        let end = u32::try_from(index_count).map_err(|_| MeshExchangeError::IndexOverflow)?;
        output.push(ExchangeSubmesh { name, index_start: start, index_count: end - start, material });
    }
    Ok(())
}
