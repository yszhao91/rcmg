//! 原Face材料边界只投影拓扑归属；面积审计和native发布保持原Frame/原Owner。
use super::*;
use crate::direct_body_source::imprint::area::PartitionAudit;
use rcmg_topo::{BRepTopology, PlanarBRepRegion, PlanarBRepRegionFrame};
mod labels;
mod native;
struct Entry {
    face: FaceId,
    audit: PartitionAudit<rcmg_mesh::CertifiedF32Boundary>,
    native: native::Frame,
}
pub(super) struct Domains {
    entries: Vec<Entry>,
    labels: labels::Projection,
    plane: PlaneSurface<f32>,
    orientation: rcmg_topo::FaceOrientation,
    reverse: bool,
    pub tolerance: f32,
}
impl Domains {
    pub fn new(scope: &Scope, tolerance: f32, budget: Budget) -> Result<Self, Error> {
        let (labels, signs) = labels::Projection::new(scope, budget)?;
        let mut entries = Vec::with_capacity(scope.faces.len());
        let mut first_sign = None;
        for (&face, outer_ccw) in scope.faces.iter().zip(signs) {
            let f = &scope.decoded.topology.faces[face.0];
            let sign = if outer_ccw { 1_i8 } else { -1_i8 };
            // 镜像Frame的raw working环符号可反转；原Face sense一起决定有效边界方向。
            // 不得由第一个dense Face决定无owner新区域的raw环方向。
            let effective = if f.orientation == rcmg_topo::FaceOrientation::Forward {
                sign
            } else {
                -sign
            };
            if first_sign.is_some_and(|old| old != effective) {
                return Err(Error::RegionClassification(
                    "domains.orientation: 同Plane原Face有效方向不一致",
                ));
            }
            first_sign = Some(effective);
            entries.push(Entry {
                face,
                audit: PartitionAudit::new_line_network(&scope.decoded.topology, face, tolerance)?,
                native: native::Frame::new(scope, face, sign < 0, tolerance)?,
            });
        }
        Ok(Self {
            entries,
            labels,
            plane: scope.plane,
            orientation: scope.orientation,
            reverse: first_sign.is_some_and(|s| {
                (s < 0) ^ (scope.orientation == rcmg_topo::FaceOrientation::Reversed)
            }),
            tolerance,
        })
    }
    /// 原Loop仅投影wall/有向材料侧；区域归属沿同一次DCEL传播，不再取样猜内部点。
    pub fn owners(
        &self,
        graph: &rcmg_topo::planar_arrangement::PlanarArrangement<usize>,
        budget: Budget,
    ) -> Result<Vec<Option<FaceId>>, Error> {
        self.labels.owners(graph, budget)
    }
    /// 原材料子面沿原生Frame/sense发布；未变原边直接保原pcurve，不做正反往返改值。
    pub fn native_region(
        &self,
        owner: Option<FaceId>,
        region: &mut PlanarBRepRegion,
        origins: &alloc::collections::BTreeMap<rcmg_topo::EdgeId, rcmg_topo::EdgeId>,
    ) -> Result<PlanarBRepRegionFrame, Error> {
        if let Some(id) = owner {
            self.entries
                .iter()
                .find(|entry| entry.face == id)
                .ok_or(Error::RegionClassification(
                    "native_region.owner: 原Face归属不存在",
                ))?
                .native
                .apply(region, origins)
        } else {
            if self.reverse {
                native::reverse(region);
            }
            Ok(PlanarBRepRegionFrame {
                plane: self.plane,
                orientation: self.orientation,
            })
        }
    }
    /// 全旧资格只构造一次；最终仅审核闭包K的Face，wall投影仍借原完整谱系。
    pub fn retain_faces(&mut self, selected: &alloc::collections::BTreeSet<FaceId>) {
        self.entries.retain(|entry| selected.contains(&entry.face));
    }
    pub fn validate(
        &self,
        t: &BRepTopology,
        outputs: &[(FaceId, Option<FaceId>)],
    ) -> Result<Vec<(FaceId, Vec<FaceId>)>, Error> {
        let mut changes = Vec::new();
        for entry in &self.entries {
            let faces = outputs
                .iter()
                .filter_map(|(face, parent)| (*parent == Some(entry.face)).then_some(*face))
                .collect::<Vec<_>>();
            entry.audit.validate(t, faces.iter().copied())?;
            if faces.as_slice() != core::slice::from_ref(&entry.face) {
                changes.push((entry.face, faces));
            }
        }
        Ok(changes)
    }
}
