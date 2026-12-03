//! 显示轮廓的原有向Edge/trim来源；不参与作者、拾取或几何有效性。
use super::TessellatedBRep;
use crate::EdgeId;
use alloc::vec::Vec;

mod mesh;
pub use mesh::{
    tessellate_brep_with_contour_masks, tessellate_brep_with_contours,
    tessellate_brep_with_contours_and_boundary,
};
#[cfg(test)]
mod tests;

/// 原有向边区间；共线点清理后的一条显示侧可以携带多个原边。
#[derive(Debug, Clone, PartialEq)]
pub struct TessellatedBoundarySpan {
    /// 同一BRep中的真实边身份，不是三角边编号。
    pub edge: EdgeId,
    /// 沿输出三角侧的原生参数方向，反向使用保留反向区间。
    pub parameter_range: (f32, f32),
}

/// 三角侧i与顶点i相对；空链明确代表内部剖分或孔桥。
#[derive(Debug, Clone, PartialEq)]
pub struct TessellatedTriangleBoundary {
    /// 仅来自输入修剪环的原边链。
    pub sides: [Vec<TessellatedBoundarySpan>; 3],
}
impl TessellatedTriangleBoundary {
    /// O(1)渲染掩码，不把剖分对角升级为作者边。
    pub fn side_mask(&self) -> u8 {
        self.sides.iter().enumerate().fold(0, |mask, (i, side)| {
            mask | (u8::from(!side.is_empty()) << i)
        })
    }
    #[cfg(test)]
    fn reverse(&mut self) {
        self.sides.swap(1, 2);
        for side in &mut self.sides {
            side.reverse();
            for span in side {
                span.parameter_range = (span.parameter_range.1, span.parameter_range.0);
            }
        }
    }
}

/// 与原网格逐三角对齐的派生信息；None保留旧曲面/曲线显示路径。
#[derive(Debug, Clone)]
pub struct TessellatedBRepContours {
    /// 同次唯一三角化的原坐标、绕序与面来源。
    pub mesh: TessellatedBRep,
    /// 与mesh.triangles等长；只有全Line的Plane修剪面有认证来源。
    pub boundaries: Vec<Option<TessellatedTriangleBoundary>>,
}
