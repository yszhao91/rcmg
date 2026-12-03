//! 精确 B-Rep 到装配分析缓存的统一桥接。

use alloc::vec::Vec;
use rcmg_topo::{BRepTopology, TessellationOptions, tessellate_brep};

use crate::assembly::{AssemblyError, AssemblyResult, PartReference};

/// 从权威精确拓扑生成可持久化的装配分析网格引用。
///
/// 返回数据只用于宽相、窄相和间隙分析；调用方仍应保留原始 B-Rep 作为
/// 建模与重新网格化的数据源。
pub fn part_reference_from_exact_topology(
    topology: &BRepTopology,
    options: TessellationOptions,
) -> AssemblyResult<PartReference> {
    let mesh = tessellate_brep(topology, options).map_err(|error| {
        AssemblyError::Other(alloc::format!("精确零件分析网格化失败: {error:?}"))
    })?;
    if mesh.vertices.is_empty() || mesh.triangles.is_empty() {
        return Err(AssemblyError::Other("精确零件分析网格不能为空".into()));
    }
    let mut indices = Vec::with_capacity(mesh.triangles.len() * 3);
    for triangle in mesh.triangles {
        for index in triangle {
            indices.push(u32::try_from(index).map_err(|_| {
                AssemblyError::Other("精确零件分析网格顶点索引超过 u32".into())
            })?);
        }
    }
    Ok(PartReference::internal(encode_mesh(&mesh.vertices, &indices)?))
}

fn encode_mesh(vertices: &[rcmg_core::XYZ<f32>], indices: &[u32]) -> AssemblyResult<Vec<u8>> {
    let vertex_count = u32::try_from(vertices.len())
        .map_err(|_| AssemblyError::Other("分析网格顶点数量超过 u32".into()))?;
    let index_count = u32::try_from(indices.len())
        .map_err(|_| AssemblyError::Other("分析网格索引数量超过 u32".into()))?;
    let capacity = 8_usize
        .checked_add(vertices.len().saturating_mul(12))
        .and_then(|value| value.checked_add(indices.len().saturating_mul(4)))
        .ok_or_else(|| AssemblyError::Other("分析网格编码大小溢出".into()))?;
    let mut bytes = Vec::with_capacity(capacity);
    bytes.extend_from_slice(&vertex_count.to_le_bytes());
    for vertex in vertices {
        bytes.extend_from_slice(&vertex.x.to_le_bytes());
        bytes.extend_from_slice(&vertex.y.to_le_bytes());
        bytes.extend_from_slice(&vertex.z.to_le_bytes());
    }
    bytes.extend_from_slice(&index_count.to_le_bytes());
    for index in indices {
        bytes.extend_from_slice(&index.to_le_bytes());
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard_parts::StandardPartGeometryFactory;

    #[test]
    fn exact_standard_part_round_trips_through_analysis_mesh_cache() {
        let bearing = StandardPartGeometryFactory::materialize("bearing.iso15.6000", 1.0e-5)
            .unwrap();
        let options = TessellationOptions::for_viewport_extent(26.0);
        for face in &bearing.topology.faces {
            rcmg_topo::tessellation::tessellate_face(&bearing.topology, face.id, options)
                .unwrap_or_else(|error| panic!("面 {:?} {:?}: {error:?}", face.id, face.surface));
        }
        let reference = part_reference_from_exact_topology(
            &bearing.topology,
            options,
        ).unwrap();
        let PartReference::Internal { data } = reference else { panic!("应生成嵌入式分析网格") };
        let (vertices, indices) = super::super::InterferenceChecker::load_mesh_from_data_static(&data)
            .unwrap();
        assert!(!vertices.is_empty());
        assert!(!indices.is_empty());
        assert_eq!(indices.len() % 3, 0);
    }
}
