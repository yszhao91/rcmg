//! 直接投影原根/叶目录，揭示具体结构后端；不另建所有权或成熟度登记。
use rcmg_core::LeafStructureBackend;
use serde_json::{Value, json};

fn append<B: LeafStructureBackend>(rows: &mut Vec<Value>, owner: &str, backends: &[B]) {
    rows.extend(backends.iter().map(|b| json!({
        "id":b.id(), "family_id":b.family_id(), "title":b.display_name(), "owner":owner,
        "maturity":format!("{:?}",b.maturity()), "implementation":b.implementation_type(),
        "update_model":format!("{:?}",b.update_model()),
        "dimensionality":format!("{:?}",b.dimensionality()), "workload":b.workload_tags(),
        "capabilities":(0..b.capability_count()).filter_map(|i|b.capability(i)).map(|c|format!("{c:?}")).collect::<Vec<_>>()
    })));
}

/// 原结构目录供示例检索使用；Available 是原登记声明，不是本消费者验收。
#[cfg_attr(target_arch="wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name=structureCatalog))]
pub fn structure_catalog() -> String {
    let mut rows = Vec::new();
    append(
        &mut rows,
        "rcmg-core",
        rcmg_core::structure_catalog::CORE_STRUCTURE_CATALOG,
    );
    append(
        &mut rows,
        "rcmg-linalg",
        rcmg_linalg::structure_catalog::LINALG_STRUCTURE_CATALOG,
    );
    append(
        &mut rows,
        "rcmg-scalar",
        rcmg_scalar::structure_catalog::SCALAR_STRUCTURE_CATALOG,
    );
    append(
        &mut rows,
        "rcmg-geometry",
        rcmg_geometry::structure_catalog::GEOMETRY_STRUCTURE_CATALOG,
    );
    append(
        &mut rows,
        "rcmg-spatial",
        rcmg_spatial::SPATIAL_STRUCTURE_CATALOG,
    );
    append(
        &mut rows,
        "rcmg-constraints",
        rcmg_constraints::CONSTRAINT_STRUCTURE_CATALOG,
    );
    append(
        &mut rows,
        "rcmg-topo",
        rcmg_topo::TOPOLOGY_STRUCTURE_CATALOG,
    );
    append(&mut rows, "rcmg-mesh", rcmg_mesh::MESH_STRUCTURE_CATALOG);
    append(
        &mut rows,
        "rcmg-algo",
        rcmg_algo::ALGORITHM_STRUCTURE_CATALOG,
    );
    append(
        &mut rows,
        "rcmg-cad",
        rcmg_cad::structure_catalog::CAD_STRUCTURE_CATALOG,
    );
    let families = rcmg::architecture::RCMG_STRUCTURE_CATALOG
        .iter()
        .map(|f| {
            json!({
                "id":f.id, "title":f.display_name, "owner":f.owner_crate,
                "maturity":format!("{:?}",f.maturity), "leaf_catalog":f.leaf_catalog,
                "catalog_state":format!("{:?}",f.leaf_catalog_state), "workload":f.cad_workloads,
                "representative_backends":f.representative_backends,
            })
        })
        .collect::<Vec<_>>();
    json!({"families":families,"backends":rows}).to_string()
}
