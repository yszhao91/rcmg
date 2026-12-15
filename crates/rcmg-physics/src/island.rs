//! 岛屿按并查集的根索引分组。调用方只使用组成员，不依赖不同组的迭代顺序。
use alloc::{vec, vec::Vec};
// 标准库沿用原有哈希分组，无标准库时仅使用 alloc 提供的映射。
#[cfg(not(feature = "std"))]
use alloc::collections::BTreeMap as IslandMap;
#[cfg(feature = "std")]
use std::collections::HashMap as IslandMap;

/// 一组相互连接的刚体。
#[derive(Debug, Clone)]
pub struct Island {
    /// Indices of bodies in this island
    pub body_indices: Vec<usize>,
    /// Indices of constraints in this island
    pub constraint_indices: Vec<usize>,
}

impl Island {
    /// 创建新的空岛屿
    pub fn new() -> Self {
        Self {
            body_indices: Vec::new(),
            constraint_indices: Vec::new(),
        }
    }

    /// 检查岛屿是否为空
    pub fn is_empty(&self) -> bool {
        self.body_indices.is_empty()
    }
}

impl Default for Island {
    fn default() -> Self {
        Self::new()
    }
}

/// Builds islands using union-find algorithm
pub struct IslandBuilder {
    parent: Vec<usize>,
    rank: Vec<usize>,
}

impl IslandBuilder {
    /// 创建新的岛屿构建器
    ///
    /// # 参数
    ///
    /// * `num_bodies` - 刚体数量
    pub fn new(num_bodies: usize) -> Self {
        Self {
            parent: (0..num_bodies).collect(),
            rank: vec![0; num_bodies],
        }
    }

    /// Find root of the set containing x (with path compression)
    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    /// Union two sets
    pub fn union(&mut self, x: usize, y: usize) {
        let root_x = self.find(x);
        let root_y = self.find(y);

        if root_x == root_y {
            return;
        }

        // Union by rank
        if self.rank[root_x] < self.rank[root_y] {
            self.parent[root_x] = root_y;
        } else if self.rank[root_x] > self.rank[root_y] {
            self.parent[root_y] = root_x;
        } else {
            self.parent[root_y] = root_x;
            self.rank[root_x] += 1;
        }
    }

    /// 解析前 num_bodies 个刚体的连通分量。数量不得超过创建时登记的容量。
    pub fn build_islands(&mut self, num_bodies: usize) -> Vec<Island> {
        let mut island_map: IslandMap<usize, Vec<usize>> = IslandMap::new();

        // 同根刚体按原始索引顺序加入同一组。
        for i in 0..num_bodies {
            let root = self.find(i);
            island_map.entry(root).or_default().push(i);
        }

        island_map
            .into_values()
            .map(|body_indices| Island {
                body_indices,
                constraint_indices: Vec::new(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_members_are_stable_across_backends_and_path_compression() {
        let mut builder = IslandBuilder::new(7);
        for (a, b) in [(4, 1), (6, 2), (1, 5), (5, 4)] {
            builder.union(a, b);
        }
        for _ in 0..2 {
            let mut groups = builder
                .build_islands(7)
                .into_iter()
                .map(|i| i.body_indices)
                .collect::<Vec<_>>();
            groups.sort();
            assert_eq!(groups, [vec![0], vec![1, 4, 5], vec![2, 6], vec![3]]);
        }
        assert!(builder.build_islands(0).is_empty());
    }

    #[test]
    fn test_island_builder_single_island() {
        let mut builder = IslandBuilder::new(3);
        builder.union(0, 1);
        builder.union(1, 2);

        let islands = builder.build_islands(3);
        assert_eq!(islands.len(), 1);
        assert_eq!(islands[0].body_indices.len(), 3);
    }

    #[test]
    fn test_island_builder_multiple_islands() {
        let mut builder = IslandBuilder::new(6);
        builder.union(0, 1);
        builder.union(2, 3);
        builder.union(4, 5);

        let islands = builder.build_islands(6);
        assert_eq!(islands.len(), 3);
        for island in &islands {
            assert_eq!(island.body_indices.len(), 2);
        }
    }

    #[test]
    fn test_island_builder_isolated_bodies() {
        let mut builder = IslandBuilder::new(4);
        // No unions - all bodies isolated

        let islands = builder.build_islands(4);
        assert_eq!(islands.len(), 4);
        for island in &islands {
            assert_eq!(island.body_indices.len(), 1);
        }
    }

    #[test]
    fn test_island_builder_complex() {
        let mut builder = IslandBuilder::new(8);
        builder.union(0, 1);
        builder.union(1, 2);
        builder.union(3, 4);
        // 5, 6, 7 isolated

        let islands = builder.build_islands(8);
        assert_eq!(islands.len(), 5); // [0,1,2], [3,4], [5], [6], [7]
    }
}
