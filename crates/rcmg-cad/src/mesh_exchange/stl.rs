//! ASCII 与二进制 STL 的唯一编解码实现。

extern crate alloc;

use alloc::{
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use rcmg_core::XYZ;

use super::{
    ExchangeMesh, ExchangeMeshAttributes, ExchangeSubmesh, MeshAttributeLoss,
    MeshExchangeError, MeshExchangeMetadata, MeshExchangePayload, MeshFormat,
};

pub(crate) fn decode_binary(bytes: &[u8]) -> Result<ExchangeMesh, MeshExchangeError> {
    if bytes.len() < 84 { return Err(MeshExchangeError::Parse("二进制 STL 少于 84 字节".into())); }
    let count = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
    let expected = count.checked_mul(50).and_then(|value| value.checked_add(84)).ok_or(MeshExchangeError::IndexOverflow)?;
    if bytes.len() != expected {
        return Err(MeshExchangeError::Parse("二进制 STL 长度与三角形数量不一致".into()));
    }
    let name = core::str::from_utf8(&bytes[..80]).unwrap_or_default().trim_matches(char::from(0)).trim().to_string();
    let mut positions = Vec::with_capacity(count * 3);
    let mut normals = Vec::with_capacity(count * 3);
    let mut indices = Vec::with_capacity(count * 3);
    let mut offset = 84;
    for _ in 0..count {
        let normal = read_xyz(bytes, offset)?;
        offset += 12;
        for _ in 0..3 {
            positions.push(read_xyz(bytes, offset)?);
            normals.push(normal);
            indices.push(u32::try_from(indices.len()).map_err(|_| MeshExchangeError::IndexOverflow)?);
            offset += 12;
        }
        offset += 2;
    }
    Ok(stl_mesh(name, positions, normals, indices))
}

pub(crate) fn decode_ascii(bytes: &[u8]) -> Result<ExchangeMesh, MeshExchangeError> {
    let text = core::str::from_utf8(bytes).map_err(|_| MeshExchangeError::InvalidUtf8)?;
    let mut name = String::from("stl");
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut current_normal = XYZ::new(0.0, 0.0, 0.0);
    let mut facet_vertices = 0_usize;
    for (line_index, source) in text.lines().enumerate() {
        let mut fields = source.split_whitespace();
        match fields.next().unwrap_or_default() {
            "solid" if positions.is_empty() => {
                let value = fields.collect::<Vec<_>>().join(" ");
                if !value.is_empty() { name = value; }
            }
            "facet" => {
                if fields.next() != Some("normal") { return parse_line(line_index, "facet 缺少 normal"); }
                current_normal = XYZ::new(
                    parse_number(fields.next(), line_index)?,
                    parse_number(fields.next(), line_index)?,
                    parse_number(fields.next(), line_index)?,
                );
                facet_vertices = 0;
            }
            "vertex" => {
                positions.push(XYZ::new(
                    parse_number(fields.next(), line_index)?,
                    parse_number(fields.next(), line_index)?,
                    parse_number(fields.next(), line_index)?,
                ));
                normals.push(current_normal);
                facet_vertices += 1;
            }
            "endfacet" if facet_vertices != 3 => return parse_line(line_index, "每个 facet 必须恰有三个顶点"),
            _ => {}
        }
    }
    if positions.len() % 3 != 0 { return Err(MeshExchangeError::Parse("ASCII STL 三角形不完整".into())); }
    let indices = (0..positions.len())
        .map(|index| u32::try_from(index).map_err(|_| MeshExchangeError::IndexOverflow))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(stl_mesh(name, positions, normals, indices))
}

pub(crate) fn encode_ascii(mesh: &ExchangeMesh) -> Result<MeshExchangePayload, MeshExchangeError> {
    let name = single_line(&mesh.name);
    let mut output = format!("solid {name}\n");
    for triangle in mesh.indices.as_chunks::<3>().0 {
        let points = triangle_points(mesh, triangle);
        let normal = triangle_normal(points);
        output.push_str(&format!("  facet normal {} {} {}\n    outer loop\n", normal.x, normal.y, normal.z));
        for point in points { output.push_str(&format!("      vertex {} {} {}\n", point.x, point.y, point.z)); }
        output.push_str("    endloop\n  endfacet\n");
    }
    output.push_str(&format!("endsolid {name}\n"));
    Ok(payload(mesh, MeshFormat::StlAscii, output.into_bytes()))
}

pub(crate) fn encode_binary(mesh: &ExchangeMesh) -> Result<MeshExchangePayload, MeshExchangeError> {
    let count = u32::try_from(mesh.triangle_count()).map_err(|_| MeshExchangeError::IndexOverflow)?;
    let mut output = Vec::with_capacity(84 + mesh.triangle_count() * 50);
    let mut header = [0_u8; 80];
    let name = single_line(&mesh.name);
    let copy = name.len().min(80);
    header[..copy].copy_from_slice(&name.as_bytes()[..copy]);
    output.extend_from_slice(&header);
    output.extend_from_slice(&count.to_le_bytes());
    for triangle in mesh.indices.as_chunks::<3>().0 {
        let points = triangle_points(mesh, triangle);
        append_xyz(&mut output, triangle_normal(points));
        for point in points { append_xyz(&mut output, point); }
        output.extend_from_slice(&0_u16.to_le_bytes());
    }
    Ok(payload(mesh, MeshFormat::StlBinary, output))
}

/// 判断 STL 数据应按二进制还是 ASCII 解析。
pub fn detect_stl_format(bytes: &[u8]) -> MeshFormat {
    if bytes.len() >= 84 {
        let count = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
        if count.checked_mul(50).and_then(|value| value.checked_add(84)) == Some(bytes.len()) {
            return MeshFormat::StlBinary;
        }
    }
    MeshFormat::StlAscii
}

fn stl_mesh(name: String, positions: Vec<XYZ<f32>>, normals: Vec<XYZ<f32>>, indices: Vec<u32>) -> ExchangeMesh {
    let count = indices.len() as u32;
    let name = if name.is_empty() { String::from("stl") } else { name };
    ExchangeMesh {
        name: name.clone(),
        positions,
        attributes: ExchangeMeshAttributes { normals: Some(normals), ..ExchangeMeshAttributes::default() },
        indices,
        submeshes: vec![ExchangeSubmesh { name: "solid".into(), index_start: 0, index_count: count, material: None }],
        metadata: MeshExchangeMetadata { source_name: Some(name), ..MeshExchangeMetadata::default() },
        ..ExchangeMesh::default()
    }
}

fn payload(mesh: &ExchangeMesh, format: MeshFormat, bytes: Vec<u8>) -> MeshExchangePayload {
    let mut metadata = mesh.metadata.clone();
    metadata.format = Some(format);
    let mut losses = metadata.losses.iter().copied().collect::<BTreeSet<_>>();
    losses.extend([MeshAttributeLoss::Unit, MeshAttributeLoss::ApproximationError]);
    if mesh.attributes.normals.is_some() { losses.insert(MeshAttributeLoss::Normals); }
    if mesh.attributes.tex_coords.is_some() { losses.insert(MeshAttributeLoss::TexCoords); }
    if mesh.attributes.colors.is_some() { losses.insert(MeshAttributeLoss::Colors); }
    if !mesh.materials.is_empty() { losses.insert(MeshAttributeLoss::Materials); }
    if mesh.submeshes.len() > 1 { losses.insert(MeshAttributeLoss::Submeshes); }
    metadata.losses = losses.into_iter().collect();
    MeshExchangePayload { bytes, media_type: "model/stl", extension: "stl", attachments: Vec::new(), metadata }
}

fn read_xyz(bytes: &[u8], offset: usize) -> Result<XYZ<f32>, MeshExchangeError> {
    if offset + 12 > bytes.len() { return Err(MeshExchangeError::Parse("STL 坐标数据截断".into())); }
    Ok(XYZ::new(read_f32(bytes, offset), read_f32(bytes, offset + 4), read_f32(bytes, offset + 8)))
}

fn read_f32(bytes: &[u8], offset: usize) -> f32 {
    f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

fn append_xyz(output: &mut Vec<u8>, point: XYZ<f32>) {
    output.extend_from_slice(&point.x.to_le_bytes());
    output.extend_from_slice(&point.y.to_le_bytes());
    output.extend_from_slice(&point.z.to_le_bytes());
}

fn triangle_points(mesh: &ExchangeMesh, triangle: &[u32]) -> [XYZ<f32>; 3] {
    [
        mesh.positions[triangle[0] as usize],
        mesh.positions[triangle[1] as usize],
        mesh.positions[triangle[2] as usize],
    ]
}

fn triangle_normal(points: [XYZ<f32>; 3]) -> XYZ<f32> {
    let value = (points[1] - points[0]).cross(points[2] - points[0]);
    let length = value.length();
    if length > 1.0e-20 { value / length } else { XYZ::new(0.0, 0.0, 0.0) }
}

fn parse_number(value: Option<&str>, line: usize) -> Result<f32, MeshExchangeError> {
    value.and_then(|value| value.parse::<f32>().ok()).filter(|value| value.is_finite())
        .ok_or_else(|| MeshExchangeError::Parse(format!("第 {} 行包含无效坐标", line + 1)))
}

fn parse_line<T>(line: usize, message: &str) -> Result<T, MeshExchangeError> {
    Err(MeshExchangeError::Parse(format!("第 {} 行: {message}", line + 1)))
}

fn single_line(value: &str) -> String {
    value.chars().map(|character| if character == '\r' || character == '\n' { ' ' } else { character }).collect()
}
