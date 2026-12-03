use crate::assembly::configuration::ConfigurationId;

use super::{OccurrenceStateError, OccurrenceStateStore};

#[test]
fn configuration_parent_cycle_is_rejected_before_write() {
    let mut store = OccurrenceStateStore::new();
    let root = ConfigurationId::new(1);
    let child = ConfigurationId::new(2);
    store.add_configuration(root, "根配置", None).unwrap();
    store.add_configuration(child, "子配置", Some(root)).unwrap();

    let error = store.set_configuration_parent(root, Some(child)).unwrap_err();
    assert_eq!(error, OccurrenceStateError::ConfigurationCycle(root));
    assert_eq!(store.configuration(root).unwrap().parent, None);
}

#[test]
fn referenced_parent_configuration_cannot_be_removed() {
    let mut store = OccurrenceStateStore::new();
    let root = ConfigurationId::new(10);
    let child = ConfigurationId::new(11);
    store.add_configuration(root, "根配置", None).unwrap();
    store.add_configuration(child, "子配置", Some(root)).unwrap();

    let error = store.remove_configuration(root).unwrap_err();
    assert_eq!(error, OccurrenceStateError::ConfigurationHasChildren(root));
}

#[test]
fn active_configuration_must_be_cleared_before_removal() {
    let mut store = OccurrenceStateStore::new();
    let configuration = ConfigurationId::new(20);
    store.add_configuration(configuration, "加工方案", None).unwrap();
    store.set_active_configuration(Some(configuration)).unwrap();

    let error = store.remove_configuration(configuration).unwrap_err();
    assert_eq!(error, OccurrenceStateError::ActiveConfiguration(configuration));
    store.set_active_configuration(None).unwrap();
    assert_eq!(store.remove_configuration(configuration).unwrap().id, configuration);
}
