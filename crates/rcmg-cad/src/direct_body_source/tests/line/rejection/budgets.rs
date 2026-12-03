//! 紧输入/输出/seed预算和NoOp原契约；均使用同一真实公共Line入口。
use super::*;
#[test]
fn final_source_budget_rejects_after_geometry_plan_before_any_identity_request() {
    let mut allocate = allocator();
    let (source, face) = unit(&mut allocate);
    assert_eq!(
        [
            source.vertices.len(),
            source.edges.len(),
            source.loops.len(),
            source.faces.len(),
            source.shells.len(),
            source.solids.len(),
            source.pcurves.len()
        ],
        [8, 12, 6, 6, 1, 1, 24]
    );
    let original = source.clone();
    let decoded = source.to_brep().unwrap();
    let input = rcmg_topo::exact_brep_entry_count(&decoded.topology).unwrap() + decoded.roots.len();
    assert_eq!(
        input, 192,
        "相同七表另计原Edge两端/pcurve三引用/Face外环/Solid外壳"
    );
    let reference = draw(&source, &face, [0.25, 0.25], [0.75, 0.25], &mut allocate);
    let output = reference.source.to_brep().unwrap();
    let body = rcmg_topo::exact_brep_entry_count(&output.topology).unwrap();
    assert_eq!(body + output.roots.len(), 198);
    // 同一事件seed政策显式保原容器、全部实际Edge；其临时输入列表也收取真实工作项。
    let root_seeds = reference
        .source
        .roots
        .as_ref()
        .unwrap()
        .iter()
        .filter(|r| {
            matches!(
                r.kind,
                DirectBodyElementKind::Solid
                    | DirectBodyElementKind::Loop
                    | DirectBodyElementKind::Vertex
            )
        })
        .count();
    let peak = body + output.topology.shells.len() + output.topology.edges.len() + root_seeds;
    assert_eq!(peak, 211);
    for cap in [input, peak - 1] {
        let budget = DirectBodyLineBudget {
            max_source_elements: cap,
            ..Default::default()
        };
        assert!(matches!(
            insert_planar_face_line(
                &source,
                &face,
                [0.25, 0.25],
                [0.75, 0.25],
                budget,
                &mut || panic!("完整输入/输出或seed工作超预算不得索要持久ID"),
            ),
            Err(DirectBodyLineError::Budget)
        ));
        assert_eq!(source, original);
    }
    let exact = DirectBodyLineBudget {
        max_source_elements: peak,
        ..Default::default()
    };
    let first = changed(
        insert_planar_face_line(
            &source,
            &face,
            [0.25, 0.25],
            [0.75, 0.25],
            exact,
            &mut allocate,
        )
        .unwrap(),
    );
    first.source.to_brep().unwrap();
    assert!(first.primary_face.is_none());
}

#[test]
fn native_duplicate_at_work_budget_is_noop_but_real_new_line_still_requires_plus_one() {
    let mut allocate = allocator();
    let (initial, face) = unit(&mut allocate);
    let ring = rectangle(&initial, &face, 0.25);
    let first = draw(&initial, &face, ring[0], ring[1], &mut allocate);
    let id = first.inserted_edges[0].clone();
    let mut source = first.source;
    reparameterize_line_two_to_four(&mut source, &id);
    let frozen = source.clone();
    // 旧1条Edge只需2半边；真实插入后n=2，原最坏预算必须为8。
    for budget in [
        DirectBodyLineBudget {
            max_plane_edges: 1,
            ..Default::default()
        },
        DirectBodyLineBudget {
            max_arrangement_half_edges: 2,
            ..Default::default()
        },
    ] {
        for pair in [[ring[0], ring[1]], [ring[1], ring[0]]] {
            let result =
                insert_planar_face_line(&source, &face, pair[0], pair[1], budget, &mut || {
                    panic!("边界重复NoOp不得索要ID")
                })
                .unwrap();
            assert!(matches!(result, DirectBodyLineEditResult::NoOp));
        }
        assert!(matches!(
            insert_planar_face_line(&source, &face, ring[1], ring[2], budget, &mut || {
                panic!("真实新增超预算不得索要ID")
            },),
            Err(DirectBodyLineError::Budget)
        ));
        // 精确重复认证前仍验证目标Face，不能以旧线坐标掩盖失效引用。
        assert!(matches!(
            insert_planar_face_line(
                &source,
                "missing-face",
                ring[0],
                ring[1],
                budget,
                &mut || panic!("失效面不得索要ID"),
            ),
            Err(DirectBodyLineError::Source(error))
                if matches!(*error, DirectBodySourceError::MissingReference(_))
        ));
        assert_eq!(source, frozen);
    }
}
