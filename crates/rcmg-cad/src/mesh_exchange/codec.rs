//! 网格编解码统一调度。

use super::{
    ExchangeMesh, MeshExchangeAttachment, MeshExchangeError, MeshExchangeOptions,
    MeshExchangePayload, MeshFormat, obj, stl,
};

/// 返回主文件声明的外部附件名称；路径解析和安全策略由宿主负责。
pub fn discover_mesh_attachments(
    bytes: &[u8],
    format: MeshFormat,
) -> Result<alloc::vec::Vec<alloc::string::String>, MeshExchangeError> {
    match format {
        MeshFormat::Obj => obj::referenced_attachment_names(bytes),
        MeshFormat::StlAscii | MeshFormat::StlBinary => Ok(alloc::vec::Vec::new()),
    }
}

/// 将标准格式主文件和附件解码为统一交换网格。
pub fn decode_mesh(
    bytes: &[u8],
    attachments: &[MeshExchangeAttachment],
    format: MeshFormat,
    options: MeshExchangeOptions,
) -> Result<ExchangeMesh, MeshExchangeError> {
    let mut mesh = match format {
        MeshFormat::Obj => obj::decode(bytes, attachments)?,
        MeshFormat::StlAscii => stl::decode_ascii(bytes)?,
        MeshFormat::StlBinary => stl::decode_binary(bytes)?,
    };
    mesh.metadata.format = Some(format);
    mesh.metadata.unit = options.assumed_unit;
    mesh.metadata.max_geometric_error = options.max_geometric_error;
    mesh.validate()?;
    Ok(mesh)
}

/// 将统一交换网格编码为目标格式及其附件。
pub fn encode_mesh(mesh: &ExchangeMesh, format: MeshFormat) -> Result<MeshExchangePayload, MeshExchangeError> {
    mesh.validate()?;
    match format {
        MeshFormat::Obj => obj::encode(mesh),
        MeshFormat::StlAscii => stl::encode_ascii(mesh),
        MeshFormat::StlBinary => stl::encode_binary(mesh),
    }
}
