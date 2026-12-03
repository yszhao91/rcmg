//! 拓扑 Traits
//!
//! 提供拓扑结构的抽象接口。

/// 拓扑 trait
///
/// 定义拓扑结构的基本操作。
///
/// # 示例
///
/// ```no_run
/// use rcmg_traits::Topology;
///
/// fn print_topology_info<T: Topology>(topo: &T) {
///     println!("Vertices: {}", topo.vertices().len());
///     println!("Edges: {}", topo.edges().len());
///     println!("Faces: {}", topo.faces().len());
///     println!("Euler characteristic: {}", topo.euler_characteristic());
/// }
/// ```
pub trait Topology {
    /// 顶点类型
    type Vertex;

    /// 边类型
    type Edge;

    /// 面类型
    type Face;

    /// 获取所有顶点
    fn vertices(&self) -> &[Self::Vertex];

    /// 获取所有边
    fn edges(&self) -> &[Self::Edge];

    /// 获取所有面
    fn faces(&self) -> &[Self::Face];

    /// 欧拉示性数（V - E + F）
    fn euler_characteristic(&self) -> i32 {
        self.vertices().len() as i32 - self.edges().len() as i32 + self.faces().len() as i32
    }

    /// 是否为流形
    fn is_manifold(&self) -> bool;

    /// 是否为闭合曲面
    fn is_closed(&self) -> bool;
}

/// 网格 trait
///
/// 定义网格结构的基本操作。
///
/// # 示例
///
/// ```no_run
/// use rcmg_traits::Mesh;
///
/// fn print_mesh_stats<M: Mesh>(mesh: &M) {
///     println!("Vertices: {}", mesh.vertex_count());
///     println!("Edges: {}", mesh.edge_count());
///     println!("Faces: {}", mesh.face_count());
/// }
/// ```
pub trait Mesh: Topology {
    /// 顶点数量
    fn vertex_count(&self) -> usize {
        self.vertices().len()
    }

    /// 边数量
    fn edge_count(&self) -> usize {
        self.edges().len()
    }

    /// 面数量
    fn face_count(&self) -> usize {
        self.faces().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate alloc;
    use alloc::vec;
    use alloc::vec::Vec;

    // 简单的三角形网格实现用于测试
    #[derive(Debug, Clone, Copy)]
    #[allow(dead_code)]
    struct Vertex {
        id: usize,
    }

    #[derive(Debug, Clone, Copy)]
    #[allow(dead_code)]
    struct Edge {
        v0: usize,
        v1: usize,
    }

    #[derive(Debug, Clone, Copy)]
    #[allow(dead_code)]
    struct Face {
        v0: usize,
        v1: usize,
        v2: usize,
    }

    struct TriangleMesh {
        vertices: Vec<Vertex>,
        edges: Vec<Edge>,
        faces: Vec<Face>,
    }

    impl Topology for TriangleMesh {
        type Vertex = Vertex;
        type Edge = Edge;
        type Face = Face;

        fn vertices(&self) -> &[Self::Vertex] {
            &self.vertices
        }

        fn edges(&self) -> &[Self::Edge] {
            &self.edges
        }

        fn faces(&self) -> &[Self::Face] {
            &self.faces
        }

        fn is_manifold(&self) -> bool {
            // 简化实现：假设总是流形
            true
        }

        fn is_closed(&self) -> bool {
            // 简化实现：检查欧拉示性数
            self.euler_characteristic() == 2
        }
    }

    impl Mesh for TriangleMesh {}

    #[test]
    fn test_topology() {
        // 创建一个简单的四面体
        let mesh = TriangleMesh {
            vertices: vec![
                Vertex { id: 0 },
                Vertex { id: 1 },
                Vertex { id: 2 },
                Vertex { id: 3 },
            ],
            edges: vec![
                Edge { v0: 0, v1: 1 },
                Edge { v0: 1, v1: 2 },
                Edge { v0: 2, v1: 0 },
                Edge { v0: 0, v1: 3 },
                Edge { v0: 1, v1: 3 },
                Edge { v0: 2, v1: 3 },
            ],
            faces: vec![
                Face {
                    v0: 0,
                    v1: 1,
                    v2: 2,
                },
                Face {
                    v0: 0,
                    v1: 1,
                    v2: 3,
                },
                Face {
                    v0: 1,
                    v1: 2,
                    v2: 3,
                },
                Face {
                    v0: 2,
                    v1: 0,
                    v2: 3,
                },
            ],
        };

        assert_eq!(mesh.vertices().len(), 4);
        assert_eq!(mesh.edges().len(), 6);
        assert_eq!(mesh.faces().len(), 4);

        // 四面体的欧拉示性数应该是 2
        assert_eq!(mesh.euler_characteristic(), 2);
        assert!(mesh.is_closed());
    }

    #[test]
    fn test_mesh() {
        let mesh = TriangleMesh {
            vertices: vec![Vertex { id: 0 }, Vertex { id: 1 }, Vertex { id: 2 }],
            edges: vec![
                Edge { v0: 0, v1: 1 },
                Edge { v0: 1, v1: 2 },
                Edge { v0: 2, v1: 0 },
            ],
            faces: vec![Face {
                v0: 0,
                v1: 1,
                v2: 2,
            }],
        };

        assert_eq!(mesh.vertex_count(), 3);
        assert_eq!(mesh.edge_count(), 3);
        assert_eq!(mesh.face_count(), 1);
    }
}
