//! 单次/跨来源事件共用的唯一作者表计数；不代替几何或权限准入。
use super::super::DirectBodySource;
use super::DirectBodyEraseError as Error;

/// 返回Topo同单位的六层表、pcurve及全部固定/变长引用，加根、解析/原生关联表。
///
/// 只读、无候选/解码/ID分配；溢出返回Budget。多来源宿主须先按实际定义去重，
/// checked_add聚合并通过同一事件预算，再调用任何单源编辑；本函数不授予source合法性。
pub fn direct_body_erase_source_element_count(source: &DirectBodySource) -> Result<usize, Error> {
    super::super::entry_count::source(source).map_err(|_| Error::Budget)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::direct_body_source::{DirectBodyPlane, PlanarFaceRequest, create_planar_face};
    use alloc::vec::Vec;
    #[test]
    fn source_count_includes_real_tables_roots_and_occurrences_without_allocating_edit_ids() {
        let mut n = 0;
        let source = create_planar_face(
            PlanarFaceRequest {
                plane: DirectBodyPlane {
                    origin: [0.; 3],
                    u_axis: [1., 0., 0.],
                    v_axis: [0., 1., 0.],
                },
                outer: &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
                holes: &[],
                tolerance: 1e-5,
            },
            &mut || {
                n += 1;
                alloc::format!("count-{n}")
            },
        )
        .unwrap();
        // 独立核对真实作者表；v2编码显式保存一个Shell根，不把它误计成缺失根。
        assert_eq!(
            [
                source.vertices.len(),
                source.edges.len(),
                source.loops.len(),
                source.faces.len(),
                source.shells.len(),
                source.solids.len(),
                source.pcurves.len(),
                source.roots.as_ref().unwrap().len(),
                source.analytic_curves.as_ref().map_or(0, Vec::len)
            ],
            [4, 4, 1, 1, 1, 0, 4, 1, 0]
        );
        assert_eq!(source.loops[0].edges.len(), 4);
        assert!(source.faces[0].inner_loops.is_empty());
        assert_eq!(source.shells[0].faces.len(), 1);
        // 16表/根 + 8端点引用 + 12pcurve引用 + 1Face外环 + 4LoopUse + 1ShellUse。
        assert_eq!(direct_body_erase_source_element_count(&source).unwrap(), 42);
        let decoded = source.to_brep().unwrap();
        assert_eq!(
            direct_body_erase_source_element_count(&source).unwrap(),
            rcmg_topo::exact_brep_entry_count(&decoded.topology).unwrap() + decoded.roots.len()
        );
    }
}
