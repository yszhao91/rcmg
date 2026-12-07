//! 多边形材料域公共合同；环复用Geometry原Polygon2，不重复坐标模型。
use alloc::vec::Vec;
use rcmg_geometry::Polygon2;

/// 输入轮廓的填充规则。环可自交、重合；孔的解释由此规则决定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolygonFillRule {
    /// 奇偶规则，方向无关。
    EvenOdd,
    /// 非零有向绕数；孔与外环应相反方向。
    NonZero,
    /// 正绕数，用于有向等距边界重建。
    Positive,
    /// 负绕数；与成熟裁剪库的Negative规则一致，不将顺时针材料误当空集。
    Negative,
}
/// 原边界来源，不以坐标重新猜测永久身份；索引仅属于本次输入快照，不是跨编辑永久ID。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolygonEdgeSource {
    /// 0为A输入、1为B输入；偏移结果指向其生成边界，映射见偏移报告。
    pub operand: u8,
    /// 对应输入轮廓索引。
    pub contour: usize,
    /// 对应输入起点索引。
    pub edge: usize,
    /// 输出方向上的原边`[0,1]`参数；反向时递减。
    pub parameters: [f64; 2],
}
/// 一个有向净环及逐边完整来源（重合边可有多个）。末点不重复首点。
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonBoundary {
    /// 原生f64米制坐标。
    pub polygon: Polygon2<f64>,
    /// 与polygon.vertices等长，第i项属于i到(i+1)%n。
    pub sources: Vec<Vec<PolygonEdgeSource>>,
}
/// 一块连通材料，外环逆时针，孔环顺时针；点接触区域可分开。
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonRegion {
    /// 净外边界。
    pub outer: PolygonBoundary,
    /// 该外环内部的直接孔边界。
    pub holes: Vec<PolygonBoundary>,
}
/// 多连通区域结果；空集为正常成功，不冒充失败。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PolygonSet {
    /// 所有独立材料区域。
    pub regions: Vec<PolygonRegion>,
    /// 已实际计费的候选访问、谓词/距离及边界工作；不是耗时估计。
    pub work_units: usize,
}
impl PolygonSet {
    /// 借用所有有向边界，外环后跟孔环。
    pub fn boundaries(&self) -> impl Iterator<Item = &PolygonBoundary> {
        self.regions
            .iter()
            .flat_map(|r| core::iter::once(&r.outer).chain(&r.holes))
    }
    /// 复制原规范环供后继集合操作；不窄化精度。
    pub fn contours(&self) -> Vec<Polygon2<f64>> {
        self.boundaries().map(|b| b.polygon.clone()).collect()
    }
    /// 离散材料面积估计，m²。不是精确构造或曲线连续面积证书。
    pub fn area_m2(&self) -> Result<f64, PolygonError> {
        self.boundaries().try_fold(0., |sum, b| {
            let value = sum + super::classify::area(&b.polygon.vertices)?;
            if value.is_finite() {
                Ok(value)
            } else {
                Err(PolygonError::NumericResolution)
            }
        })
    }
}
/// 全操作共用的几何与工作预算；预算只控制工作量，不改变合法输入语义。
#[derive(Debug, Clone, Copy)]
pub struct PolygonOptions {
    /// 顶点焊接的绝对距离，m，有限正值；小于此值的细节不获保真保证。
    pub tolerance_m: f64,
    /// A填充规则。
    pub subject_fill: PolygonFillRule,
    /// B填充规则。
    pub clip_fill: PolygonFillRule,
    /// 两输入顶点总数上限，与中间表容量分开，不按辅助记录数量误算输入规模。
    pub max_input_vertices: usize,
    /// 每张中间/输出工作表的记录上限，含重复分割端点、节点、原子边和轮廓容器；不是净顶点数。
    pub max_intermediate_records: usize,
    /// 相交、点定位、焊接访问累计上限，调用方可调整。
    pub max_work: usize,
}
impl Default for PolygonOptions {
    fn default() -> Self {
        Self {
            tolerance_m: 1e-9,
            subject_fill: PolygonFillRule::EvenOdd,
            clip_fill: PolygonFillRule::EvenOdd,
            max_input_vertices: 100_000,
            max_intermediate_records: 100_000,
            max_work: 10_000_000,
        }
    }
}
/// 原子失败，不返回半成品。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolygonError {
    /// 非有限坐标/距离或非法选项。
    InvalidInput,
    /// 工作或结果容量超限。
    BudgetExceeded,
    /// 当前数值域、容差或表示不能区分所需几何。
    NumericResolution,
    /// 分割后边界不能闭合或孔无法归属。
    InvalidTopology,
    /// 调用方取消；输入及旧结果均未修改。
    Cancelled,
    /// 输入空间点不在指定平面内。
    NonPlanar,
}
impl core::fmt::Display for PolygonError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::InvalidInput => "材料域坐标、选项或平面框无效",
            Self::BudgetExceeded => "材料域工作或容量预算耗尽",
            Self::NumericResolution => "材料域数值域或分辨率不足",
            Self::InvalidTopology => "净边界无法闭合或孔无法归属",
            Self::Cancelled => "材料域运算已取消",
            Self::NonPlanar => "轮廓不在给定工作平面内",
        })
    }
}
#[cfg(feature = "std")]
impl std::error::Error for PolygonError {}

pub(super) struct Work<F> {
    pub count: usize,
    pub options: PolygonOptions,
    control: F,
}
impl<F: FnMut(usize) -> bool> Work<F> {
    pub fn new(options: PolygonOptions, control: F) -> Result<Self, PolygonError> {
        if !options.tolerance_m.is_finite() || options.tolerance_m <= 0. {
            return Err(PolygonError::InvalidInput);
        }
        let mut work = Self {
            count: 0,
            options,
            control,
        };
        work.add(0)?;
        Ok(work)
    }
    pub fn add(&mut self, n: usize) -> Result<(), PolygonError> {
        self.count = self
            .count
            .checked_add(n)
            .ok_or(PolygonError::BudgetExceeded)?;
        if self.count > self.options.max_work {
            Err(PolygonError::BudgetExceeded)
        } else if !(self.control)(self.count) {
            Err(PolygonError::Cancelled)
        } else {
            Ok(())
        }
    }
    pub fn capacity(&self, n: usize) -> Result<(), PolygonError> {
        if n > self.options.max_intermediate_records {
            Err(PolygonError::BudgetExceeded)
        } else {
            Ok(())
        }
    }
}

// 私有流水线数据与公共原边来源共享一份定义；不形成第二作者模型。
pub(super) struct Edge {
    pub a: rcmg_core::XY<f64>,
    pub b: rcmg_core::XY<f64>,
    pub source: PolygonEdgeSource,
    pub cuts: Vec<(f64, rcmg_core::XY<f64>)>,
}
pub(super) struct Atom {
    pub from: usize,
    pub to: usize,
    pub sources: Vec<PolygonEdgeSource>,
}
