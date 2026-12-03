//! 有序顶点邻域；几何算法共享邻接与均值，调用方保留自己的边重数和混合语义。
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 同一有向邻接重复出现时的权重合同。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NeighborMultiplicity {
    /// 每个邻点只计一次，并保留首次出现顺序。
    Unique,
    /// 每次出现都计一次；适用于多重边或显式重复权重。
    Occurrences,
}

/// 邻域构造失败；不忽略越界边或返回部分邻域。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NeighborhoodError {
    /// 输入有向边的任一端超出顶点范围。
    InvalidVertex,
    /// 输入有向边数量超过调用方给定的工作量上限。
    LinkBudgetExceeded,
    /// 无法为邻接分配内存。
    Allocation,
}

/// 拓扑不变时可跨多轮求值复用的只读邻域，不持有位置或业务对象身份。
pub struct VertexNeighborhoods {
    rows: Vec<Vec<usize>>,
}

impl VertexNeighborhoods {
    /// 建立有向邻接，时间和暂存均为 O(V+E)。所有端点均保留，包括显式自环。
    /// `max_links` 限制原始输入工作量，重复边也消耗额度；单位是有向边条数。
    pub fn from_directed_edges(
        vertex_count: usize,
        edges: impl IntoIterator<Item = (usize, usize)>,
        multiplicity: NeighborMultiplicity,
        max_links: usize,
    ) -> Result<Self, NeighborhoodError> {
        let mut rows = Vec::new();
        rows.try_reserve_exact(vertex_count)
            .map_err(|_| NeighborhoodError::Allocation)?;
        rows.resize_with(vertex_count, Vec::new);
        for (ordinal, (from, to)) in edges.into_iter().enumerate() {
            if ordinal >= max_links {
                return Err(NeighborhoodError::LinkBudgetExceeded);
            }
            if from >= vertex_count || to >= vertex_count {
                return Err(NeighborhoodError::InvalidVertex);
            }
            rows[from]
                .try_reserve(1)
                .map_err(|_| NeighborhoodError::Allocation)?;
            rows[from].push(to);
        }
        if multiplicity == NeighborMultiplicity::Unique {
            let mut seen = Vec::new();
            seen.try_reserve_exact(vertex_count)
                .map_err(|_| NeighborhoodError::Allocation)?;
            seen.resize(vertex_count, usize::MAX);
            // 每行用自己的顶点号作标记；不排序，因此浮点累加次序与原输入一致。
            for (vertex, neighbors) in rows.iter_mut().enumerate() {
                neighbors.retain(|&neighbor| {
                    let first = seen[neighbor] != vertex;
                    seen[neighbor] = vertex;
                    first
                });
            }
        }
        Ok(Self { rows })
    }

    /// 借位置投影计算有序邻点均值；孤点返回 None，不复制或持有位置数组。
    /// `vertex` 必须在构造时的顶点范围内；getter 必须能读取所有已验证的邻点。
    pub fn mean_with(
        &self,
        vertex: usize,
        position: impl Fn(usize) -> XYZ<f32>,
    ) -> Option<XYZ<f32>> {
        let neighbors = &self.rows[vertex];
        if neighbors.is_empty() {
            return None;
        }
        let mut sum = XYZ::new(0.0, 0.0, 0.0);
        for &neighbor in neighbors {
            sum += position(neighbor);
        }
        let count = neighbors.len() as f32;
        Some(XYZ::new(sum.x / count, sum.y / count, sum.z / count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn unique_and_occurrences_preserve_distinct_weight_contracts() {
        let points = [
            XYZ::new(0., 0., 0.),
            XYZ::new(3., 0., 0.),
            XYZ::new(9., 0., 0.),
        ];
        let edges = [(0, 1), (0, 2), (0, 1), (1, 1)];
        for (policy, expected) in [
            (NeighborMultiplicity::Unique, 6.),
            (NeighborMultiplicity::Occurrences, 5.),
        ] {
            let rows = VertexNeighborhoods::from_directed_edges(3, edges, policy, 4).unwrap();
            assert_eq!(rows.mean_with(0, |i| points[i]).unwrap().x, expected);
            assert_eq!(rows.mean_with(1, |i| points[i]), Some(points[1]));
            assert_eq!(rows.mean_with(2, |i| points[i]), None);
        }
    }

    #[test]
    fn unique_does_not_sort_float_accumulation_order() {
        let points = [
            XYZ::new(1e20, 0., 0.),
            XYZ::new(1., 0., 0.),
            XYZ::new(-1e20, 0., 0.),
        ];
        let rows = VertexNeighborhoods::from_directed_edges(
            3,
            [(0, 0), (0, 2), (0, 1), (0, 2)],
            NeighborMultiplicity::Unique,
            4,
        )
        .unwrap();
        assert_eq!(
            rows.mean_with(0, |i| points[i]).unwrap().x.to_bits(),
            (1.0f32 / 3.0).to_bits()
        );
    }

    #[test]
    fn invalid_links_and_raw_work_budget_fail_atomically() {
        assert!(matches!(
            VertexNeighborhoods::from_directed_edges(1, [(0, 1)], NeighborMultiplicity::Unique, 1),
            Err(NeighborhoodError::InvalidVertex)
        ));
        assert!(matches!(
            VertexNeighborhoods::from_directed_edges(
                1,
                [(0, 0), (0, 0)],
                NeighborMultiplicity::Unique,
                1
            ),
            Err(NeighborhoodError::LinkBudgetExceeded)
        ));
        assert!(
            VertexNeighborhoods::from_directed_edges(0, vec![], NeighborMultiplicity::Unique, 0)
                .is_ok()
        );
    }
}
