//! 真实TX/Region/compact谱系决定演化；不按坐标、稠密槽或FaceId排序猜稳定身份。
use super::*;
use rcmg_topo::{ExactCompactionMap, PlanarBRepRegionAssembly};
#[derive(Default)]
pub(super) struct Changes(pub BTreeMap<(DirectBodyElementKind, usize), Vec<usize>>);
impl Changes {
    pub fn record(&mut self, kind: DirectBodyElementKind, old: usize, mut targets: Vec<usize>) {
        targets.sort_unstable();
        targets.dedup();
        self.0.insert((kind, old), targets);
    }
    pub fn faces(
        &mut self,
        t: &BRepTopology,
        g: &Group,
        report: &PlanarBRepRegionAssembly,
    ) -> Result<(), Error> {
        let owners = g
            .cells
            .retained
            .iter()
            .map(|cell| cell.source)
            .collect::<Vec<_>>();
        self.faces_for_owners(t, &g.old, &owners, report)
    }
    /// 每个真实输出Face的原owner来自策略证书；Loop仍只收原Region复用。
    pub(super) fn faces_for_owners(
        &mut self,
        t: &BRepTopology,
        originals: &[FaceId],
        owners_per_output: &[FaceId],
        report: &PlanarBRepRegionAssembly,
    ) -> Result<(), Error> {
        if owners_per_output.len() != report.faces.len()
            || report.loops.len() != report.faces.len()
            || owners_per_output
                .iter()
                .any(|owner| !originals.contains(owner))
        {
            return Err(Error::InvalidTopology(
                "Region输出与真实Face owner证书不一致",
            ));
        }
        for &old in originals {
            let rows = owners_per_output
                .iter()
                .enumerate()
                .filter_map(|(at, &owner)| (owner == old).then_some(at))
                .collect::<Vec<_>>();
            let faces = rows
                .iter()
                .map(|&at| report.faces[at].0)
                .collect::<Vec<_>>();
            if faces == [old.0] {
                continue;
            }
            let face = t
                .faces
                .get(old.0)
                .ok_or(Error::InvalidTopology("原Face谱系超出拓扑"))?;
            let original = core::iter::once(face.outer_loop)
                .chain(face.inner_loops.iter().copied())
                .collect::<Vec<_>>();
            let outputs = rows
                .iter()
                .flat_map(|&at| report.loops[at].iter().copied())
                .collect::<Vec<_>>();
            let loops = loop_replacements(&original, &outputs)?;
            // 所有Loop资格先于变化计划写入，更先于唯一publish持久命名。
            self.record(DirectBodyElementKind::Face, old.0, faces);
            for (old, next) in loops {
                self.record(DirectBodyElementKind::Loop, old.0, next);
            }
        }
        Ok(())
    }
    pub fn cap(
        &mut self,
        decoded: &DecodedDirectBody,
        prepared: &profile::PreparedFace,
        extruded: &crate::ExactExtrudeResult,
        selected: FaceId,
        cap: &PlanarBRepRegionAssembly,
        tool_vertices: &[VertexId],
    ) -> Result<(), Error> {
        let offset = decoded.topology.edges.len();
        self.record(
            DirectBodyElementKind::Face,
            selected.0,
            vec![cap.faces[0].0],
        );
        let top = extruded.regions[0].top_face;
        let f = &extruded.topology.faces[top.0];
        let loops = core::iter::once(f.outer_loop)
            .chain(f.inner_loops.iter().copied())
            .collect::<Vec<_>>();
        for item in &extruded.loops {
            let old = decoded
                .index
                .get(&item.source_name)
                .filter(|v| v.kind == DirectBodyElementKind::Loop)
                .ok_or(Error::InvalidTopology("cap Loop来源失效"))?;
            let at = loops
                .iter()
                .position(|id| *id == item.top_loop)
                .ok_or(Error::InvalidTopology("cap Loop不在原工具"))?;
            self.record(
                DirectBodyElementKind::Loop,
                old.index,
                vec![cap.loops[0][at].0],
            );
        }
        for item in &extruded.edges {
            let old = decoded
                .index
                .get(&item.source_name)
                .filter(|v| v.kind == DirectBodyElementKind::Edge)
                .ok_or(Error::InvalidTopology("cap Edge来源失效"))?;
            self.record(
                DirectBodyElementKind::Edge,
                old.index,
                vec![offset + item.top_edge.0],
            );
            let vertex = prepared
                .start_vertices
                .get(&item.source_name)
                .and_then(|id| decoded.index.get(id))
                .ok_or(Error::InvalidTopology("cap Vertex来源失效"))?;
            self.record(
                DirectBodyElementKind::Vertex,
                vertex.index,
                vec![tool_vertices[item.top_start_vertex.0].0],
            );
        }
        Ok(())
    }
    pub fn certify(
        &self,
        previous: &DirectBodySource,
        map: &ExactCompactionMap,
    ) -> Result<(), Error> {
        for (&(kind, old), targets) in &self.0 {
            let (old_len, new_len) = match kind {
                DirectBodyElementKind::Vertex => (previous.vertices.len(), map.vertices.len()),
                DirectBodyElementKind::Edge => (previous.edges.len(), map.edges.len()),
                DirectBodyElementKind::Loop => (previous.loops.len(), map.loops.len()),
                DirectBodyElementKind::Face => (previous.faces.len(), map.faces.len()),
                _ => return Err(Error::InvalidTopology("重分割演化种类无资格")),
            };
            if old >= old_len || targets.iter().any(|&id| id >= new_len) {
                return Err(Error::InvalidTopology("演化引用超过真实原表/压实map"));
            }
        }
        Ok(())
    }
    pub fn modified(
        self,
        previous: &DirectBodySource,
        next: &DirectBodySource,
        map: &ExactCompactionMap,
    ) -> Result<Vec<DirectBodyElementEvolution>, Error> {
        self.0
            .into_iter()
            .map(|((kind, old), targets)| {
                let reference = |at: usize| -> Result<Option<DirectBodyElementRef>, Error> {
                    let id = match kind {
                        DirectBodyElementKind::Vertex => map
                            .vertices
                            .get(at)
                            .ok_or(Error::InvalidTopology("Vertex演化索引无效"))?
                            .map(|v| &next.vertices[v.0].id),
                        DirectBodyElementKind::Edge => map
                            .edges
                            .get(at)
                            .ok_or(Error::InvalidTopology("Edge演化索引无效"))?
                            .map(|v| &next.edges[v.0].id),
                        DirectBodyElementKind::Loop => map
                            .loops
                            .get(at)
                            .ok_or(Error::InvalidTopology("Loop演化索引无效"))?
                            .map(|v| &next.loops[v.0].id),
                        DirectBodyElementKind::Face => map
                            .faces
                            .get(at)
                            .ok_or(Error::InvalidTopology("Face演化索引无效"))?
                            .map(|v| &next.faces[v.0].id),
                        _ => return Err(Error::InvalidTopology("重分割演化种类无资格")),
                    };
                    Ok(id.map(|id| DirectBodyElementRef {
                        kind,
                        id: id.clone(),
                    }))
                };
                let id = match kind {
                    DirectBodyElementKind::Vertex => &previous.vertices[old].id,
                    DirectBodyElementKind::Edge => &previous.edges[old].id,
                    DirectBodyElementKind::Loop => &previous.loops[old].id,
                    DirectBodyElementKind::Face => &previous.faces[old].id,
                    _ => return Err(Error::InvalidTopology("重分割演化种类无资格")),
                };
                // 被取消的TX片段不进入结果；父可只有真正存续的一个child。
                let mut results = Vec::new();
                for at in targets {
                    if let Some(value) = reference(at)? {
                        results.push(value);
                    }
                }
                Ok(DirectBodyElementEvolution {
                    source: DirectBodyElementRef {
                        kind,
                        id: id.clone(),
                    },
                    results,
                })
            })
            .collect()
    }
}

/// 只消费原Region report的真实LoopId复用；Loop个数或输出位置不能充当身份。
fn loop_replacements(
    original: &[LoopId],
    outputs: &[LoopId],
) -> Result<Vec<(LoopId, Vec<usize>)>, Error> {
    let [first, ..] = original else {
        return Err(Error::InvalidTopology("原Face缺外环"));
    };
    if original.len() == 1 {
        let next = outputs.iter().map(|id| id.0).collect::<Vec<_>>();
        return Ok(if next == [first.0] {
            Vec::new()
        } else {
            vec![(*first, next)]
        });
    }
    // MatchingLoop只会按完整有向EdgeUses/native出现证书复用旧ID；
    // 新建Loop严格追加，因此相同旧ID是复用证据，不是坐标/面积近似。
    // 新增独立Loop仍由原report/编码器声明generated，不冒领任何旧孔/外环身份。
    if original
        .iter()
        .any(|old| outputs.iter().filter(|id| *id == old).count() != 1)
    {
        return Err(Error::OpenShellPullUnsupported(
            "改变多环Face缺原Region Loop复用证书",
        ));
    }
    Ok(Vec::new())
}
#[cfg(all(test, feature = "std", feature = "serde_json"))]
mod reuse_tests;
