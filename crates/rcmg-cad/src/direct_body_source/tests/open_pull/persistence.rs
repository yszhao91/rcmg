//! 实际文件重开保源与拓扑身份；不把此codec验收冒充App Writer/Undo或GPU。
use super::*;

#[test]
#[cfg(feature = "std")]
fn locally_pulled_open_shell_file_reopens_with_unchanged_ids_and_area() {
    let mut allocate = allocator();
    let original = partition(&mut allocate);
    let raised =
        pull_open_shell_face(&original.source, &original.primary_face, 1., &mut allocate).unwrap();
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../examples/.test-runs/direct-body-source");
    std::fs::create_dir_all(&directory).unwrap();
    let run = tempfile::Builder::new()
        .prefix("open-pull-")
        .tempdir_in(directory)
        .unwrap();
    let path = run.path().join("raised.direct-body-source");
    std::fs::write(&path, serde_json::to_vec(&raised.source).unwrap()).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(reopened, raised.source);
    near(area(&reopened), 20.);
    near(boundary_length(&reopened), 16.);
    open_disk(&reopened);
}
