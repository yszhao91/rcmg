//! 真实Face-Edge incidence的唯一连通分组；删边和区域装配共用，不以共点合壳。
use crate::{BRepTopology, FaceId, OrientedEdge};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use rcmg_core::disjoint_set::DisjointSet;
/// 按真实共享Edge连接的一组Face；closed只描述每边出现两次，不代替完整流形审核。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BRepFaceComponent {
    /// 输入Face身份，不按序号猜持久命名。
    pub faces: Vec<FaceId>,
    /// 有真实非退化边且每边被两张Face使用；仍须核原vertex fans/方向/体积。
    pub closed: bool,
}
/// 引用、重复Face或共享边次数无效，或投影工作超过显式预算。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BRepFaceComponentError {
    /// 原引用失效、投影Face不在输入或一边超过两次出现。
    InvalidTopology,
    /// Face与有向出现位置的总访问量超过当前预算。
    Budget,
}
/// 为真实Face子集或调用者已认证的域代表投影分组。
/// 调用者负责几何和native域；每个occurrence属于输入Face，退化边沿原政策忽略。
/// 共顶点不会union，bowtie两片不会被强塞进同一个非流形Shell。
/// 迭代器可借用原Loop或事务域，不要求复制整个BRep；本核O((F+E)log(F+E))。
pub fn partition_brep_face_incidence(
    topology: &BRepTopology,
    faces: &[FaceId],
    occurrences: impl IntoIterator<Item = (FaceId, OrientedEdge)>,
    max_entries: usize,
) -> Result<Vec<BRepFaceComponent>, BRepFaceComponentError> {
    use BRepFaceComponentError as Error;
    if faces.len() > max_entries {
        return Err(Error::Budget);
    }
    let mut slots = BTreeMap::new();
    for (slot, face) in faces.iter().enumerate() {
        if topology.faces.get(face.0).is_none() || slots.insert(face.0, slot).is_some() {
            return Err(Error::InvalidTopology);
        }
    }
    let mut count = faces.len();
    let mut incidence = BTreeMap::<usize, Vec<usize>>::new();
    for (face, use_) in occurrences {
        count = count.checked_add(1).ok_or(Error::Budget)?;
        if count > max_entries {
            return Err(Error::Budget);
        }
        if !slots.contains_key(&face.0) {
            return Err(Error::InvalidTopology);
        }
        let edge = topology
            .edges
            .get(use_.edge_id.0)
            .ok_or(Error::InvalidTopology)?;
        if !edge.degenerate {
            let uses = incidence.entry(use_.edge_id.0).or_default();
            uses.push(face.0);
            if uses.len() > 2 {
                return Err(Error::InvalidTopology);
            }
        }
    }
    let mut union = DisjointSet::with_len(faces.len());
    for uses in incidence.values() {
        if let [a, b] = uses.as_slice() {
            union
                .union(slots[a], slots[b])
                .map_err(|_| Error::InvalidTopology)?;
        }
    }
    let mut groups = BTreeMap::<usize, Vec<FaceId>>::new();
    for &face in faces {
        groups
            .entry(
                union
                    .find(slots[&face.0])
                    .map_err(|_| Error::InvalidTopology)?,
            )
            .or_default()
            .push(face);
    }
    let mut covered = BTreeSet::new();
    let mut open = BTreeSet::new();
    for uses in incidence.values() {
        let root = union
            .find(slots[&uses[0]])
            .map_err(|_| Error::InvalidTopology)?;
        covered.insert(root);
        if uses.len() == 1 {
            open.insert(root);
        }
    }
    Ok(groups
        .into_iter()
        .map(|(root, faces)| BRepFaceComponent {
            faces,
            closed: covered.contains(&root) && !open.contains(&root),
        })
        .collect())
}
