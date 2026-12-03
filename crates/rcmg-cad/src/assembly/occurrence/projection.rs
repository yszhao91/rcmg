use alloc::string::String;

use super::{
    dag::AssemblyOccurrenceDag,
    super::{AssemblyId, ComponentId, tree::{AssemblyTree, TreeError, TreePath}},
    types::{OccurrenceDagError, OccurrenceTarget},
    validation::OccurrenceValidationReport,
};

/// occurrence DAG 展开为兼容树时的错误。
#[derive(Debug, Clone)]
pub enum OccurrenceTreeProjectionError {
    /// DAG 未通过完整验证。
    InvalidDag(OccurrenceValidationReport),
    /// DAG 查询失败。
    Dag(OccurrenceDagError),
    /// 兼容树构建失败。
    Tree(TreeError),
}

impl AssemblyOccurrenceDag {
    /// 将 DAG 展开为只读兼容树快照。
    ///
    /// 返回树不是第二个可写事实来源；修改后不会反向同步 DAG。
    pub fn materialize_tree(
        &self,
        assembly_name: impl Fn(AssemblyId) -> String,
        occurrence_name: impl Fn(ComponentId, OccurrenceTarget) -> String,
    ) -> Result<AssemblyTree, OccurrenceTreeProjectionError> {
        let validation = self.validate();
        if !validation.is_valid() {
            return Err(OccurrenceTreeProjectionError::InvalidDag(validation));
        }
        let mut tree = AssemblyTree::new(self.root, assembly_name(self.root));
        self.project_definition(
            self.root,
            &TreePath::root(),
            &mut tree,
            &occurrence_name,
        )?;
        tree.rebuild_node_index();
        Ok(tree)
    }

    fn project_definition(
        &self,
        definition: AssemblyId,
        parent: &TreePath,
        tree: &mut AssemblyTree,
        occurrence_name: &impl Fn(ComponentId, OccurrenceTarget) -> String,
    ) -> Result<(), OccurrenceTreeProjectionError> {
        for id in self.children(definition).map_err(OccurrenceTreeProjectionError::Dag)? {
            let occurrence = self.occurrence(*id)
                .expect("已验证 occurrence 索引");
            let name = occurrence_name(occurrence.id, occurrence.target);
            match occurrence.target {
                OccurrenceTarget::Part(part_id) => {
                    tree.add_component_unindexed(parent, occurrence.id, part_id, name)
                        .map_err(OccurrenceTreeProjectionError::Tree)?;
                }
                OccurrenceTarget::Assembly(assembly_id) => {
                    let path = tree.add_sub_assembly_occurrence_unindexed(
                        parent,
                        occurrence.id,
                        assembly_id,
                        name,
                    ).map_err(OccurrenceTreeProjectionError::Tree)?;
                    self.project_definition(
                        assembly_id,
                        &path,
                        tree,
                        occurrence_name,
                    )?;
                }
            }
        }
        Ok(())
    }
}
