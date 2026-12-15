//! 曲线控制元素的语义选择器；具体曲线负责把选择器映射到原控制数据。

/// 参数曲线控制元素的稳定语义；不包含作者ID、求解变量或存储位置。
///
/// `Major/Minor`表示轴端点，不是轴向量；`Control(index)`为从零开始的
/// 原控制数组索引。某种表示没有对应元素或索引越界时，由原曲线接口返回None。
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveControl {
    /// 有向曲线的起点。
    Start,
    /// 有向曲线的终点。
    End,
    /// 圆/椭圆/双曲线中心，或抛物线顶点。
    Center,
    /// 完整圆的径向控制点。
    Rim,
    /// 中心/顶点加主轴向量得到的端点。
    Major,
    /// 中心/顶点加次轴向量得到的端点。
    Minor,
    /// 原Bezier、B-Spline或有理曲线控制数组的零基索引。
    Control(usize),
}
