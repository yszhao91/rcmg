//! 半边局部邻接查询。
use super::*;
use alloc::collections::BTreeSet;

impl HalfedgeMesh {
    /// 获取顶点的度数（相邻边数）
    pub fn vertex_degree(&self, vertex_index: VertexIndex) -> usize {
        self.vertex_vertices(vertex_index).len()
    }

    /// 获取顶点所在流形扇形的全部出边半边。
    ///
    /// 开放扇形沿两个方向走至边界；闭合扇形每条边只返回一次。
    /// 非流形多扇不由单个 halfedge 种子表达，本接口不认证该输入。
    pub fn vertex_halfedges(&self, vertex_index: VertexIndex) -> Vec<HalfedgeIndex> {
        let mut halfedges = Vec::new();
        let vertex = &self.vertices[vertex_index];
        if let Some(start_he) = vertex.halfedge {
            let mut visited = BTreeSet::new();
            let mut current = Some(start_he);
            // 保留原 twin -> next 方向的访问顺序，遇边界才补另一侧。
            while let Some(index) = current {
                let Some(halfedge) = self.halfedges.get(index) else {
                    break;
                };
                if halfedge.vertex != vertex_index || !visited.insert(index) {
                    break;
                }
                halfedges.push(index);
                current = halfedge
                    .twin
                    .and_then(|twin| self.halfedges.get(twin))
                    .and_then(|twin| twin.next);
            }
            current = self.previous_outgoing(start_he);
            while let Some(index) = current {
                let Some(halfedge) = self.halfedges.get(index) else {
                    break;
                };
                if halfedge.vertex != vertex_index || !visited.insert(index) {
                    break;
                }
                halfedges.push(index);
                current = self.previous_outgoing(index);
            }
        }
        halfedges
    }

    fn previous_outgoing(&self, index: HalfedgeIndex) -> Option<HalfedgeIndex> {
        self.halfedges
            .get(index)?
            .prev
            .and_then(|previous| self.halfedges.get(previous))
            .and_then(|previous| previous.twin)
    }

    /// 获取顶点的所有相邻顶点
    pub fn vertex_vertices(&self, vertex_index: VertexIndex) -> Vec<VertexIndex> {
        let mut neighbors = Vec::new();
        let mut visited = BTreeSet::new();
        for index in self.vertex_halfedges(vertex_index) {
            let halfedge = &self.halfedges[index];
            if let Some(next) = halfedge.next.and_then(|next| self.halfedges.get(next))
                && visited.insert(next.vertex)
            {
                neighbors.push(next.vertex);
            }
            // 边界没有虚拟反向半边，入边端点不会出现在上述出边终点中。
            if let Some(previous) = halfedge.prev.and_then(|prev| self.halfedges.get(prev))
                && previous.twin.is_none()
                && visited.insert(previous.vertex)
            {
                neighbors.push(previous.vertex);
            }
        }
        neighbors
    }

    /// 获取顶点的所有相邻面
    pub fn vertex_faces(&self, vertex_index: VertexIndex) -> Vec<FaceIndex> {
        self.vertex_halfedges(vertex_index)
            .iter()
            .filter_map(|&he_idx| self.halfedges[he_idx].face)
            .collect()
    }

    /// 获取面的所有半边
    pub fn face_halfedges(&self, face_index: FaceIndex) -> Vec<HalfedgeIndex> {
        let mut halfedges = Vec::new();
        let face = &self.faces[face_index];
        let mut current = face.halfedge;
        let start = current;

        loop {
            halfedges.push(current);
            let halfedge = &self.halfedges[current];

            if let Some(next) = halfedge.next {
                current = next;
                if current == start {
                    break;
                }
            } else {
                break;
            }
        }

        halfedges
    }

    /// 获取面的所有相邻面
    pub fn face_faces(&self, face_index: FaceIndex) -> Vec<FaceIndex> {
        self.face_halfedges(face_index)
            .iter()
            .filter_map(|&he_idx| {
                self.halfedges[he_idx]
                    .twin
                    .and_then(|twin_idx| self.halfedges[twin_idx].face)
            })
            .collect()
    }

    /// 检查顶点是否在边界上
    pub fn is_boundary_vertex(&self, vertex_index: VertexIndex) -> bool {
        self.vertex_halfedges(vertex_index)
            .iter()
            .any(|&he_idx| self.is_boundary_halfedge(he_idx))
    }

    /// 检查半边是否在边界上（没有 twin）
    pub fn is_boundary_halfedge(&self, halfedge_index: HalfedgeIndex) -> bool {
        self.halfedges[halfedge_index].twin.is_none()
    }

    /// 检查面是否在边界上（至少有一条边界边）
    pub fn is_boundary_face(&self, face_index: FaceIndex) -> bool {
        self.face_halfedges(face_index)
            .iter()
            .any(|&he_idx| self.is_boundary_halfedge(he_idx))
    }
}
