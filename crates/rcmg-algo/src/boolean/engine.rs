//! 双向 BSP 实体布尔编排与拓扑重建。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_spatial::bsp_tree::{BSPTree, Triangle};
use rcmg_topo::{TopologyBuilder, TopologyMesh};

use super::cleanup;
use super::clip::{self, CoplanarPolicy};
use super::{BooleanError, BooleanOp};

/// 布尔运算清理与规模诊断。
#[derive(Debug, Clone, Copy, Default)]
pub struct BooleanDiagnostics {
    /// 左操作数在校验和裁剪前的输入三角形数量。
    pub input_triangles_a: usize,
    /// 右操作数在校验和裁剪前的输入三角形数量。
    pub input_triangles_b: usize,
    /// 布尔裁剪并完成全部清理后的输出三角形数量。
    pub output_triangles: usize,
    /// 由公共Geometry核确认为严格共线/重复点而移除的退化三角形数量。
    pub removed_degenerate: usize,
    /// 在容差范围内具有相同几何与绕序语义而被移除的重复三角形数量。
    pub removed_duplicate: usize,
    /// 位于结果实体内部、不应出现在最终边界上的三角形数量。
    pub removed_internal: usize,
}

/// 布尔运算结果。
#[derive(Debug, Clone)]
pub struct BooleanResult {
    /// 清理后的有向边界三角形，可直接用于后续几何处理或渲染。
    pub triangles: Vec<Triangle>,
    /// 可选的关联拓扑重建结果；禁用重建时为 `None`。
    pub mesh: Option<TopologyMesh>,
    /// 本次运算的输入规模、输出规模与清理统计。
    pub diagnostics: BooleanDiagnostics,
}

/// 对闭合定向三角实体执行双向 BSP 布尔运算。
pub struct BooleanEngine {
    /// 几何判定、裁剪、去重和拓扑焊接共用的模型空间绝对容差。
    pub tolerance: f32,
    /// 是否将清理后的三角边界重建为顶点、边和面的拓扑网格。
    pub enable_topology_rebuild: bool,
}

impl BooleanEngine {
    /// 创建布尔引擎；合法正容差沿用不小于`1e-8`的旧下限。
    /// 非有限、零或负配置保留原值，由`execute`显式拒绝，不能静默修正为成功。
    pub fn new(tolerance: f32) -> Self {
        Self {
            tolerance: if tolerance.is_finite() && tolerance > 0. {
                tolerance.max(1.0e-8)
            } else {
                tolerance
            },
            enable_topology_rebuild: true,
        }
    }
    /// 配置是否执行拓扑重建，并返回更新后的引擎。
    ///
    /// 关闭后仍会完成 BSP 裁剪与三角形清理，但结果中的 `mesh` 为 `None`。
    pub fn with_topology_rebuild(mut self, enable: bool) -> Self {
        self.enable_topology_rebuild = enable;
        self
    }
    /// 对两个闭合、有向且满足容差质量要求的三角实体执行指定布尔运算。
    ///
    /// 运算使用双向 BSP 分类处理相交面和共面面，随后统一移除退化、重复及
    /// 内部三角形。若启用拓扑重建，则使用同一容差生成 [`TopologyMesh`]。
    /// 两个输入同时为空或任一非空输入不满足几何有效性时返回
    /// [`BooleanError::InvalidGeometry`]；重建无法保留全部有向面时返回
    /// [`BooleanError::TopologyFailed`]，不会以空网格代替被删除的合法边界。
    pub fn execute(
        &self,
        triangles_a: Vec<Triangle>,
        triangles_b: Vec<Triangle>,
        op: BooleanOp,
    ) -> Result<BooleanResult, BooleanError> {
        if !self.tolerance.is_finite()
            || self.tolerance <= 0.0
            || (triangles_a.is_empty() && triangles_b.is_empty())
        {
            return Err(BooleanError::InvalidGeometry);
        }
        cleanup::valid_input(&triangles_a)?;
        cleanup::valid_input(&triangles_b)?;
        let input_a = triangles_a.len();
        let input_b = triangles_b.len();
        let raw = self.dispatch(triangles_a, triangles_b, op)?;
        let (triangles, cleanup) = cleanup::triangles(raw, self.tolerance)?;
        let mesh = if self.enable_topology_rebuild {
            Some(
                TopologyBuilder::new(self.tolerance)
                    .rebuild(&triangles)
                    .map_err(|_| BooleanError::TopologyFailed)?,
            )
        } else {
            None
        };
        Ok(BooleanResult {
            diagnostics: BooleanDiagnostics {
                input_triangles_a: input_a,
                input_triangles_b: input_b,
                output_triangles: triangles.len(),
                removed_degenerate: cleanup.removed_degenerate,
                removed_duplicate: cleanup.removed_duplicate,
                removed_internal: cleanup.removed_internal,
            },
            triangles,
            mesh,
        })
    }

