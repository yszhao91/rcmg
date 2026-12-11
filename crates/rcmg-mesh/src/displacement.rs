//! 原索引网格的法向顶点变形；不声称B-Rep实体等距壳。
mod types;
mod vertices;
pub use types::{MeshDisplacementBudget, MeshDisplacementError, MeshDisplacementLimits};
pub use vertices::displace_vertices_by_face_normals;
