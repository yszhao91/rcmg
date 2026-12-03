//! STEP/IGES 私有字段到统一交换元数据合同的映射。

use alloc::{collections::BTreeSet, string::ToString};

use crate::{iges::IgesFile, step::StepFile};

use super::model::{
    ExactExchangeMetadata, ExactExchangeObjectMetadata, ExactExchangeProvenance, ExactSourceRef,
    ExchangeFidelity, ExchangeRepresentationKind,
};

pub(super) fn step(
    file: &StepFile,
    provenance: &ExactExchangeProvenance,
) -> ExactExchangeMetadata {
    let objects = sources(provenance)
        .into_iter()
        .filter_map(|source| match source {
            ExactSourceRef::StepEntity(id) => Some((
                source,
                ExactExchangeObjectMetadata {
                    name: file.entity_name(id).map(ToString::to_string),
                    layer: None,
                    fidelity: ExchangeFidelity::Exact,
                },
            )),
            _ => None,
        })
        .collect();
    ExactExchangeMetadata {
        representation: ExchangeRepresentationKind::ExactBrep,
        document_name: file.product_name().map(ToString::to_string),
        layers: BTreeSet::new(),
        objects,
    }
}

pub(super) fn iges(
    file: &IgesFile,
    provenance: &ExactExchangeProvenance,
) -> ExactExchangeMetadata {
    let mut layers = BTreeSet::new();
    let objects = sources(provenance)
        .into_iter()
        .filter_map(|source| {
            let sequence = match source {
                ExactSourceRef::IgesEntity(sequence)
                | ExactSourceRef::IgesSubentity {
                    entity: sequence, ..
                } => sequence,
                _ => return None,
            };
            let directory = file.directory_metadata(sequence);
            let layer = directory
                .and_then(|metadata| metadata.level)
                .map(|level| level.to_string());
            if let Some(layer) = &layer {
                layers.insert(layer.clone());
            }
            Some((
                source,
                ExactExchangeObjectMetadata {
                    name: directory.and_then(|metadata| metadata.label.clone()),
                    layer,
                    fidelity: ExchangeFidelity::Exact,
                },
            ))
        })
        .collect();
    ExactExchangeMetadata {
        representation: ExchangeRepresentationKind::ExactBrep,
        document_name: file
            .global()
            .product_name
            .clone()
            .or_else(|| {
                let header = file.header().trim();
                (!header.is_empty()).then(|| header.to_string())
            }),
        layers,
        objects,
    }
}

fn sources(provenance: &ExactExchangeProvenance) -> BTreeSet<ExactSourceRef> {
    provenance
        .vertices
        .keys()
        .chain(provenance.edges.keys())
        .chain(provenance.faces.keys())
        .chain(provenance.shells.keys())
        .chain(provenance.solids.keys())
        .copied()
        .collect()
}
