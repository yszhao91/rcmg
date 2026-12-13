//! 后端行为验证；不把Spade句柄/去重语义直接公开给用户。
use super::*;

pub(super) fn contracts() -> Result<(), Box<dyn Error>> {
    for n in 0..=3 {
        let nodes = (0..n)
            .map(|i| Sample {
                point_m: XY::new(i as f64, 0.),
                source: i,
            })
            .collect();
        let t = Dt::<LastUsedVertexHintGenerator>::bulk_load_stable(nodes)
            .map_err(|e| format!("{e:?}"))?;
        assert_eq!(t.num_vertices(), n);
        assert_eq!(t.num_inner_faces(), 0);
        assert_eq!(t.nearest_neighbor(Point2::new(0., 0.)).is_none(), n == 0);
    }
    let mut duplicates = Dt::<LastUsedVertexHintGenerator>::bulk_load_stable(vec![
        Sample {
            point_m: XY::new(0., 0.),
            source: 0,
        },
        Sample {
            point_m: XY::new(-0., 0.),
            source: 1,
        },
    ])
    .map_err(|e| format!("{e:?}"))?;
    assert_eq!(duplicates.num_vertices(), 1);
    assert_eq!(duplicates.vertices().next().unwrap().data().source, 0);
    duplicates
        .insert(Sample {
            point_m: XY::new(0., 0.),
            source: 2,
        })
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(duplicates.vertices().next().unwrap().data().source, 2);
    // 因而生产Owner必须自己保作者cohort，不能把后端去重/覆盖当作来源保存。
    for coordinate in [f64::NAN, 1e-100, 1e100] {
        assert!(spade::validate_vertex(&Point2::new(coordinate, 0.)).is_err());
    }
    println!(
        "{{\"kind\":\"contracts\",\"status\":\"passed\",\"low_dimensional_sets\":4,\"bulk_duplicate_keeps\":\"first\",\"insert_duplicate\":\"overwrites\",\"min_nonzero_coordinate_m\":{},\"max_coordinate_m\":{},\"scope\":\"Backend only; not source cohorts, cancellation, clipping or production API\"}}",
        spade::MIN_ALLOWED_VALUE,
        spade::MAX_ALLOWED_VALUE
    );
    Ok(())
}

pub(super) fn dual_contract() -> Result<(), Box<dyn Error>> {
    use spade::handles::VoronoiVertex::{Inner, Outer};
    let nodes = [(0., 0.), (1., 0.), (1., 1.), (0., 1.)]
        .into_iter()
        .enumerate()
        .map(|(source, (x, y))| Sample {
            point_m: XY::new(x, y),
            source,
        })
        .collect();
    let mut t =
        Dt::<LastUsedVertexHintGenerator>::bulk_load_stable(nodes).map_err(|e| format!("{e:?}"))?;
    let (mut finite, mut rays, mut zero) = (0, 0, 0);
    for edge in t.undirected_voronoi_edges() {
        match edge.vertices() {
            [Inner(a), Inner(b)] => {
                finite += 1;
                let a = a.circumcenter();
                let b = b.circumcenter();
                assert_eq!((a.x, a.y), (0.5, 0.5));
                assert_eq!((b.x, b.y), (0.5, 0.5));
                zero += usize::from(a == b);
            }
            [Outer(_), Inner(_)] | [Inner(_), Outer(_)] => rays += 1,
            [Outer(_), Outer(_)] => {
                return Err("noncollinear square cannot have a whole-line dual".into());
            }
        }
    }
    assert_eq!((t.num_inner_faces(), finite, rays, zero), (2, 1, 4, 1));
    // 删除后重新按位置取得原来源，绝不复用文档已宣布失效的后端fixed handle。
    let handle = t.nearest_neighbor(Point2::new(0., 0.)).unwrap().fix();
    let removed = t.remove(handle);
    assert_eq!(removed.source, 0);
    assert_eq!(
        t.nearest_neighbor(Point2::new(1., 0.))
            .unwrap()
            .data()
            .source,
        1
    );
    t.insert(removed).map_err(|e| format!("{e:?}"))?;
    assert_eq!(t.num_vertices(), 4);
    println!(
        "{{\"kind\":\"dual_contract\",\"status\":\"passed\",\"triangles\":2,\"finite_dual_edges\":1,\"rays\":4,\"zero_length_cocircular_dual_edges\":1,\"remove_reinsert_source_lookup\":\"passed without reusing invalid handles\"}}"
    );
    Ok(())
}
