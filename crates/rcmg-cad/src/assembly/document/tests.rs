use super::*;

#[test]
fn component_lifecycle_and_statistics_share_one_aggregate() {
    let mut assembly = Assembly::new("测试装配体");
    let part = PartId::new(100);
    assembly.add_part_to_library(part, PartReference::external("test.step"));
    let component = assembly.add_component("零件-1", part).unwrap();
    assembly.fix_component(component).unwrap();
    let statistics = assembly.get_statistics();
    assert_eq!(statistics.total_components, 1);
    assert_eq!(statistics.fixed_components, 1);
}

#[test]
fn part_format_detection_is_case_insensitive() {
    assert_eq!(PartFormat::from_extension("BODY.STEP"), PartFormat::STEP);
    assert_eq!(PartFormat::from_extension("BODY.RCMG"), PartFormat::Native);
}

fn roundtrip_file(extension: &str) {
    let mut assembly = Assembly::new("持久化测试");
    assembly.metadata.author = Some("测试作者".into());
    let part = PartId::new(200);
    assembly.add_part_to_library(part, PartReference::external("part.step"));
    assembly.add_component("组件A", part).unwrap();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join(alloc::format!("assembly.{extension}"));
    assembly.save(path.to_str().unwrap()).unwrap();
    let loaded = Assembly::load(path.to_str().unwrap()).unwrap();
    assert_eq!(loaded.name, assembly.name);
    assert_eq!(loaded.metadata.author, assembly.metadata.author);
    assert_eq!(loaded.components_iter().count(), 1);
}

#[test]
fn binary_yaml_and_json_roundtrip_are_preserved() {
    for extension in ["xor", "xory", "xorj"] { roundtrip_file(extension); }
}
