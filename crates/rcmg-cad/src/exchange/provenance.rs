//! 协议专用来源映射到统一稳定来源键的转换。

use super::model::{ExactExchangeProvenance, ExactSourceRef};
use crate::iges::IgesBrepProvenance;
use crate::step::StepBrepProvenance;

pub(super) fn step(source: StepBrepProvenance) -> ExactExchangeProvenance {
    ExactExchangeProvenance {
        vertices: source.vertices.into_iter().map(|(key, value)| (ExactSourceRef::StepEntity(key), value)).collect(),
        edges: source.edges.into_iter().map(|(key, value)| (ExactSourceRef::StepEntity(key), value)).collect(),
        faces: source.faces.into_iter().map(|(key, value)| (ExactSourceRef::StepEntity(key), value)).collect(),
        shells: source.shells.into_iter().map(|(key, value)| (ExactSourceRef::StepEntity(key), value)).collect(),
        solids: source.solids.into_iter().map(|(key, value)| (ExactSourceRef::StepEntity(key), value)).collect(),
    }
}

pub(super) fn iges(source: IgesBrepProvenance) -> ExactExchangeProvenance {
    ExactExchangeProvenance {
        vertices: source.vertices.into_iter().map(|(key, value)| (
            ExactSourceRef::IgesSubentity { entity: key.entity, index: key.index }, value,
        )).collect(),
        edges: source.edges.into_iter().map(|(key, value)| (
            ExactSourceRef::IgesSubentity { entity: key.entity, index: key.index }, value,
        )).collect(),
        faces: source.faces.into_iter().map(|(key, value)| (ExactSourceRef::IgesEntity(key), value)).collect(),
        shells: source.shells.into_iter().map(|(key, value)| (ExactSourceRef::IgesEntity(key), value)).collect(),
        solids: source.solids.into_iter().map(|(key, value)| (ExactSourceRef::IgesEntity(key), value)).collect(),
    }
}
