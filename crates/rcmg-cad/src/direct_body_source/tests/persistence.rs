//! 内核源实际文件重开，不将此codec测试冒充App项目Writer/Undo验收。
use super::*;

#[test]
fn imprinted_and_pulled_source_file_reopens_with_identical_ids_holes_and_volume() {
    let mut allocate = allocator();
    let original = solid(&mut allocate);
    let face = original
        .faces
        .iter()
        .find(|face| normal(face).x > 0.9)
        .unwrap();
    let ring = rectangle(&original, &face.id, 0.25);
    let painted = imprint_solid_face(&original, &face.id, &ring, &[], &mut allocate).unwrap();
    let pulled =
        pull_solid_face(&painted.source, &painted.primary_face, -0.5, &mut allocate).unwrap();
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../examples/.test-runs/direct-body-source");
    std::fs::create_dir_all(&directory).unwrap();
    let run = tempfile::Builder::new()
        .prefix("source-")
        .tempdir_in(&directory)
        .unwrap();
    for (name, source, expected) in [
        ("painted", &painted.source, 96.0),
        ("pulled", &pulled.source, 94.0),
    ] {
        let path = run.path().join(format!("{name}.direct-body-source"));
        std::fs::write(&path, serde_json::to_vec(source).unwrap()).unwrap();
        let reopened: DirectBodySource =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(&reopened, source);
        near(volume(&reopened), expected);
        let decoded = reopened.to_brep().unwrap();
        for id in source
            .faces
            .iter()
            .map(|face| &face.id)
            .chain(source.edges.iter().map(|edge| &edge.id))
        {
            assert!(decoded.index.contains_key(id));
        }
    }
    near(volume(&original), 96.0);
}
