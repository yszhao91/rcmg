use super::*;
use crate::assembly::{AssemblyId, ComponentId, PartId};

#[test]
fn tree_creation() {
    let tree = AssemblyTree::new(AssemblyId::new(1), "根装配体");
    assert!(tree.root.is_assembly());
    assert_eq!(tree.root.name(), "根装配体");
}

#[test]
fn add_component() {
    let mut tree = AssemblyTree::new(AssemblyId::new(1), "根装配体");
    let path = tree
        .add_component(
            &TreePath::root(),
            ComponentId::new(100),
            PartId::new(1000),
            "零件-1",
        )
        .expect("组件应可添加");
    assert_eq!(path.depth(), 1);
    assert_eq!(path.indices, alloc::vec![0]);
    let node = tree.get_node(&path).expect("组件节点存在");
    assert!(node.is_component());
    assert_eq!(node.name(), "零件-1");
}

#[test]
fn add_sub_assembly() {
    let mut tree = AssemblyTree::new(AssemblyId::new(1), "根装配体");
    let path = tree
        .add_sub_assembly(&TreePath::root(), AssemblyId::new(2), "子装配体")
        .expect("子装配应可添加");
    assert_eq!(path.depth(), 1);
    let node = tree.get_node(&path).expect("子装配节点存在");
    assert!(node.is_assembly());
    assert_eq!(node.name(), "子装配体");
}

#[test]
fn depth_first_traversal() {
    let mut tree = AssemblyTree::new(AssemblyId::new(1), "根装配体");
    tree.add_component(
        &TreePath::root(), ComponentId::new(100), PartId::new(1000), "零件-1",
    ).expect("组件应可添加");
    tree.add_component(
        &TreePath::root(), ComponentId::new(101), PartId::new(1001), "零件-2",
    ).expect("组件应可添加");
    let mut count = 0;
    tree.depth_first_traverse(|_, _| count += 1);
    assert_eq!(count, 3);
}

#[test]
fn find_node() {
    let mut tree = AssemblyTree::new(AssemblyId::new(1), "根装配体");
    let path = tree
        .add_component(
            &TreePath::root(), ComponentId::new(100), PartId::new(1000), "零件-1",
        )
        .expect("组件应可添加");
    assert_eq!(
        tree.find_node(NodeId::Component(ComponentId::new(100))),
        Some(&path),
    );
}

#[test]
fn tree_path_relationships() {
    let root = TreePath::root();
    assert!(root.is_root());
    assert_eq!(root.depth(), 0);
    let child = root.child(0);
    assert!(!child.is_root());
    assert_eq!(child.depth(), 1);
    assert_eq!(child.parent(), Some(root.clone()));
    assert!(root.is_ancestor_of(&child));
    assert!(!child.is_ancestor_of(&root));
}

#[test]
fn remove_node_updates_shifted_index() {
    let mut tree = AssemblyTree::new(AssemblyId::new(1), "根装配体");
    let first = tree.add_component(
        &TreePath::root(), ComponentId::new(100), PartId::new(1000), "零件-1",
    ).expect("第一个组件应可添加");
    tree.add_component(
        &TreePath::root(), ComponentId::new(101), PartId::new(1001), "零件-2",
    ).expect("第二个组件应可添加");
    tree.remove_node(&first).expect("第一个组件应可移除");
    assert!(tree.find_node(NodeId::Component(ComponentId::new(100))).is_none());
    assert_eq!(
        tree.find_node(NodeId::Component(ComponentId::new(101))),
        Some(&TreePath::root().child(0)),
    );
}

#[test]
fn component_cannot_own_children() {
    let mut tree = AssemblyTree::new(AssemblyId::new(1), "根装配体");
    let component = tree.add_component(
        &TreePath::root(), ComponentId::new(100), PartId::new(1000), "零件-1",
    ).expect("组件应可添加");
    let result = tree.add_component(
        &component, ComponentId::new(101), PartId::new(1001), "非法子零件",
    );
    assert!(matches!(result, Err(TreeError::CannotAddChildToComponent)));
}
