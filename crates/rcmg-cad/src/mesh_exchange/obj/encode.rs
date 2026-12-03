//! 统一交换网格到 OBJ/MTL 的编码。

extern crate alloc;

use alloc::{format, string::String, vec, vec::Vec};

use super::mtl;
use crate::mesh_exchange::{
    ExchangeMesh, ExchangeSubmesh, MeshAttributeLoss, MeshExchangeAttachment,
    MeshExchangeError, MeshExchangePayload, MeshFormat,
};

pub(crate) fn encode(mesh: &ExchangeMesh) -> Result<MeshExchangePayload, MeshExchangeError> {
    let mut output = format!("o {}\n", clean(&mesh.name));
    let mtl_name = format!("{}.mtl", file_stem(&mesh.name));
    if !mesh.materials.is_empty() { output.push_str(&format!("mtllib {mtl_name}\n")); }
    for (index, position) in mesh.positions.iter().enumerate() {
        output.push_str(&format!("v {} {} {}", position.x, position.y, position.z));
        if let Some(colors) = &mesh.attributes.colors {
            let color = colors[index];
            output.push_str(&format!(" {} {} {} {}", color[0], color[1], color[2], color[3]));
        }
        output.push('\n');
    }
    if let Some(tex_coords) = &mesh.attributes.tex_coords {
        for value in tex_coords { output.push_str(&format!("vt {} {}\n", value.x, value.y)); }
    }
    if let Some(normals) = &mesh.attributes.normals {
        for value in normals { output.push_str(&format!("vn {} {} {}\n", value.x, value.y, value.z)); }
    }
    let implicit;
    let submeshes = if mesh.submeshes.is_empty() {
        implicit = [ExchangeSubmesh { name: mesh.name.clone(), index_start: 0, index_count: mesh.indices.len() as u32, material: None }];
        &implicit[..]
    } else {
        &mesh.submeshes
    };
    for submesh in submeshes {
        output.push_str(&format!("g {}\n", clean(&submesh.name)));
        if let Some(material) = submesh.material {
            output.push_str(&format!("usemtl {}\n", clean(&mesh.materials[material as usize].name)));
        }
        let start = submesh.index_start as usize;
        let end = start + submesh.index_count as usize;
        for triangle in mesh.indices[start..end].as_chunks::<3>().0 {
            output.push('f');
            for &index in triangle {
                let one = index + 1;
                match (mesh.attributes.tex_coords.is_some(), mesh.attributes.normals.is_some()) {
                    (true, true) => output.push_str(&format!(" {one}/{one}/{one}")),
                    (true, false) => output.push_str(&format!(" {one}/{one}")),
                    (false, true) => output.push_str(&format!(" {one}//{one}")),
                    (false, false) => output.push_str(&format!(" {one}")),
                }
            }
            output.push('\n');
        }
    }
    let attachments = if mesh.materials.is_empty() {
        Vec::new()
    } else {
        vec![MeshExchangeAttachment { name: mtl_name, media_type: "model/mtl", bytes: mtl::encode(&mesh.materials).into_bytes() }]
    };
    let mut metadata = mesh.metadata.clone();
    metadata.format = Some(MeshFormat::Obj);
    add_loss(&mut metadata.losses, MeshAttributeLoss::Unit);
    add_loss(&mut metadata.losses, MeshAttributeLoss::ApproximationError);
    Ok(MeshExchangePayload { bytes: output.into_bytes(), media_type: "model/obj", extension: "obj", attachments, metadata })
}

fn add_loss(losses: &mut Vec<MeshAttributeLoss>, value: MeshAttributeLoss) {
    if !losses.contains(&value) { losses.push(value); }
}

fn clean(value: &str) -> String {
    value.chars().map(|character| if character == '\r' || character == '\n' { ' ' } else { character }).collect()
}

fn file_stem(value: &str) -> String {
    let cleaned = clean(value);
    let result: String = cleaned.chars().map(|character| {
        if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') { character } else { '_' }
    }).collect();
    if result.is_empty() { "mesh".into() } else { result }
}
