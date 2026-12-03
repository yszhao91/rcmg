//! 合法共线覆盖的唯一atom、原材料与身份合同；复用父层原夹具与公共作者链。
use super::*;

#[test]
fn partial_overlap_preserves_one_atom_original_material_and_untouched_identity() {
    let mut allocate = allocator();
    let (source, face) = unit(&mut allocate);
    // 保原Solid/原Face/原两笔十进制f32输入，不替换成更容易的dyadic夹具。
    let first = draw(&source, &face, [0.2, 0.5], [0.8, 0.5], &mut allocate);
    let a = first.endpoint_vertices[0].clone();
    let b = first.endpoint_vertices[1].clone();
    let parent = first.inserted_edges[0].clone();
    let first = first.source;
    let frozen = first.clone();
    let next = draw(&first, &face, [0.4, 0.5], [0.9, 0.5], &mut allocate);
    assert_eq!(first, frozen, "原Source只能借用，不得原地改写");
    assert_eq!(next.source.vertices.len(), first.vertices.len() + 2);
    assert_eq!(next.source.edges.len(), first.edges.len() + 2);
    for vertex in &first.vertices {
        let actual = next
            .source
            .vertices
            .iter()
            .find(|v| v.id == vertex.id)
            .unwrap();
        assert_eq!(actual, vertex);
        assert_eq!(
            actual.position.map(f32::to_bits),
            vertex.position.map(f32::to_bits)
        );
    }
    for edge in first.edges.iter().filter(|e| e.id != parent) {
        assert_eq!(
            next.source.edges.iter().find(|e| e.id == edge.id),
            Some(edge)
        );
    }
    assert!(!next.source.edges.iter().any(|e| e.id == parent));
    assert_eq!(next.source.faces, first.faces);
    assert_eq!(next.source.loops, first.loops);
    assert_eq!(next.source.pcurves, first.pcurves);
    assert_eq!(next.source.shells, first.shells);
    assert_eq!(next.source.solids, first.solids);
    let m = &next.endpoint_vertices[0];
    let c = &next.endpoint_vertices[1];
    let expected = [
        [a.as_str(), m.as_str()],
        [m.as_str(), b.as_str()],
        [b.as_str(), c.as_str()],
    ];
    let mut expected = expected
        .map(|mut pair| {
            pair.sort();
            pair
        })
        .to_vec();
    expected.sort();
    let mut actual = next
        .source
        .edges
        .iter()
        .filter(|e| !source.edges.iter().any(|old| old.id == e.id))
        .map(|e| {
            let mut pair = [e.start_vertex.as_str(), e.end_vertex.as_str()];
            pair.sort();
            pair
        })
        .collect::<Vec<_>>();
    actual.sort();
    assert_eq!(actual, expected, "共享[m,b]只有一个物理atom，不能双份覆盖");
    let mapping = next
        .evolution
        .modified
        .iter()
        .find(|e| e.source.id == parent)
        .unwrap();
    assert_eq!(mapping.source.kind, DirectBodyElementKind::Edge);
    assert_eq!(mapping.results.len(), 2);
    assert_ne!(mapping.results[0].id, mapping.results[1].id);
    let old_edge = first.edges.iter().find(|e| e.id == parent).unwrap();
    let old_line = old_edge.line().unwrap();
    let mut ranges = mapping
        .results
        .iter()
        .map(|item| {
            assert_eq!(item.kind, DirectBodyElementKind::Edge);
            let edge = next.source.edges.iter().find(|e| e.id == item.id).unwrap();
            assert_eq!(edge.line().unwrap(), old_line);
            edge.parameter_range
        })
        .collect::<Vec<_>>();
    ranges.sort_by(|x, y| x[0].total_cmp(&y[0]));
    // 原f32字面值的精确比值：(0.4-0.2)/(0.8-0.2)=1/3。
    let cut = f32::from_bits(1051372203);
    assert_eq!(ranges, [[0., cut], [cut, 1.]]);
    assert_eq!(
        next.inserted_edges.len(),
        1,
        "只新增[b,c]，共享部分不冒新几何"
    );
    let outside = next
        .source
        .edges
        .iter()
        .find(|e| e.id == next.inserted_edges[0])
        .unwrap();
    assert_eq!((&outside.start_vertex, &outside.end_vertex), (&b, c));
    // (f32(0.8)-f32(0.4))/(f32(0.9)-f32(0.4))=13421773/16777215，独立RN。
    assert_eq!(outside.parameter_range, [f32::from_bits(1061997774), 1.]);
    let frame = first
        .faces
        .iter()
        .find(|f| f.id == face)
        .unwrap()
        .plane()
        .unwrap();
    for (id, uv) in [
        (&next.endpoint_vertices[0], [0.4, 0.5]),
        (&next.endpoint_vertices[1], [0.9, 0.5]),
    ] {
        let expected: [f32; 3] = core::array::from_fn(|i| {
            frame.origin[i] + frame.u_axis[i] * uv[0] + frame.v_axis[i] * uv[1]
        });
        assert_eq!(
            next.source
                .vertices
                .iter()
                .find(|v| &v.id == id)
                .unwrap()
                .position,
            expected
        );
    }
    scalar_close(area(&next.source, &face), area(&first, &face));
    scalar_close(volume(&next.source), 1.);
    next.source.to_brep().unwrap();
    #[cfg(feature = "std")]
    {
        let bytes = serde_json::to_vec(&next.source).unwrap();
        let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(reopened, next.source);
        assert_eq!(serde_json::to_vec(&reopened).unwrap(), bytes);
        reopened.to_brep().unwrap();
        assert_eq!(
            serde_json::to_vec(&first).unwrap(),
            serde_json::to_vec(&frozen).unwrap()
        );
    }
}
