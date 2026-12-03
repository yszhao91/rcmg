//! 装配组件分析网格的统一装载、定义级缓存与世界变换。

use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_core::XYZ;

use crate::assembly::{
    Assembly, AssemblyError, AssemblyResult, ComponentId, PartId, PartReference,
};

use super::InterferenceChecker;

type LocalMesh = (Vec<XYZ>, Vec<u32>);

/// 装配分析网格的离散策略。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AssemblyAnalysisMeshOptions {
    /// 目录精确件采用的场景尺度；`None` 保持拓扑库默认离散精度。
    pub catalog_tessellation_extent: Option<f32>,
}

impl AssemblyAnalysisMeshOptions {
    fn validate(self) -> AssemblyResult<Self> {
        if self
            .catalog_tessellation_extent
            .is_some_and(|extent| !extent.is_finite() || extent <= 0.0)
        {
            return Err(AssemblyError::Other(
                "目录零件分析离散尺度必须是有限正数".into(),
            ));
        }
        Ok(self)
    }
}

pub(super) struct ComponentAnalysisMesh {
    pub component_id: ComponentId,
    pub vertices: Vec<XYZ>,
    pub indices: Vec<u32>,
}

pub(super) fn collect_component_meshes(
    assembly: &Assembly,
    options: AssemblyAnalysisMeshOptions,
) -> AssemblyResult<Vec<ComponentAnalysisMesh>> {
    let options = options.validate()?;
    let mut definitions = BTreeMap::<PartId, LocalMesh>::new();
    let mut result = Vec::new();
    for (component_id, component) in assembly.components_iter() {
        if assembly.is_component_effectively_suppressed(component.id) || component.is_reference {
            continue;
        }
        let (local_vertices, indices) = match definitions.entry(component.part_id) {
            alloc::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            alloc::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(load_part_mesh(assembly, component.part_id, options)?)
            }
        };
        let world = assembly.get_component_world_transform(*component_id)?;
        let vertices = local_vertices
            .iter()
            .copied()
            .map(|point| world.transform_point(point))
            .collect();
        result.push(ComponentAnalysisMesh {
            component_id: *component_id,
            vertices,
            indices: indices.clone(),
        });
    }
    Ok(result)
}

fn load_part_mesh(
    assembly: &Assembly,
    part_id: PartId,
    options: AssemblyAnalysisMeshOptions,
) -> AssemblyResult<LocalMesh> {
    let part = assembly
        .get_part_reference(part_id)
        .ok_or(AssemblyError::InvalidPartReference(part_id))?;
    match part {
        PartReference::Catalog { catalog_id } => load_catalog_mesh(catalog_id, options),
        PartReference::External { path, format } => {
            InterferenceChecker::load_mesh_from_file_static(path, *format)
        }
        PartReference::Internal { data } => InterferenceChecker::load_mesh_from_data_static(data),
        PartReference::Parametric {
            generator,
            parameters,
        } => InterferenceChecker::generate_mesh_from_parameters_static(generator, parameters),
    }
}

fn load_catalog_mesh(
    catalog_id: &str,
    options: AssemblyAnalysisMeshOptions,
) -> AssemblyResult<LocalMesh> {
    let part = crate::standard_parts::StandardPartGeometryFactory::materialize(catalog_id, 1.0e-5)
        .map_err(|error| AssemblyError::Other(alloc::format!("{error}")))?;
    let tessellation = options
        .catalog_tessellation_extent
        .map_or_else(rcmg_topo::TessellationOptions::default, |extent| {
            rcmg_topo::TessellationOptions::for_viewport_extent(extent)
        });
    let mesh = rcmg_topo::tessellate_brep(&part.topology, tessellation).map_err(|error| {
        AssemblyError::Other(alloc::format!("目录零件分析网格化失败: {error:?}"))
    })?;
    let mut indices = Vec::with_capacity(mesh.triangles.len() * 3);
    for triangle in mesh.triangles {
        for index in triangle {
            indices.push(
                u32::try_from(index)
                    .map_err(|_| AssemblyError::Other("目录零件网格索引超过 u32".into()))?,
            );
        }
    }
    Ok((mesh.vertices, indices))
}
