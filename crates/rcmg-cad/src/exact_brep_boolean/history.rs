//! 从稳定作者键到本轮所有面后代。沿用布尔面源表，不用几何相似性猜测身份。
use super::{BRepTopology, BooleanOperandSide, ExactBrepBooleanResult, FaceId};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec,
    vec::Vec,
};

/// 追踪错误。失败不改变输入历史。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceHistoryError {
    /// 初始作者键重复，或两操作数未对同名特征分配独立身份。
    DuplicateKey,
    /// 原面或目标面不属于对应拓扑。
    InvalidFace(FaceId),
    /// 替换未提供完整映射，或结果面和来源表数量不一致。
    MissingHistory,
    /// 键数、来源访问数或展开关联数超过本次预算。
    Capacity,
}

/// 参数特征键 K 由调用者持有稳定语义，例如特征 ID 与轮廓边名。
/// 面索引仅对产生本表的那一版拓扑有效。操作数必须与实际执行次序一致。
/// 每轮按结果面序号去重，删除后保留空集。内存随键与关联数量增长，不持有几何副本。
#[derive(Debug, Clone)]
pub struct ExactFaceHistory<K> {
    count: usize,
    by_key: BTreeMap<K, Vec<FaceId>>,
}

impl<K: Ord> ExactFaceHistory<K> {
    /// 以本轮原始拓扑和唯一键绑定输入面。预算为最多追踪键数。
    pub fn bind(
        topology: &BRepTopology,
        named: impl IntoIterator<Item = (K, FaceId)>,
        limit: usize,
    ) -> Result<Self, FaceHistoryError> {
        let count = topology.faces.len();
        let mut by_key = BTreeMap::new();
        for (key, id) in named {
            if id.0 >= count {
                return Err(FaceHistoryError::InvalidFace(id));
            }
            if by_key.len() >= limit {
                return Err(FaceHistoryError::Capacity);
            }
            if by_key.insert(key, vec![id]).is_some() {
                return Err(FaceHistoryError::DuplicateKey);
            }
        }
        Ok(Self { count, by_key })
    }

    /// 未登记返回 None，已删除返回空切片，拆分时返回所有面。
    pub fn resolve(&self, key: &K) -> Option<&[FaceId]> {
        self.by_key.get(key).map(Vec::as_slice)
    }

    /// 对任意有明确面谱系的替换执行组合。每个旧面都必须给出后代，删除用空行。
    /// limit 分别约束键数、输入关联和展开访问数。不得以空表表示缺失的证据。
    pub fn remap(
        &self,
        replacement: &BRepTopology,
        descendants: &[Vec<FaceId>],
        limit: usize,
    ) -> Result<Self, FaceHistoryError>
    where
        K: Clone,
    {
        if descendants.len() != self.count {
            return Err(FaceHistoryError::MissingHistory);
        }
        let count = replacement.faces.len();
        let mut visits = limit;
        for row in descendants {
            charge(&mut visits, row.len())?;
            if let Some(&bad) = row.iter().find(|face| face.0 >= count) {
                return Err(FaceHistoryError::InvalidFace(bad));
            }
        }
        let mut by_key = BTreeMap::new();
        let mut budget = limit;
        self.compose(
            &mut by_key,
            |id| descendants[id.0].as_slice(),
            limit,
            &mut budget,
        )?;
        Ok(Self { count, by_key })
    }

    fn compose<'a>(
        &self,
        out: &mut BTreeMap<K, Vec<FaceId>>,
        lookup: impl Fn(FaceId) -> &'a [FaceId],
        limit: usize,
        remaining: &mut usize,
    ) -> Result<(), FaceHistoryError>
    where
        K: Clone,
    {
        for (key, old) in &self.by_key {
            if out.len() >= limit {
                return Err(FaceHistoryError::Capacity);
            }
            let mut next = BTreeSet::new();
            for &id in old {
                let faces = lookup(id);
                charge(remaining, faces.len().max(1))?;
                next.extend(faces.iter().copied());
            }
            if out
                .insert(key.clone(), next.into_iter().collect())
                .is_some()
            {
                return Err(FaceHistoryError::DuplicateKey);
            }
        }
        Ok(())
    }
}

fn charge(budget: &mut usize, n: usize) -> Result<(), FaceHistoryError> {
    *budget = budget.checked_sub(n).ok_or(FaceHistoryError::Capacity)?;
    Ok(())
}

impl ExactBrepBooleanResult {
    /// 沿目标和工具两侧来源继续追踪。传入本次原操作数各自的历史，未命名侧可绑定空键集。
    /// limit 分别限定总键数、输入来源数及展开访问数。返回的历史可继续作为下一轮输入。
    pub fn trace_faces<K: Ord + Clone>(
        &self,
        target: &ExactFaceHistory<K>,
        tool: &ExactFaceHistory<K>,
        limit: usize,
    ) -> Result<ExactFaceHistory<K>, FaceHistoryError> {
        let count = self.topology.faces.len();
        if count != self.face_sources.len() {
            return Err(FaceHistoryError::MissingHistory);
        }
        let mut sides: [BTreeMap<FaceId, Vec<FaceId>>; 2] = Default::default();
        let mut visits = limit;
        for (index, row) in self.face_sources.iter().enumerate() {
            if row.is_empty() {
                return Err(FaceHistoryError::MissingHistory);
            }
            charge(&mut visits, row.len())?;
            for source in row {
                let (side, n) = match source.operand {
                    BooleanOperandSide::Target => (0, target.count),
                    BooleanOperandSide::Tool => (1, tool.count),
                };
                if source.face.0 >= n {
                    return Err(FaceHistoryError::InvalidFace(source.face));
                }
                sides[side]
                    .entry(source.face)
                    .or_default()
                    .push(FaceId(index));
            }
        }
        let mut by_key = BTreeMap::new();
        let mut budget = limit;
        for (history, map) in [target, tool].into_iter().zip(&sides) {
            history.compose(
                &mut by_key,
                |id| map.get(&id).map_or(&[], Vec::as_slice),
                limit,
                &mut budget,
            )?;
        }
        Ok(ExactFaceHistory { count, by_key })
    }
}