    fn dispatch(
        &self,
        a: Vec<Triangle>,
        b: Vec<Triangle>,
        op: BooleanOp,
    ) -> Result<Vec<Triangle>, BooleanError> {
        if a.is_empty() {
            return Ok(match op {
                BooleanOp::Union | BooleanOp::SymmetricDifference => b,
                _ => Vec::new(),
            });
        }
        if b.is_empty() {
            return Ok(match op {
                BooleanOp::Union | BooleanOp::Difference | BooleanOp::SymmetricDifference => a,
                _ => Vec::new(),
            });
        }
        let tree_a =
            BSPTree::from_triangles(a.clone(), self.tolerance).map_err(super::clip::bsp_error)?;
        let tree_b =
            BSPTree::from_triangles(b.clone(), self.tolerance).map_err(super::clip::bsp_error)?;
        let root_a = tree_a.root.as_ref().ok_or(BooleanError::InvalidGeometry)?;
        let root_b = tree_b.root.as_ref().ok_or(BooleanError::InvalidGeometry)?;
        let mut result = Vec::new();
        match op {
            BooleanOp::Union => {
                result.extend(clip::outside(
                    &a,
                    root_b,
                    self.tolerance,
                    CoplanarPolicy::KeepSame,
                )?);
                result.extend(clip::outside(
                    &b,
                    root_a,
                    self.tolerance,
                    CoplanarPolicy::Discard,
                )?);
            }
            BooleanOp::Intersection => {
                result.extend(clip::inside(
                    &a,
                    root_b,
                    self.tolerance,
                    CoplanarPolicy::KeepSame,
                )?);
                result.extend(clip::inside(
                    &b,
                    root_a,
                    self.tolerance,
                    CoplanarPolicy::Discard,
                )?);
            }
            BooleanOp::Difference => {
                result.extend(clip::outside(
                    &a,
                    root_b,
                    self.tolerance,
                    CoplanarPolicy::KeepOpposite,
                )?);
                result.extend(
                    clip::inside(&b, root_a, self.tolerance, CoplanarPolicy::Discard)?
                        .into_iter()
                        .map(clip::reversed),
                );
            }
            BooleanOp::SymmetricDifference => {
                result.extend(clip::outside(
                    &a,
                    root_b,
                    self.tolerance,
                    CoplanarPolicy::Discard,
                )?);
                result.extend(clip::outside(
                    &b,
                    root_a,
                    self.tolerance,
                    CoplanarPolicy::Discard,
                )?);
                // XOR 的内部交界成为空腔边界，必须保留并反转双方 inside 片。
                result.extend(
                    clip::inside(&a, root_b, self.tolerance, CoplanarPolicy::Discard)?
                        .into_iter()
                        .map(clip::reversed),
                );
                result.extend(
                    clip::inside(&b, root_a, self.tolerance, CoplanarPolicy::Discard)?
                        .into_iter()
                        .map(clip::reversed),
                );
            }
        }
        Ok(result)
    }
}

impl Default for BooleanEngine {
    fn default() -> Self {
        Self::new(1.0e-6)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcmg_core::XYZ;

    fn triangle(z: f32) -> Triangle {
        Triangle::new(
            XYZ::new(0.0, 0.0, z),
            XYZ::new(1.0, 0.0, z),
            XYZ::new(0.0, 1.0, z),
        )
    }
    #[test]
    fn empty_pair_is_invalid() {
        assert!(
            BooleanEngine::default()
                .execute(Vec::new(), Vec::new(), BooleanOp::Union)
                .is_err()
        );
    }
    #[test]
    fn union_with_empty_preserves_input() {
        let result = BooleanEngine::default()
            .execute(alloc::vec![triangle(0.0)], Vec::new(), BooleanOp::Union)
            .unwrap();
        assert_eq!(result.triangles.len(), 1);
    }
    #[test]
    fn identical_union_is_not_empty() {
        let result = BooleanEngine::default()
            .execute(
                alloc::vec![triangle(0.0)],
                alloc::vec![triangle(0.0)],
                BooleanOp::Union,
            )
            .unwrap();
        assert_eq!(result.triangles.len(), 1);
    }
}
