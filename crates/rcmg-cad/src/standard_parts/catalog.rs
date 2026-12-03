//! 内置标准件数据；后续可由相同契约接入企业目录服务。

use super::{
    CatalogSource, ConnectionInterface, InterfaceKind, StandardPartCategory,
    StandardPartDefinition, StandardPartEnvelope,
};

const BEARING_6000_INTERFACES: &[ConnectionInterface] = &[
    axis(),
    cylinder("inner_ring_bore", "shaft_seat", 10.0, 8.0, true),
    cylinder("outer_ring_surface", "housing_seat", 26.0, 8.0, false),
    plane("front_face", "axial_location", 0.0),
    plane("rear_face", "axial_location", 8.0),
];
const BEARING_6202_INTERFACES: &[ConnectionInterface] = &[
    axis(),
    cylinder("inner_ring_bore", "shaft_seat", 15.0, 11.0, true),
    cylinder("outer_ring_surface", "housing_seat", 35.0, 11.0, false),
    plane("front_face", "axial_location", 0.0),
    plane("rear_face", "axial_location", 11.0),
];
const BOLT_M5X16_INTERFACES: &[ConnectionInterface] = &[
    axis(),
    ConnectionInterface {
        id: "external_thread",
        role: "threaded_fastening",
        geometry: InterfaceKind::Thread {
            nominal_diameter: 5.0,
            pitch: 0.8,
            thread_length: 16.0,
            internal: false,
            right_hand: true,
        },
    },
    plane("head_bearing_face", "clamp_face", 0.0),
];
const WASHER_M5_INTERFACES: &[ConnectionInterface] = &[
    axis(),
    cylinder("clearance_bore", "bolt_clearance", 5.3, 1.0, true),
    plane("front_face", "clamp_face", 0.0),
    plane("rear_face", "clamp_face", 1.0),
];
const KEY_4X4X18_INTERFACES: &[ConnectionInterface] = &[ConnectionInterface {
    id: "key_contact",
    role: "torque_transfer",
    geometry: InterfaceKind::KeyContact {
        length: 18.0,
        width: 4.0,
        height: 4.0,
    },
}];
const KEY_6X6X22_INTERFACES: &[ConnectionInterface] = &[ConnectionInterface {
    id: "key_contact",
    role: "torque_transfer",
    geometry: InterfaceKind::KeyContact {
        length: 22.0,
        width: 6.0,
        height: 6.0,
    },
}];
const OIL_PLUG_M10_INTERFACES: &[ConnectionInterface] = &[
    axis(),
    ConnectionInterface {
        id: "external_thread",
        role: "sealed_thread",
        geometry: InterfaceKind::Thread {
            nominal_diameter: 10.0,
            pitch: 1.5,
            thread_length: 10.0,
            internal: false,
            right_hand: true,
        },
    },
    plane("sealing_face", "seal_compression", 0.0),
];

