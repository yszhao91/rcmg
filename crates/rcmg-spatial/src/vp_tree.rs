//! 面向一般度量空间的静态 Vantage-Point Tree。

use alloc::{collections::BTreeSet, vec::Vec};

/// VP-tree 使用的距离度量。
pub trait VpMetric<T> {
    /// 返回非负有限距离；违反契约会由索引转为显式错误。
    fn distance(&self, left: &T, right: &T) -> f64;
}

/// VP-tree 构建或查询错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VpTreeError {
    DuplicateId(u64),
    InvalidBuildDistance { first: u64, second: u64 },
    InvalidQueryDistance { item: u64 },
    InvalidRadius,
}

#[derive(Debug)]
struct VpEntry<T> {
    id: u64,
    value: T,
}

#[derive(Debug, Clone, Copy)]
struct VpNode {
    entry: usize,
    threshold: f64,
    inner: Option<usize>,
    outer: Option<usize>,
}

/// 一个带稳定业务 ID 的查询结果。
#[derive(Debug, Clone, Copy)]
pub struct VpNeighbour<'a, T> {
    pub id: u64,
    pub value: &'a T,
    pub distance: f64,
}

/// 静态 VP-tree，适用于一般度量和中高维精确邻近查询。
#[derive(Debug)]
pub struct VpTree<T, Metric> {
    entries: Vec<VpEntry<T>>,
    nodes: Vec<VpNode>,
    root: Option<usize>,
    metric: Metric,
}

