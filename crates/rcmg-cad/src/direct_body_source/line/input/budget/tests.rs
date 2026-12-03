//! 适配只投影长度，最终Source与Topo原表/引用计数单位必须严格一致。
use super::*;
use crate::direct_body_source::{PlanarFaceRequest, create_planar_face};
#[test]
fn source_and_decoded_topology_count_the_same_native_references_without_allocating_ids() {
    let mut serial = 0;
    let mut allocate = || {
        serial += 1;
        alloc::format!("count-{serial}")
    };
    let source = create_planar_face(
        PlanarFaceRequest {
            plane: crate::direct_body_source::DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            outer: &[[0., 0.], [2., 0.], [2., 2.], [0., 2.]],
            holes: &[],
            tolerance: 1e-5,
        },
        &mut allocate,
    )
    .unwrap();
    let before = source.clone();
    let decoded = source.to_brep().unwrap();
    let count = rcmg_topo::exact_brep_entry_count(&decoded.topology).unwrap() + decoded.roots.len();
    assert_eq!(source_count(&source).unwrap(), count);
    let budget = Budget {
        max_source_elements: count,
        ..Default::default()
    };
    check_source_budget(&source, budget).unwrap();
    check_output_budget(&decoded.topology, decoded.roots.len(), &source, budget).unwrap();
    let short = Budget {
        max_source_elements: count - 1,
        ..budget
    };
    assert!(matches!(
        check_source_budget(&source, short),
        Err(Error::Budget)
    ));
    assert!(matches!(
        check_output_budget(&decoded.topology, decoded.roots.len(), &source, short),
        Err(Error::Budget)
    ));
    assert_eq!(source, before);
}