const PARTS: &[StandardPartDefinition] = &[
    StandardPartDefinition {
        catalog_id: "bearing.iso15.6000",
        category: StandardPartCategory::Bearing,
        source: CatalogSource::InternationalStandard,
        standard: "ISO 15",
        designation: "6000",
        name: "深沟球轴承 6000",
        envelope: StandardPartEnvelope::Ring {
            bore_diameter: 10.0,
            outer_diameter: 26.0,
            width: 8.0,
        },
        interfaces: BEARING_6000_INTERFACES,
    },
    StandardPartDefinition {
        catalog_id: "bearing.iso15.6202",
        category: StandardPartCategory::Bearing,
        source: CatalogSource::InternationalStandard,
        standard: "ISO 15",
        designation: "6202",
        name: "深沟球轴承 6202",
        envelope: StandardPartEnvelope::Ring {
            bore_diameter: 15.0,
            outer_diameter: 35.0,
            width: 11.0,
        },
        interfaces: BEARING_6202_INTERFACES,
    },
    StandardPartDefinition {
        catalog_id: "bolt.iso4762.m5x16",
        category: StandardPartCategory::Fastener,
        source: CatalogSource::InternationalStandard,
        standard: "ISO 4762",
        designation: "M5x16",
        name: "内六角圆柱头螺钉 M5x16",
        envelope: StandardPartEnvelope::SocketHeadScrew {
            thread_nominal_diameter: 5.0,
            length: 16.0,
            head_diameter: 8.5,
            head_height: 5.0,
        },
        interfaces: BOLT_M5X16_INTERFACES,
    },
    StandardPartDefinition {
        catalog_id: "washer.iso7089.m5",
        category: StandardPartCategory::Washer,
        source: CatalogSource::InternationalStandard,
        standard: "ISO 7089",
        designation: "5-200 HV",
        name: "平垫圈 5",
        envelope: StandardPartEnvelope::Ring {
            bore_diameter: 5.3,
            outer_diameter: 10.0,
            width: 1.0,
        },
        interfaces: WASHER_M5_INTERFACES,
    },
    StandardPartDefinition {
        catalog_id: "key.din6885a.4x4x18",
        category: StandardPartCategory::ParallelKey,
        source: CatalogSource::NationalStandard,
        standard: "DIN 6885-A",
        designation: "4x4x18",
        name: "A 型平键 4x4x18",
        envelope: StandardPartEnvelope::RectangularPrism {
            length: 18.0,
            width: 4.0,
            height: 4.0,
        },
        interfaces: KEY_4X4X18_INTERFACES,
    },
    StandardPartDefinition {
        catalog_id: "key.din6885a.6x6x22",
        category: StandardPartCategory::ParallelKey,
        source: CatalogSource::NationalStandard,
        standard: "DIN 6885-A",
        designation: "6x6x22",
        name: "A 型平键 6x6x22",
        envelope: StandardPartEnvelope::RectangularPrism {
            length: 22.0,
            width: 6.0,
            height: 6.0,
        },
        interfaces: KEY_6X6X22_INTERFACES,
    },
    StandardPartDefinition {
        catalog_id: "plug.xor.m10x1_5",
        category: StandardPartCategory::Plug,
        source: CatalogSource::Manufacturer,
        standard: "XOR-CAD-MFG-001",
        designation: "M10x1.5",
        name: "带密封端面油塞 M10x1.5",
        envelope: StandardPartEnvelope::Cylinder {
            outer_diameter: 14.0,
            length: 12.0,
            bore_diameter: None,
        },
        interfaces: OIL_PLUG_M10_INTERFACES,
    },
];

const fn axis() -> ConnectionInterface {
    ConnectionInterface {
        id: "axis",
        role: "concentric",
        geometry: InterfaceKind::Axis,
    }
}

const fn cylinder(
    id: &'static str,
    role: &'static str,
    diameter: f64,
    length: f64,
    internal: bool,
) -> ConnectionInterface {
    ConnectionInterface {
        id,
        role,
        geometry: InterfaceKind::Cylinder {
            diameter,
            length,
            internal,
        },
    }
}

const fn plane(id: &'static str, role: &'static str, axial_offset: f64) -> ConnectionInterface {
    ConnectionInterface {
        id,
        role,
        geometry: InterfaceKind::Plane { axial_offset },
    }
}

/// 进程内标准件目录；接口不暴露底层存储，便于替换为企业目录。
pub struct StandardPartCatalog;

impl StandardPartCatalog {
    /// 返回内置目录的全部稳定条目。
    pub const fn all() -> &'static [StandardPartDefinition] {
        PARTS
    }

    /// 按稳定目录 ID 查询一个条目。
    pub fn get(catalog_id: &str) -> Option<&'static StandardPartDefinition> {
        PARTS.iter().find(|part| part.catalog_id == catalog_id)
    }

    /// 惰性遍历指定 BOM 类别的目录条目。
    pub fn by_category(
        category: StandardPartCategory,
    ) -> impl Iterator<Item = &'static StandardPartDefinition> {
        PARTS.iter().filter(move |part| part.category == category)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_ids_are_unique_and_interfaces_are_named() {
        for (index, part) in PARTS.iter().enumerate() {
            assert!(!part.interfaces.is_empty());
            assert!(
                part.interfaces
                    .iter()
                    .all(|interface| !interface.id.is_empty())
            );
            assert!(
                !PARTS[..index]
                    .iter()
                    .any(|existing| existing.catalog_id == part.catalog_id)
            );
        }
    }

    #[test]
    fn bearing_catalog_exposes_both_mating_diameters() {
        let bearing = StandardPartCatalog::get("bearing.iso15.6000").unwrap();
        assert!(bearing.interfaces.iter().any(|interface| matches!(
            interface.geometry,
            InterfaceKind::Cylinder {
                diameter: 10.0,
                internal: true,
                ..
            }
        )));
        assert!(bearing.interfaces.iter().any(|interface| matches!(
            interface.geometry,
            InterfaceKind::Cylinder {
                diameter: 26.0,
                internal: false,
                ..
            }
        )));
    }

    #[test]
    fn category_filter_does_not_leak_other_part_classes() {
        let mut count = 0;
        for part in StandardPartCatalog::by_category(StandardPartCategory::ParallelKey) {
            assert_eq!(part.category, StandardPartCategory::ParallelKey);
            count += 1;
        }
        assert_eq!(count, 2);
    }
}
