//! 八次移动/还原：按原坐标重新定位，不缓存删除后已经失效的后端句柄。
use super::{
    Dt, Error, HierarchyHintGenerator, HintGenerator, Instant, Point2, Sample, Triangulation,
};

pub(super) fn move_and_restore<L: HintGenerator<f64>>(
    t: &mut Dt<L>,
    source: &[Sample],
) -> Result<(), Box<dyn Error>> {
    for i in 0..8 {
        let original = &source[(i * 7919) % source.len()];
        let position = Point2::new(original.point_m.x, original.point_m.y);
        let moved_position = Point2::new(position.x, position.y + 0.00001);
        // 固定移动先核输入域和无重复；不宣称探针提供失败回滚。
        spade::validate_vertex(&moved_position).map_err(|e| format!("{e:?}"))?;
        assert!(t.locate_vertex(moved_position).is_none());
        let handle = t
            .locate_vertex(position)
            .ok_or("Original site missing")?
            .fix();
        let mut moved = t.remove(handle);
        assert_eq!(moved.source, original.source);
        moved.point_m.y = moved_position.y;
        t.insert(moved).map_err(|e| format!("{e:?}"))?;
        let handle = t
            .locate_vertex(moved_position)
            .ok_or("Moved site missing")?
            .fix();
        let restored = t.remove(handle);
        assert_eq!(restored.source, original.source);
        t.insert(original.clone()).map_err(|e| format!("{e:?}"))?;
    }
    assert_eq!(t.num_vertices(), source.len());
    Ok(())
}

/// 逐步诊断；星形度扫描和日志均在修改计时之外。
pub(super) fn diagnose(source: &[Sample]) -> Result<(), Box<dyn Error>> {
    let mut t = Dt::<HierarchyHintGenerator<f64>>::new();
    for p in source.iter().cloned() {
        t.insert(p).map_err(|e| format!("{e:?}"))?;
    }
    for i in 0..8 {
        let original = &source[(i * 7919) % source.len()];
        let position = Point2::new(original.point_m.x, original.point_m.y);
        let next = Point2::new(position.x, position.y + 0.00001);
        spade::validate_vertex(&next).map_err(|e| format!("{e:?}"))?;
        assert!(t.locate_vertex(next).is_none());
        let vertex = t.locate_vertex(position).ok_or("Original site missing")?;
        let before_degree = vertex.out_edges().count();
        let handle = vertex.fix();
        let start = Instant::now();
        let mut moved = t.remove(handle);
        moved.point_m.y = next.y;
        t.insert(moved).map_err(|e| format!("{e:?}"))?;
        let move_ms = start.elapsed().as_secs_f64() * 1000.;
        let vertex = t.locate_vertex(next).ok_or("Moved site missing")?;
        let moved_degree = vertex.out_edges().count();
        assert_eq!(vertex.data().source, original.source);
        let handle = vertex.fix();
        let start = Instant::now();
        t.remove(handle);
        t.insert(original.clone()).map_err(|e| format!("{e:?}"))?;
        let restore_ms = start.elapsed().as_secs_f64() * 1000.;
        assert_eq!(t.num_vertices(), source.len());
        // 对照：从相同原输入完整重建，包含替换/释放旧图；不能冒充局部更新。
        let start = Instant::now();
        let mut rebuilt = Dt::<HierarchyHintGenerator<f64>>::new();
        for p in source.iter().cloned() {
            rebuilt.insert(p).map_err(|e| format!("{e:?}"))?;
        }
        t = rebuilt;
        let rebuild_restore_ms = start.elapsed().as_secs_f64() * 1000.;
        assert_eq!(t.num_vertices(), source.len());
        println!(
            "{{\"kind\":\"move_diagnostic\",\"points\":{},\"source\":{},\"before_degree\":{before_degree},\"moved_degree\":{moved_degree},\"move_ms\":{move_ms},\"restore_ms\":{restore_ms},\"rebuild_restore_ms\":{rebuild_restore_ms},\"scope\":\"Hierarchy incremental; star scan and stdout excluded; rebuild includes old graph release; source restored each step\"}}",
            source.len(),
            original.source
        );
    }
    Ok(())
}
