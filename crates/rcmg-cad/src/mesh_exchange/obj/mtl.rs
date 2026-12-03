//! OBJ 材质附件解析与编码。

extern crate alloc;

use alloc::{format, string::String, vec::Vec};

use crate::mesh_exchange::{ExchangeMaterial, MeshExchangeAttachment, MeshExchangeError};

pub(super) fn decode_attachments(attachments: &[MeshExchangeAttachment]) -> Result<Vec<ExchangeMaterial>, MeshExchangeError> {
    let mut result = Vec::new();
    for attachment in attachments.iter().filter(|item| item.name.to_ascii_lowercase().ends_with(".mtl")) {
        let text = core::str::from_utf8(&attachment.bytes).map_err(|_| MeshExchangeError::InvalidUtf8)?;
        decode(text, &mut result)?;
    }
    Ok(result)
}

fn decode(text: &str, output: &mut Vec<ExchangeMaterial>) -> Result<(), MeshExchangeError> {
    let mut current: Option<ExchangeMaterial> = None;
    for source in text.lines() {
        let line = source.split('#').next().unwrap_or_default().trim();
        if line.is_empty() { continue; }
        let mut fields = line.split_whitespace();
        let command = fields.next().unwrap_or_default();
        match command {
            "newmtl" => {
                if let Some(material) = current.take() { output.push(material); }
                current = Some(ExchangeMaterial::named(fields.collect::<Vec<_>>().join(" ")));
            }
            "Kd" => if let Some(material) = &mut current {
                let values = fields.map(number).collect::<Result<Vec<_>, _>>()?;
                if values.len() >= 3 { material.base_color[..3].copy_from_slice(&values[..3]); }
            },
            "d" => if let Some(material) = &mut current {
                material.base_color[3] = number(fields.next().unwrap_or_default())?;
            },
            "Tr" => if let Some(material) = &mut current {
                material.base_color[3] = 1.0 - number(fields.next().unwrap_or_default())?;
            },
            "map_Kd" => if let Some(material) = &mut current {
                material.diffuse_texture = Some(fields.collect::<Vec<_>>().join(" "));
            },
            _ => {}
        }
    }
    if let Some(material) = current { output.push(material); }
    Ok(())
}

pub(super) fn encode(materials: &[ExchangeMaterial]) -> String {
    let mut output = String::new();
    for material in materials {
        output.push_str(&format!("newmtl {}\nKd {} {} {}\nd {}\n", clean(&material.name), material.base_color[0], material.base_color[1], material.base_color[2], material.base_color[3]));
        if let Some(texture) = &material.diffuse_texture {
            output.push_str(&format!("map_Kd {}\n", clean(texture)));
        }
        output.push('\n');
    }
    output
}

fn number(value: &str) -> Result<f32, MeshExchangeError> {
    value.parse::<f32>().ok().filter(|value| value.is_finite())
        .ok_or_else(|| MeshExchangeError::Parse(format!("MTL 浮点数无效: {value}")))
}

fn clean(value: &str) -> String {
    value.chars().map(|character| if character == '\r' || character == '\n' { ' ' } else { character }).collect()
}
