//! 稳定 ID 分配与当前稠密映射，禁止数组序号冒充持久身份。

use alloc::{collections::BTreeSet, string::String, vec::Vec};

use super::DirectBodySourceError as Error;
use super::types::*;

pub(super) fn build(source: &DirectBodySource) -> Result<DirectBodyIndex, Error> {
    let mut output = DirectBodyIndex::new();
    for (kind, ids) in tables(source) {
        for (index, id) in ids.into_iter().enumerate() {
            validate_id(id)?;
            if output
                .insert(id.into(), DirectBodyLocation { kind, index })
                .is_some()
            {
                return Err(Error::InvalidStableId(id.into()));
            }
        }
    }
    Ok(output)
}

pub(super) fn locate(
    index: &DirectBodyIndex,
    id: &str,
    kind: DirectBodyElementKind,
) -> Result<usize, Error> {
    index
        .get(id)
        .filter(|location| location.kind == kind)
        .map(|location| location.index)
        .ok_or_else(|| Error::MissingReference(id.into()))
}

pub(super) fn allocate(
    count: usize,
    allocator: &mut impl FnMut() -> String,
    used: &mut BTreeSet<String>,
) -> Result<Vec<String>, Error> {
    (0..count).map(|_| allocate_one(allocator, used)).collect()
}

/// 增量编码逐项分配时不为每个拓扑元素额外申请一个单元素Vec。
pub(super) fn allocate_one(
    allocator: &mut impl FnMut() -> String,
    used: &mut BTreeSet<String>,
) -> Result<String, Error> {
    let id = allocator();
    validate_id(&id)?;
    if !used.insert(id.clone()) {
        Err(Error::InvalidStableId(id))
    } else {
        Ok(id)
    }
}

pub(super) fn elements(source: &DirectBodySource) -> Vec<DirectBodyElementRef> {
    tables(source)
        .into_iter()
        .flat_map(|(kind, ids)| {
            ids.into_iter().map(move |id| DirectBodyElementRef {
                kind,
                id: id.into(),
            })
        })
        .collect()
}

fn tables(source: &DirectBodySource) -> [(DirectBodyElementKind, Vec<&str>); 6] {
    use DirectBodyElementKind::*;
    [
        (
            Vertex,
            source
                .vertices
                .iter()
                .map(|value| value.id.as_str())
                .collect(),
        ),
        (
            Edge,
            source.edges.iter().map(|value| value.id.as_str()).collect(),
        ),
        (
            Loop,
            source.loops.iter().map(|value| value.id.as_str()).collect(),
        ),
        (
            Face,
            source.faces.iter().map(|value| value.id.as_str()).collect(),
        ),
        (
            Shell,
            source
                .shells
                .iter()
                .map(|value| value.id.as_str())
                .collect(),
        ),
        (
            Solid,
            source
                .solids
                .iter()
                .map(|value| value.id.as_str())
                .collect(),
        ),
    ]
}

/// 拓扑及解析支撑共用原稳定标识词法；不建立第二套ID准入。
pub(super) fn validate_id(id: &str) -> Result<(), Error> {
    if id.is_empty() || id.chars().any(char::is_control) {
        Err(Error::InvalidStableId(id.into()))
    } else {
        Ok(())
    }
}

/// 全来源稳定身份；解析支撑与拓扑共用命名空间，不能让分配器回绕到旧支撑。
pub(super) fn all_ids(source: &DirectBodySource) -> impl Iterator<Item = &str> {
    source
        .vertices
        .iter()
        .map(|v| v.id.as_str())
        .chain(source.edges.iter().map(|v| v.id.as_str()))
        .chain(source.loops.iter().map(|v| v.id.as_str()))
        .chain(source.faces.iter().map(|v| v.id.as_str()))
        .chain(source.shells.iter().map(|v| v.id.as_str()))
        .chain(source.solids.iter().map(|v| v.id.as_str()))
        .chain(
            source
                .analytic_curves
                .iter()
                .flatten()
                .map(|v| v.id.as_str()),
        )
        .chain(
            source
                .plane_supports
                .iter()
                .flatten()
                .map(|v| v.id.as_str()),
        )
}
