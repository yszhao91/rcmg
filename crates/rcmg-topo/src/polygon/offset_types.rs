use super::PolygonSet;
use alloc::vec::Vec;
use rcmg_curve::offset::stroke::StrokePiece;

/// 生成片与输入路径的映射；不是持久作者身份。
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonStrokePiece {
    /// 开放笔划为原路径下标；材料偏移为normalized_input.boundaries()的下标。
    pub path: usize,
    /// Curve生成片及原路径边/角点/端帽下标。
    pub piece: StrokePiece,
}
/// 偏移结果和逐级来源。零偏移的polygons直接指原输入；其它操作的operand=0
/// 指normalized_input边界，operand=1指generated生成片；各级边参数属于对应快照。
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonOffsetResult {
    /// 正规材料；work_units包含正规化、构造、最终裁剪的累计工作。
    pub polygons: PolygonSet,
    /// 规范化原材料及其原始来源；开放/闭线笔划为空。
    pub normalized_input: PolygonSet,
    /// 与最终布尔B输入顺序一致的生成片，保留连接/端帽与原边区别。
    pub generated: Vec<PolygonStrokePiece>,
}
