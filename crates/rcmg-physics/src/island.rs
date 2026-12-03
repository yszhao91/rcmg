/// Represents a group of connected bodies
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

    /// Build islands from the union-find structure
    pub fn build_islands(&mut self, num_bodies: usize) -> Vec<Island> {
        use std::collections::HashMap;

        let mut island_map: HashMap<usize, Vec<usize>> = HashMap::new();

        // Group bodies by their root
        for i in 0..num_bodies {
            let root = self.find(i);
            island_map.entry(root).or_default().push(i);
        }

        // Convert to Island structs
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
