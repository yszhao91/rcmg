//! 原Exact BRep中同壳、同参数框架的连通平面面片；不生成第二份拓扑。
use crate::{
    BRepTopology, EdgeId, EdgeOrientation, ExactParameterFaceDomain, FaceId, PCurveDomainOptions,
    ParameterFaceLocation, SurfaceGeometry, TessellatedParameterFace,
};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};

/// 平面面片的只读归属错误；不能把坏关联或不确定分类当作外部空白。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarFacePatchError {
    /// 关联、面域或壳归属无效。
    InvalidTopology,
    /// 目标不是受支持平面，或同一边的面使用关系不是简单双向流形。
    Unsupported,
    /// 表项、出现次数或本面片边数超过调用者预算。
    Budget,
    /// 不同面严格内部重叠，不能指定唯一作者面。
    AmbiguousPoint,
}

/// 只持有原Face/Edge稠密ID及原参数分类器；调用者仍须绑定同一source/修订。
///
/// 首片要求Plane原点、两轴及Face方向逐值相同，不以法线近似替代参数同域。
/// 几何求交、切边、组面仍由原Arrangement/批切/OpenFaceSplit负责。
pub struct PlanarFacePatch {
    faces: Vec<FaceId>,
    edges: Vec<EdgeId>,
    boundary_edges: Vec<EdgeId>,
    domains: Vec<TessellatedParameterFace>,
}

impl PlanarFacePatch {
    /// 从原壳的共享边关系确定目标面的连通平面面片。
    ///
    /// 先检查完整输入关联数量再分配索引；本函数不修改topology，不按坐标焊接。
    pub fn build(
        topology: &BRepTopology,
        seed: FaceId,
        options: PCurveDomainOptions,
        max_entries: usize,
        max_edges: usize,
    ) -> Result<Self, PlanarFacePatchError> {
        use PlanarFacePatchError as Error;
        let count = topology
            .loops
            .iter()
            .map(|item| item.edges.len())
            .chain(topology.shells.iter().map(|item| item.faces.len()))
            .chain(topology.faces.iter().map(|item| item.inner_loops.len()))
            .try_fold(topology.faces.len(), |n, next| n.checked_add(next))
            .ok_or(Error::Budget)?;
        if count > max_entries {
            return Err(Error::Budget);
        }
        let original = topology.faces.get(seed.0).ok_or(Error::InvalidTopology)?;
        let SurfaceGeometry::Plane(plane) = original.surface else {
            return Err(Error::Unsupported);
        };
        let mut shells = topology
            .shells
            .iter()
            .filter(|shell| shell.faces.contains(&seed));
        let shell = shells.next().ok_or(Error::InvalidTopology)?;
        if shells.next().is_some() {
            return Err(Error::InvalidTopology);
        }
        let mut uses = BTreeMap::<EdgeId, Vec<(FaceId, EdgeOrientation)>>::new();
        let mut candidates = BTreeSet::new();
        for &face in &shell.faces {
            let item = topology.faces.get(face.0).ok_or(Error::InvalidTopology)?;
            if !matches!(item.surface, SurfaceGeometry::Plane(value) if value == plane)
                || item.orientation != original.orientation
            {
                continue;
            }
            if !candidates.insert(face) {
                return Err(Error::InvalidTopology);
            }
            for id in core::iter::once(item.outer_loop).chain(item.inner_loops.iter().copied()) {
                let ring = topology.loops.get(id.0).ok_or(Error::InvalidTopology)?;
                for edge in &ring.edges {
                    if topology.edges.get(edge.edge_id.0).is_none() {
                        return Err(Error::InvalidTopology);
                    }
                    uses.entry(edge.edge_id)
                        .or_default()
                        .push((face, edge.orientation));
                }
            }
        }
        let mut adjacency = BTreeMap::<FaceId, Vec<FaceId>>::new();
        for row in uses.values() {
            match row.as_slice() {
                [_] => {}
                [(a, direction), (b, other)] if a != b && direction != other => {
                    adjacency.entry(*a).or_default().push(*b);
                    adjacency.entry(*b).or_default().push(*a);
                }
                _ => return Err(Error::Unsupported),
            }
        }
        let mut members = BTreeSet::from([seed]);
        let mut pending = alloc::vec![seed];
        while let Some(face) = pending.pop() {
            if let Some(neighbors) = adjacency.get(&face) {
                for &neighbor in neighbors {
                    if members.insert(neighbor) {
                        pending.push(neighbor);
                    }
                }
            }
        }
        let mut edges = Vec::new();
        let mut boundary_edges = Vec::new();
        for (id, rows) in uses {
            let count = rows
                .iter()
                .filter(|(face, _)| members.contains(face))
                .count();
            if count == 0 {
                continue;
            }
            edges.push(id);
            if count == 1 {
                boundary_edges.push(id);
            }
        }
        if edges.len() > max_edges {
            return Err(Error::Budget);
        }
        let faces = members.into_iter().collect::<Vec<_>>();
        let domains = faces
            .iter()
            .map(|&face| {
                ExactParameterFaceDomain::from_topology(topology, face)
                    .and_then(|domain| domain.tessellate(options))
                    .map_err(|_| Error::InvalidTopology)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            faces,
            edges,
            boundary_edges,
            domains,
        })
    }

    /// 同一面片中原Face集合；不包含只在空间中重合的独立壳或独立来源。
    pub fn faces(&self) -> &[FaceId] {
        &self.faces
    }

    /// 面片全部真实边；共享分隔边按原EdgeId去重，不丢外边界。
    pub fn edges(&self) -> &[EdgeId] {
        &self.edges
    }

    /// 只有一次本面片使用的外部边界；不能因相邻面存在就将它视作可跨越内边。
    pub fn boundary_edges(&self) -> &[EdgeId] {
        &self.boundary_edges
    }

    /// 复用原面域分类器找唯一严格内部Face；边界/外部返回None，不授边界吸附资格。
    pub fn strict_face_at(&self, uv: [f32; 2]) -> Result<Option<FaceId>, PlanarFacePatchError> {
        if uv.into_iter().any(|value| !value.is_finite()) {
            return Err(PlanarFacePatchError::InvalidTopology);
        }
        let mut found = None;
        for (&face, domain) in self.faces.iter().zip(&self.domains) {
            if domain.classify(uv) == ParameterFaceLocation::Inside && found.replace(face).is_some()
            {
                return Err(PlanarFacePatchError::AmbiguousPoint);
            }
        }
        Ok(found)
    }
}
