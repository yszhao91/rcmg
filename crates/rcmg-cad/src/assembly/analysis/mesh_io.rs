//! 外部与嵌入式零件网格读取。

use alloc::vec::Vec;
use rcmg_core::XYZ;

use crate::assembly::{AssemblyError, AssemblyResult, PartFormat};
use crate::mesh_exchange::{
    MeshExchangeOptions, MeshFormat, decode_mesh, detect_stl_format,
};
use super::InterferenceChecker;

impl InterferenceChecker {    /// 从文件加载网格数据（静态方法）
    pub(super) fn load_mesh_from_file_static(
        path: &str,
        format: PartFormat,
    ) -> AssemblyResult<(Vec<XYZ>, Vec<u32>)> {
        match format {
            PartFormat::OBJ | PartFormat::STL => load_standard_mesh(path, format),
            PartFormat::STEP => Err(AssemblyError::UnsupportedOperation(
                "STEP loading not yet implemented".into(),
            )),
            PartFormat::IGES => Err(AssemblyError::UnsupportedOperation(
                "IGES loading not yet implemented".into(),
            )),
            PartFormat::Native | PartFormat::Unknown => Err(AssemblyError::UnsupportedOperation(
                format!("Unsupported file format: {:?}", format),
            )),
        }
    }

    /// 从内部数据加载网格（静态方法）
    pub(super) fn load_mesh_from_data_static(data: &[u8]) -> AssemblyResult<(Vec<XYZ>, Vec<u32>)> {
        // 使用简单的二进制格式：
        // [vertex_count: u32][vertices: [f32; vertex_count * 3]][index_count: u32][indices: [u32; index_count]]

        if data.len() < 8 {
            return Err(AssemblyError::IoError(
                "Invalid mesh data: too short".into(),
            ));
        }

        let mut offset = 0;

        // 读取顶点数量
        let vertex_count = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
        offset += 4;

        // 读取顶点数据
        let vertex_bytes = vertex_count * 12; // 每个顶点 3 个 f32
        if offset + vertex_bytes > data.len() {
            return Err(AssemblyError::IoError(
                "Invalid mesh data: vertex data truncated".into(),
            ));
        }

        let mut vertices = Vec::with_capacity(vertex_count);
        for i in 0..vertex_count {
            let base = offset + i * 12;
            let x =
                f32::from_le_bytes([data[base], data[base + 1], data[base + 2], data[base + 3]]);
            let y = f32::from_le_bytes([
                data[base + 4],
                data[base + 5],
                data[base + 6],
                data[base + 7],
            ]);
            let z = f32::from_le_bytes([
                data[base + 8],
                data[base + 9],
                data[base + 10],
                data[base + 11],
            ]);
            vertices.push(XYZ::new(x, y, z));
        }
        offset += vertex_bytes;

        // 读取索引数量
        if offset + 4 > data.len() {
            return Err(AssemblyError::IoError(
                "Invalid mesh data: index count missing".into(),
            ));
        }
        let index_count = u32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ]) as usize;
        offset += 4;

        // 读取索引数据
        let index_bytes = index_count * 4;
        if offset + index_bytes > data.len() {
            return Err(AssemblyError::IoError(
                "Invalid mesh data: index data truncated".into(),
            ));
        }

        let mut indices = Vec::with_capacity(index_count);
        for i in 0..index_count {
            let base = offset + i * 4;
            let idx =
                u32::from_le_bytes([data[base], data[base + 1], data[base + 2], data[base + 3]]);
            indices.push(idx);
        }

        Ok((vertices, indices))
    }


}

fn load_standard_mesh(path: &str, format: PartFormat) -> AssemblyResult<(Vec<XYZ>, Vec<u32>)> {
    let data = std::fs::read(path)
        .map_err(|error| AssemblyError::IoError(format!("Failed to read mesh file: {error}")))?;
    let mesh_format = match format {
        PartFormat::OBJ => MeshFormat::Obj,
        PartFormat::STL => detect_stl_format(&data),
        _ => unreachable!("only OBJ/STL are routed to the standard mesh decoder"),
    };
    let mesh = decode_mesh(&data, &[], mesh_format, MeshExchangeOptions::default())
        .map_err(|error| AssemblyError::IoError(format!("Failed to decode mesh: {error}")))?;
    Ok((mesh.positions, mesh.indices))
}
