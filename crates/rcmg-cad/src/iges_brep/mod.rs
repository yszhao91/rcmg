//! IGES B-Rep 拓扑到当前 RCMG 精确拓扑的身份保持适配。

mod geometry;
mod pcurve;
mod topology;

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use rcmg_core::{RcmgError, Result};
use rcmg_topo::{BRepTopology, EdgeId, FaceId, ShellId, VertexId};

use crate::iges::{IgesEntity, IgesFile, IgesTransformation};

/// IGES 列表实体及其中一个 1-based 子元素的稳定引用。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct IgesSubentityRef {
    /// Type 502 或 Type 504 Directory Entry 序号。
    pub entity: i32,
    /// 列表中的 1-based 子索引。
    pub index: usize,
}

/// IGES 精确拓扑及来源映射。
#[derive(Debug, Clone)]
pub struct IgesBrepImport {
    /// 当前 RCMG 权威精确拓扑。
    pub topology: BRepTopology,
    /// IGES 来源到拓扑元素的稳定映射。
    pub provenance: IgesBrepProvenance,
}

/// IGES Directory Entry 与列表子元素到拓扑 ID 的映射。
#[derive(Debug, Clone, Default)]
pub struct IgesBrepProvenance {
    /// Type 502 子顶点到 RCMG 顶点。
    pub vertices: BTreeMap<IgesSubentityRef, VertexId>,
    /// Type 504 子边到 RCMG 边。
    pub edges: BTreeMap<IgesSubentityRef, EdgeId>,
    /// Type 510 面到 RCMG 面。
    pub faces: BTreeMap<i32, FaceId>,
    /// Type 514 壳到 RCMG 壳。
    pub shells: BTreeMap<i32, ShellId>,
    /// Type 186 实体到 RCMG 实体索引。
    pub solids: BTreeMap<i32, usize>,
}

pub(crate) fn parse_iges_brep(file: &IgesFile) -> Result<IgesBrepImport> {
    IgesBrepBuilder::new(file).build()
}

pub(super) struct IgesBrepBuilder<'a> {
    pub(super) file: &'a IgesFile,
    pub(super) topology: BRepTopology,
    pub(super) vertices: BTreeMap<IgesSubentityRef, VertexId>,
    pub(super) edges: BTreeMap<IgesSubentityRef, EdgeId>,
    pub(super) loops: BTreeMap<(i32, bool), rcmg_topo::LoopId>,
    pub(super) faces: BTreeMap<i32, FaceId>,
    pub(super) face_directions: BTreeMap<i32, bool>,
    pub(super) shells: BTreeMap<(i32, bool), ShellId>,
    pub(super) solid_sources: BTreeMap<i32, usize>,
    pub(super) vertex_contexts: BTreeMap<IgesSubentityRef, IgesTransformation>,
    pub(super) edge_contexts: BTreeMap<IgesSubentityRef, IgesTransformation>,
    pub(super) loop_contexts: BTreeMap<(i32, bool), IgesTransformation>,
    pub(super) face_contexts: BTreeMap<i32, IgesTransformation>,
    pub(super) shell_contexts: BTreeMap<(i32, bool), IgesTransformation>,
    pub(super) solid_contexts: BTreeMap<i32, IgesTransformation>,
}

impl<'a> IgesBrepBuilder<'a> {
    fn new(file: &'a IgesFile) -> Self {
        Self {
            file, topology: BRepTopology::new(),
            vertices: BTreeMap::new(), edges: BTreeMap::new(), loops: BTreeMap::new(),
            faces: BTreeMap::new(), face_directions: BTreeMap::new(),
            shells: BTreeMap::new(), solid_sources: BTreeMap::new(),
            vertex_contexts: BTreeMap::new(), edge_contexts: BTreeMap::new(),
            loop_contexts: BTreeMap::new(), face_contexts: BTreeMap::new(),
            shell_contexts: BTreeMap::new(), solid_contexts: BTreeMap::new(),
        }
    }

    fn build(mut self) -> Result<IgesBrepImport> {
        let solids = self.file.entities().iter().filter_map(|(reference, entity)| {
            matches!(entity, IgesEntity::ManifoldSolidBrep { .. }).then_some(*reference)
        }).collect::<Vec<_>>();
        if solids.is_empty() { return Err(parse_error("IGES 文件不包含 Type 186 流形实体")); }
        for reference in solids { self.solid(reference, IgesTransformation::identity())?; }
        Ok(IgesBrepImport {
            topology: self.topology,
            provenance: IgesBrepProvenance {
                vertices: self.vertices, edges: self.edges, faces: self.faces,
                shells: self.shells.into_iter().map(|((reference, _), id)| (reference, id)).collect(),
                solids: self.solid_sources,
            },
        })
    }
}

pub(super) fn record_context<K: Ord>(
    contexts: &mut BTreeMap<K, IgesTransformation>,
    key: K,
    transform: IgesTransformation,
    label: &str,
) -> Result<()> {
    if let Some(existing) = contexts.get(&key) {
        if *existing != transform {
            return Err(parse_error(format!("IGES 共享{label}在冲突的变换上下文中重复使用")));
        }
        return Ok(());
    }
    contexts.insert(key, transform);
    Ok(())
}

pub(super) fn parse_error(message: impl Into<String>) -> RcmgError {
    RcmgError::ParseError(message.into())
}
