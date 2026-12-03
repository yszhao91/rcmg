use rcmg_geometry::CoordinateSystem;

use super::{
    model::AssemblyTree,
    types::{NodeId, TreeError, TreePath},
};

impl AssemblyTree {
    /// 沿根到目标路径累积局部坐标系。
    pub fn compute_world_transform<F>(
        &self,
        path: &TreePath,
        get_local_transform: F,
    ) -> Result<CoordinateSystem, TreeError>
    where
        F: Fn(NodeId) -> Option<CoordinateSystem>,
    {
        let mut transform = CoordinateSystem::identity();
        let mut current_path = TreePath::root();
        let root = self.get_node(&current_path)?;
        if let Some(local) = get_local_transform(root.node_id()) {
            transform = transform.compose(&local);
        }
        for &index in &path.indices {
            current_path = current_path.child(index);
            let node = self.get_node(&current_path)?;
            if let Some(local) = get_local_transform(node.node_id()) {
                transform = transform.compose(&local);
            }
        }
        Ok(transform)
    }
}
