//! 装配层级树的递归稳定 schema 转换。

use alloc::collections::BTreeSet;
use super::*;

impl AssemblySerializer {
    /// 将完整装配树转换为递归 schema。
    pub(super) fn tree_to_schema(tree: &AssemblyTree) -> Result<AssemblyTreeSchema, SerializationError> {
        Ok(AssemblyTreeSchema { root: node_to_schema(&tree.root) })
    }

    /// 从递归 schema 重建装配树并验证组件、配合覆盖关系。
    pub(super) fn tree_from_schema(schema: &AssemblyTreeSchema, assembly: &Assembly)
        -> Result<AssemblyTree, SerializationError> {
        if is_legacy_placeholder(&schema.root) { return flat_tree(assembly); }
        if schema.root.node_type != "Assembly" || schema.root.occurrence_id.is_some() {
            return Err(format_error("装配树根节点必须是 Assembly"));
        }
        let root_id = parse_id(&schema.root.id, "assembly")?;
        let mut tree = AssemblyTree::new(crate::assembly::AssemblyId::new(root_id), schema.root.name.clone());
        let mut components = BTreeSet::new();
        let mut mates = BTreeSet::new();
        restore_assembly_contents(&mut tree, &TreePath::root(), &schema.root,
            assembly, &mut components, &mut mates)?;
        let expected_components: BTreeSet<_> = assembly.components_iter().map(|(id, _)| id.raw()).collect();
        let expected_mates: BTreeSet<_> = assembly.mates_iter().map(|(id, _)| id.raw()).collect();
        if components != expected_components || mates != expected_mates {
            return Err(format_error("装配树没有完整且唯一地覆盖组件和配合"));
        }
        Ok(tree)
    }
}

fn node_to_schema(node: &AssemblyNode) -> TreeNodeSchema {
    match node {
        AssemblyNode::Assembly { id, occurrence_id, name, children, mates } => TreeNodeSchema {
            id: id.raw().to_string(), node_type: "Assembly".into(), name: name.clone(),
            children: children.iter().map(node_to_schema).collect(),
            mates: mates.iter().map(|id| id.raw().to_string()).collect(),
            occurrence_id: occurrence_id.map(|id| id.raw().to_string()),
        },
        AssemblyNode::Component { id, name, .. } => TreeNodeSchema {
            id: id.raw().to_string(), node_type: "Component".into(), name: name.clone(),
            children: Vec::new(), mates: Vec::new(), occurrence_id: None,
        },
    }
}

fn restore_assembly_contents(tree: &mut AssemblyTree, path: &TreePath, schema: &TreeNodeSchema,
    assembly: &Assembly, components: &mut BTreeSet<u64>, mates: &mut BTreeSet<u64>)
    -> Result<(), SerializationError> {
    for mate in &schema.mates {
        let raw = parse_id(mate, "mate")?;
        let id = MateId::new(raw);
        if assembly.get_mate(id).is_none() || !mates.insert(raw) {
            return Err(format_error("装配树包含未知或重复配合"));
        }
        tree.add_mate_to_assembly(path, id)
            .map_err(|error| format_error(&format!("恢复配合树节点失败: {error:?}")))?;
    }
    for child in &schema.children {
        match child.node_type.as_str() {
            "Assembly" => {
                let id = crate::assembly::AssemblyId::new(parse_id(&child.id, "assembly")?);
                let occurrence_id = child
                    .occurrence_id
                    .as_deref()
                    .map(|value| parse_id(value, "assembly occurrence"))
                    .transpose()?
                    .map(ComponentId::new);
                let child_path = match occurrence_id {
                    Some(occurrence_id) => tree.add_sub_assembly_occurrence(
                        path,
                        occurrence_id,
                        id,
                        child.name.clone(),
                    ),
                    None => tree.add_sub_assembly(path, id, child.name.clone()),
                }
                .map_err(|error| format_error(&format!("恢复子装配节点失败: {error:?}")))?;
                restore_assembly_contents(tree, &child_path, child, assembly, components, mates)?;
            }
            "Component" => {
                if !child.children.is_empty()
                    || !child.mates.is_empty()
                    || child.occurrence_id.is_some()
                {
                    return Err(format_error("组件叶节点不能包含子节点或配合"));
                }
                let raw = parse_id(&child.id, "component")?;
                if !components.insert(raw) { return Err(format_error("装配树包含重复组件")); }
                let id = ComponentId::new(raw);
                let component = assembly.get_component(id)
                    .ok_or_else(|| format_error("装配树引用未知组件"))?;
                tree.add_component(path, id, component.part_id, child.name.clone())
                    .map_err(|error| format_error(&format!("恢复组件树节点失败: {error:?}")))?;
            }
            _ => return Err(format_error("装配树节点类型非法")),
        }
    }
    Ok(())
}

fn flat_tree(assembly: &Assembly) -> Result<AssemblyTree, SerializationError> {
    let mut tree = AssemblyTree::new(assembly.id, assembly.name.clone());
    let root = TreePath::root();
    for (id, component) in assembly.components_iter() {
        tree.add_component(&root, *id, component.part_id, component.name.clone())
            .map_err(|error| format_error(&format!("迁移旧组件树失败: {error:?}")))?;
    }
    for (id, _) in assembly.mates_iter() {
        tree.add_mate_to_assembly(&root, *id)
            .map_err(|error| format_error(&format!("迁移旧配合树失败: {error:?}")))?;
    }
    Ok(tree)
}

fn is_legacy_placeholder(root: &TreeNodeSchema) -> bool {
    root.id == "root" && root.children.is_empty() && root.mates.is_empty()
}

fn parse_id(value: &str, kind: &str) -> Result<u64, SerializationError> {
    value.parse().map_err(|_| format_error(&format!("Invalid {kind} ID: {value}")))
}

fn format_error(message: &str) -> SerializationError {
    SerializationError::FormatError(message.into())
}
