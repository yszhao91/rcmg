//! 已校验来源的便宜形态投影；内核修改器与App只读资格共享同一合同。
use super::{DecodedDirectBody, DirectBodySourceError as Error};
use rcmg_topo::ExactTopologyEntity as Entity;

/// 原单组件曲面修改器能够保全来源的形态，不代表具体距离/碰撞已获证书。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectBodySurfaceEditScope {
    /// 唯一顶层实体，全部低维元素均由它拥有。
    SingleSolid,
    /// 唯一顶层开放壳，仍须具体面推拉证书。
    SingleOpenShell,
}

impl DecodedDirectBody {
    /// 借用验证时的dense roots，常量时间；不重新解码、求交或复制来源。
    /// 混合根必须显式拒绝，旧Boolean/sew不能静默丢弃其它点线/壳。
    pub fn surface_edit_scope(&self) -> Result<DirectBodySurfaceEditScope, Error> {
        match self.roots.as_slice() {
            [Entity::Solid(0)] if self.topology.solids.len() == 1 => {
                Ok(DirectBodySurfaceEditScope::SingleSolid)
            }
            [Entity::Shell(id)]
                if self.topology.solids.is_empty()
                    && self.topology.shells.len() == 1
                    && id.0 == 0
                    && !self.topology.shells[0].closed =>
            {
                Ok(DirectBodySurfaceEditScope::SingleOpenShell)
            }
            _ => Err(Error::SurfaceEditScopeUnsupported),
        }
    }
}

/// 原Face实际所属的唯一支持根；不是另一个作者或几何缓存。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectBodySurfaceTarget {
    /// 已验证根中的目标Solid、开放Shell或裸Face。
    pub root: Entity,
    /// 原隔离修改器所需类别；裸Face仅工作组织适配为开放Shell。
    pub scope: DirectBodySurfaceEditScope,
    /// 该工作域成员Face总数，单面首次挤出据此分派。
    pub face_count: usize,
}

impl DecodedDirectBody {
    /// 只按真实包含引用定位目标，不按法线/坐标猜归属，也不消费其它根。
    pub fn surface_edit_target(
        &self,
        face: rcmg_topo::FaceId,
    ) -> Result<DirectBodySurfaceTarget, Error> {
        if self.topology.faces.get(face.0).is_none() {
            return Err(Error::InvalidTopology("推拉目标面越界"));
        }
        let mut found = None;
        for &root in &self.roots {
            let candidate = match root {
                Entity::Solid(at) => {
                    let solid = self
                        .topology
                        .solids
                        .get(at)
                        .ok_or(Error::InvalidTopology("推拉目标实体根越界"))?;
                    let shells = core::iter::once(solid.outer_shell)
                        .chain(solid.inner_shells.iter().copied());
                    let mut contains = false;
                    let mut face_count = 0usize;
                    for shell in shells {
                        let shell = self
                            .topology
                            .shells
                            .get(shell.0)
                            .ok_or(Error::InvalidTopology("推拉目标实体壳越界"))?;
                        contains |= shell.faces.contains(&face);
                        face_count = face_count
                            .checked_add(shell.faces.len())
                            .ok_or(Error::InvalidTopology("推拉工作域面数溢出"))?;
                    }
                    contains.then_some(DirectBodySurfaceTarget {
                        root,
                        scope: DirectBodySurfaceEditScope::SingleSolid,
                        face_count,
                    })
                }
                Entity::Face(id) if id == face => Some(DirectBodySurfaceTarget {
                    root,
                    scope: DirectBodySurfaceEditScope::SingleOpenShell,
                    face_count: 1,
                }),
                Entity::Shell(id) => {
                    let shell = self
                        .topology
                        .shells
                        .get(id.0)
                        .ok_or(Error::InvalidTopology("推拉目标壳根越界"))?;
                    if shell.closed || !shell.faces.contains(&face) {
                        None
                    } else {
                        Some(DirectBodySurfaceTarget {
                            root,
                            scope: DirectBodySurfaceEditScope::SingleOpenShell,
                            face_count: shell.faces.len(),
                        })
                    }
                }
                _ => None,
            };
            if let Some(candidate) = candidate
                && found.replace(candidate).is_some()
            {
                return Err(Error::SurfaceWorkSharedTopology);
            }
        }
        found.ok_or(Error::SurfaceEditScopeUnsupported)
    }
}