impl<T, Metric> VpTree<T, Metric>
where
    Metric: VpMetric<T>,
{
    /// 构建确定性平衡 VP-tree；相同距离按稳定 ID 排序。
    pub fn build(
        items: impl IntoIterator<Item = (u64, T)>,
        metric: Metric,
    ) -> Result<Self, VpTreeError> {
        let mut ids = BTreeSet::new();
        let mut entries = Vec::new();
        for (id, value) in items {
            if !ids.insert(id) {
                return Err(VpTreeError::DuplicateId(id));
            }
            entries.push(VpEntry { id, value });
        }
        entries.sort_by_key(|entry| entry.id);
        let mut nodes = Vec::with_capacity(entries.len());
        let indices = (0..entries.len()).collect();
        let root = Self::build_node(indices, &entries, &metric, &mut nodes)?;
        Ok(Self {
            entries,
            nodes,
            root,
            metric,
        })
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 查询一个精确最近邻。
    pub fn nearest(&self, target: &T) -> Result<Option<VpNeighbour<'_, T>>, VpTreeError> {
        let Some(root) = self.root else {
            return Ok(None);
        };
        let mut best = Vec::with_capacity(1);
        self.search_knn(root, target, 1, &mut best)?;
        Ok(best
            .first()
            .map(|&(distance, entry)| self.neighbour(entry, distance)))
    }

    /// 查询按距离和稳定 ID 排序的精确 K 近邻。
    pub fn k_nearest(
        &self,
        target: &T,
        count: usize,
    ) -> Result<Vec<VpNeighbour<'_, T>>, VpTreeError> {
        if count == 0 || self.root.is_none() {
            return Ok(Vec::new());
        }
        let mut best = Vec::with_capacity(count.min(self.entries.len()));
        self.search_knn(self.root.unwrap_or(0), target, count, &mut best)?;
        Ok(best
            .into_iter()
            .map(|(distance, entry)| self.neighbour(entry, distance))
            .collect())
    }

    /// 查询闭球半径内的全部对象。
    pub fn within_radius(
        &self,
        target: &T,
        radius: f64,
    ) -> Result<Vec<VpNeighbour<'_, T>>, VpTreeError> {
        if !radius.is_finite() || radius < 0.0 {
            return Err(VpTreeError::InvalidRadius);
        }
        let mut hits = Vec::new();
        if let Some(root) = self.root {
            self.search_radius(root, target, radius, &mut hits)?;
        }
        hits.sort_by(|left, right| self.compare_hit(*left, *right));
        Ok(hits
            .into_iter()
            .map(|(distance, entry)| self.neighbour(entry, distance))
            .collect())
    }

    fn build_node(
        mut indices: Vec<usize>,
        entries: &[VpEntry<T>],
        metric: &Metric,
        nodes: &mut Vec<VpNode>,
    ) -> Result<Option<usize>, VpTreeError> {
        let Some(vantage) = indices.pop() else {
            return Ok(None);
        };
        let mut distances = Vec::with_capacity(indices.len());
        for entry in indices {
            let distance = metric.distance(&entries[vantage].value, &entries[entry].value);
            if !valid_distance(distance) {
                return Err(VpTreeError::InvalidBuildDistance {
                    first: entries[vantage].id,
                    second: entries[entry].id,
                });
            }
            distances.push((distance, entry));
        }
        distances.sort_by(|left, right| {
            left.0
                .total_cmp(&right.0)
                .then_with(|| entries[left.1].id.cmp(&entries[right.1].id))
        });
        let split = distances.len().div_ceil(2);
        let threshold = distances
            .get(split.saturating_sub(1))
            .map_or(0.0, |item| item.0);
        let outer = distances.split_off(split);
        let inner = distances;
        let node_id = nodes.len();
        nodes.push(VpNode {
            entry: vantage,
            threshold,
            inner: None,
            outer: None,
        });
        let inner = Self::build_node(
            inner.into_iter().map(|item| item.1).collect(),
            entries,
            metric,
            nodes,
        )?;
        let outer = Self::build_node(
            outer.into_iter().map(|item| item.1).collect(),
            entries,
            metric,
            nodes,
        )?;
        nodes[node_id].inner = inner;
        nodes[node_id].outer = outer;
        Ok(Some(node_id))
    }

    fn search_knn(
        &self,
        node_id: usize,
        target: &T,
        count: usize,
        best: &mut Vec<(f64, usize)>,
    ) -> Result<(), VpTreeError> {
        let node = self.nodes[node_id];
        let distance = self.query_distance(node.entry, target)?;
        self.insert_best(best, (distance, node.entry), count);
        let (first, second, inside) = if distance < node.threshold {
            (node.inner, node.outer, true)
        } else {
            (node.outer, node.inner, false)
        };
        if let Some(child) = first {
            self.search_knn(child, target, count, best)?;
        }
        let tau = if best.len() < count {
            f64::INFINITY
        } else {
            best.last().map_or(0.0, |hit| hit.0)
        };
        let crosses = if inside {
            distance + tau >= node.threshold
        } else {
            distance - tau <= node.threshold
        };
        if crosses && let Some(child) = second {
            self.search_knn(child, target, count, best)?;
        }
        Ok(())
    }

    fn search_radius(
        &self,
        node_id: usize,
        target: &T,
        radius: f64,
        hits: &mut Vec<(f64, usize)>,
    ) -> Result<(), VpTreeError> {
        let node = self.nodes[node_id];
        let distance = self.query_distance(node.entry, target)?;
        if distance <= radius {
            hits.push((distance, node.entry));
        }
        if distance - radius <= node.threshold
            && let Some(inner) = node.inner
        {
            self.search_radius(inner, target, radius, hits)?;
        }
        if distance + radius >= node.threshold
            && let Some(outer) = node.outer
        {
            self.search_radius(outer, target, radius, hits)?;
        }
        Ok(())
    }

    fn query_distance(&self, entry: usize, target: &T) -> Result<f64, VpTreeError> {
        let distance = self.metric.distance(&self.entries[entry].value, target);
        valid_distance(distance)
            .then_some(distance)
            .ok_or(VpTreeError::InvalidQueryDistance {
                item: self.entries[entry].id,
            })
    }

    fn insert_best(&self, hits: &mut Vec<(f64, usize)>, hit: (f64, usize), count: usize) {
        let position = hits
            .binary_search_by(|candidate| self.compare_hit(*candidate, hit))
            .unwrap_or_else(|position| position);
        hits.insert(position, hit);
        hits.truncate(count);
    }

    fn compare_hit(&self, left: (f64, usize), right: (f64, usize)) -> core::cmp::Ordering {
        left.0
            .total_cmp(&right.0)
            .then_with(|| self.entries[left.1].id.cmp(&self.entries[right.1].id))
    }

    fn neighbour(&self, entry: usize, distance: f64) -> VpNeighbour<'_, T> {
        VpNeighbour {
            id: self.entries[entry].id,
            value: &self.entries[entry].value,
            distance,
        }
    }
}

const fn valid_distance(distance: f64) -> bool {
    distance.is_finite() && distance >= 0.0
}
