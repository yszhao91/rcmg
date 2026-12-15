//! RCMG crate 依赖方向与能力登记门禁。

use std::{collections::BTreeSet, fs, path::Path};

use rcmg::architecture::{CRATE_BOUNDARIES, Layer, crate_boundary, dependency_allowed};

#[test]
fn every_workspace_crate_has_one_unique_capability_owner() {
    let crates_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("crates");
    let mut discovered = BTreeSet::new();
    for entry in fs::read_dir(crates_dir).expect("应能读取 RCMG crates 目录") {
        let entry = entry.expect("crate 目录项应有效");
        if entry.path().join("Cargo.toml").is_file() {
            discovered.insert(entry.file_name().to_string_lossy().into_owned());
        }
    }

    let registered = CRATE_BOUNDARIES
        .iter()
        .map(|entry| entry.package.to_owned())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        registered.len(),
        CRATE_BOUNDARIES.len(),
        "能力 owner 存在重复登记"
    );
    assert_eq!(
        discovered, registered,
        "新增或删除 crate 时必须同步能力所有权登记"
    );
}

#[test]
fn internal_dependencies_follow_registered_layer_direction() {
    let crates_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("crates");
    for owner in CRATE_BOUNDARIES {
        let manifest_path = crates_dir.join(owner.package).join("Cargo.toml");
        let manifest = fs::read_to_string(&manifest_path).expect("应能按 UTF-8 读取 crate 清单");
        for dependency in internal_dependencies(&manifest) {
            assert!(
                crate_boundary(dependency).is_some(),
                "{} 依赖了未登记的内部 crate {}",
                owner.package,
                dependency,
            );
            assert!(
                dependency_allowed(owner.package, dependency),
                "禁止的跨层依赖: {} -> {}",
                owner.package,
                dependency,
            );
        }
    }
}

#[test]
fn ffi_geometry_consumption_does_not_open_gpu_dependencies() {
    for dependency in [
        "rcmg-geometry",
        "rcmg-mesh",
        "rcmg-curve",
        "rcmg-spatial",
        "rcmg-topo",
    ] {
        assert!(dependency_allowed("rcmg-ffi", dependency), "{dependency}");
        assert!(!dependency_allowed("rcmg-gpu", dependency), "{dependency}");
    }
    // 原数值/数据消费仍合法，避免几何例外变成仅四项依赖的白名单。
    for dependency in ["rcmg-core", "rcmg-scalar", "rcmg-tensor"] {
        assert!(dependency_allowed("rcmg-ffi", dependency), "{dependency}");
    }
}

#[test]
fn ffi_consumes_only_the_named_algorithm_and_domain_owners() {
    // 只允许点集与草图两个明确的算法来源。GPU、其他领域和反向依赖继续负控。
    assert!(dependency_allowed("rcmg-ffi", "rcmg-cad"));
    assert!(!dependency_allowed("rcmg-gpu", "rcmg-cad"));
    assert!(!dependency_allowed("rcmg-cad", "rcmg-ffi"));
    assert!(dependency_allowed("rcmg-ffi", "rcmg-algo"));
    assert!(!dependency_allowed("rcmg-gpu", "rcmg-algo"));
    for dependency in CRATE_BOUNDARIES {
        if matches!(dependency.layer, Layer::Domain | Layer::Algorithm)
            && !matches!(dependency.package, "rcmg-algo" | "rcmg-cad")
        {
            assert!(
                !dependency_allowed("rcmg-ffi", dependency.package),
                "{}",
                dependency.package,
            );
        }
    }
    // 未登记的编辑器/应用依赖不能借语言绑定例外进入数学库。
    assert!(!dependency_allowed("rcmg-ffi", "xor-app"));
}

#[test]
fn no_registered_layer_depends_back_on_ffi() {
    for source in CRATE_BOUNDARIES {
        assert!(
            !dependency_allowed(source.package, "rcmg-ffi"),
            "{}",
            source.package,
        );
    }
}

fn internal_dependencies(manifest: &str) -> BTreeSet<&str> {
    manifest
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            let (name, _) = line.split_once('=')?;
            let name = name.trim();
            name.starts_with("rcmg-").then_some(name)
        })
        .collect()
}
