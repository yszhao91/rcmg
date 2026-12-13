//! 邻域约束只从同一DT借用；凸裁剪/材料布尔唯一消费Topo。
use super::super::DelaunayError;
use super::VoronoiCell;
use alloc::vec::Vec;
use rcmg_core::{XY, revision::RevisionId};
use rcmg_geometry::{
    Polygon2,
    certified_predicates::{HalfPlane2, HalfPlaneError},
};
use rcmg_topo::{
    BooleanOp,
    polygon::{
        HalfPlaneClip, HalfPlaneClipError, HalfPlaneClipOptions, PolygonError, PolygonOptions,
        PolygonSet, clip_halfplanes_to_box, polygon_boolean_with,
    },
};

/// 有限域裁剪，同一修订和原身份；不是第二份站点作者。
#[derive(Clone, Debug, PartialEq)]
pub struct VoronoiClippedCell {
    /// 源图修订，不单独当跨对象身份。
    pub revision: RevisionId,
    /// 当前cohort最小原ID，原身份仍由图持有。
    pub source_id: u64,
    /// 凸包围裁剪的完整来源/坐标包围；与非凸最终材料分开。
    pub enclosure: HalfPlaneClip,
    /// enclosure原HalfPlane索号到邻站代表原ID；非全图两两比较。
    pub neighbor_sources: Vec<u64>,
    /// 最终多连通材料。来源operand0为原domain，operand1为enclosure单轮廓。
    pub material: PolygonSet,
    /// 凸构造坐标最大绝对包围半径，m；不是最终布尔误差证明。
    pub construction_error_m: f64,
    /// 邻域/域扫描、凸裁剪和布尔累计，不重置阶段预算。
    pub work_units: usize,
}
/// 不返回部分单元，不把数值失败当空材料。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VoronoiClipError {
    /// 来源/工作计数预算或取消。
    Graph(DelaunayError),
    /// 原半平面准入错误。
    Geometry(HalfPlaneError),
    /// 凸裁剪失败。
    Clip(HalfPlaneClipError),
    /// 材料域拒绝，不改变其原语义。
    Material(PolygonError),
    /// 舍入构造包围超出显式材料容差；不能宣称精确材料。
    ConstructionPrecision {
        /// 调用方材料容差，m。
        required_m: f64,
        /// 该次构造最大包围半径，m。
        obtained_m: f64,
    },
}
impl core::fmt::Display for VoronoiClipError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "VoronoiClip: {self:?}")
    }
}
#[cfg(feature = "std")]
impl std::error::Error for VoronoiClipError {}
impl VoronoiCell<'_> {
    /// 有限直边域与此单元相交，含凹形/孔/多片；域外站点仍可影响域内结果。
    /// 域填充遵守options.subject_fill，内部凸环固定NonZero。
    /// max_input_vertices仅计domain输入；邻域/中间表按max_intermediate_records计。
    /// 精确判侧后仍是f64材料：构造包围超过tolerance_m明确拒绝，不暗降精度。
    /// 工作在阶段间累计，单个后端谓词/构造不可抢占；输入只借用。
    pub fn clip_to_domain(
        &self,
        domain: &[Polygon2<f64>],
        options: PolygonOptions,
        mut control: impl FnMut(usize) -> bool,
    ) -> Result<VoronoiClippedCell, VoronoiClipError> {
        use VoronoiClipError as E;
        let mut count = 0usize;
        let total = domain
            .iter()
            .try_fold(0usize, |a, p| a.checked_add(p.vertices.len()))
            .ok_or(E::Material(PolygonError::BudgetExceeded))?;
        if total > options.max_input_vertices {
            return Err(E::Material(PolygonError::BudgetExceeded));
        }
        let mut bounds = [
            XY::new(f64::INFINITY, f64::INFINITY),
            XY::new(f64::NEG_INFINITY, f64::NEG_INFINITY),
        ];
        let mut planes = Vec::new();
        let mut neighbor_sources = Vec::new();
        {
            let mut bill = |n: usize| -> Result<(), E> {
                count = count
                    .checked_add(n)
                    .ok_or(E::Graph(DelaunayError::Capacity))?;
                if count > options.max_work {
                    return Err(E::Graph(DelaunayError::Capacity));
                }
                if !control(count) {
                    return Err(E::Graph(DelaunayError::Cancelled));
                }
                Ok(())
            };
            bill(0)?;
            for q in domain.iter().flat_map(|r| &r.vertices) {
                bill(1)?;
                if !q.x.is_finite() || !q.y.is_finite() {
                    return Err(E::Material(PolygonError::InvalidInput));
                }
                bounds[0].x = bounds[0].x.min(q.x);
                bounds[0].y = bounds[0].y.min(q.y);
                bounds[1].x = bounds[1].x.max(q.x);
                bounds[1].y = bounds[1].y.max(q.y);
            }
            for neighbor in self.neighbors() {
                bill(1)?;
                if planes.len() >= options.max_intermediate_records {
                    return Err(E::Graph(DelaunayError::Capacity));
                }
                planes.push(
                    HalfPlane2::nearer_point(self.site.point_m(), neighbor.point_m())
                        .map_err(E::Geometry)?,
                );
                neighbor_sources.push(neighbor.representative());
            }
        }
        // 空域仍验证PolygonOptions，不能因无点跳过非法容差拒绝。
        if total == 0 {
            bounds = [XY::new(0., 0.); 2];
        }
        let prefix = count;
        let enclosure = clip_halfplanes_to_box(
            bounds,
            &planes,
            HalfPlaneClipOptions {
                max_planes: options.max_intermediate_records,
                max_vertices: options.max_intermediate_records,
                max_work: options.max_work - count,
            },
            |n| control(prefix + n),
        )
        .map_err(E::Clip)?;
        count += enclosure.work_units;
        let error = enclosure
            .polygon
            .vertices
            .iter()
            .zip(&enclosure.vertex_bounds_m)
            .fold(0f64, |r, (p, b)| {
                r.max((p.x - b[0].lower()).abs())
                    .max((p.x - b[0].upper()).abs())
                    .max((p.y - b[1].lower()).abs())
                    .max((p.y - b[1].upper()).abs())
            });
        if !options.tolerance_m.is_finite() || options.tolerance_m <= 0. {
            return Err(E::Material(PolygonError::InvalidInput));
        }
        if error > options.tolerance_m {
            return Err(E::ConstructionPrecision {
                required_m: options.tolerance_m,
                obtained_m: error,
            });
        }
        let prefix = count;
        let mut material_options = options;
        material_options.max_work -= count;
        material_options.clip_fill = rcmg_topo::polygon::PolygonFillRule::NonZero;
        let material = polygon_boolean_with(
            domain,
            core::slice::from_ref(&enclosure.polygon),
            BooleanOp::Intersection,
            material_options,
            |n| control(prefix + n),
        )
        .map_err(E::Material)?;
        count += material.work_units;
        Ok(VoronoiClippedCell {
            revision: self.graph.revision(),
            source_id: self.site.representative(),
            enclosure,
            neighbor_sources,
            material,
            construction_error_m: error,
            work_units: count,
        })
    }
}
