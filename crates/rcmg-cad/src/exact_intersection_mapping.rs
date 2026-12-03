//! 权威交线图子区间到 B-Rep 边子区间的统一强类型映射。

extern crate alloc;

use alloc::vec::Vec;

use rcmg_topo::{EdgeId, FaceId};

use crate::{
    ExactIntersectionEdge, IntersectionEdgeId, IntersectionFaceRef, IntersectionOperand,
    IntersectionParentEdgeId, IntersectionStrandId,
};

/// 一条权威图边子区间在某个操作数中的 B-Rep 实体化或复用记录。
#[derive(Debug, Clone, PartialEq)]
pub struct MaterializedIntersectionEdge {
    /// 当前权威图子边。
    pub graph_edge: IntersectionEdgeId,
    /// 图曲线原生参数中的有效子区间。
    pub graph_subrange: (f32, f32),
    /// arrangement 之前的稳定父边。
    pub parent_edge: IntersectionParentEdgeId,
    /// 几何连续 strand 的稳定身份。
    pub strand_id: IntersectionStrandId,
    /// 当前操作数中的 B-Rep 边。
    pub brep_edge: EdgeId,
    /// B-Rep 曲线原生参数中的有效子区间。
    pub brep_subrange: (f32, f32),
    /// 图子区间正向是否对应 B-Rep 子区间反向。
    pub reversed: bool,
    /// 消费该映射的操作数。
    pub operand: IntersectionOperand,
    /// 当前操作数中的稳定来源面。
    pub source_face: IntersectionFaceRef,
    /// 交线的第一张来源面。
    pub first_face: IntersectionFaceRef,
    /// 交线的第二张来源面。
    pub second_face: IntersectionFaceRef,
    /// 实际生成或拥有该 B-Rep 边的当前叶子面。
    pub leaf_face: FaceId,
    /// 跨曲线表示复用时的参数对应；普通物化保持零分配仿射路径。
    parameterization: Parameterization,
}

#[derive(Debug, Clone, PartialEq)]
enum Parameterization {
    Affine,
    Piecewise(Vec<ParameterPair>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ParameterPair {
    graph: f32,
    brep: f32,
}

impl MaterializedIntersectionEdge {
    /// 只读识别原参数映射策略；领域不能把piecewise当作affine改写端点。
    pub(crate) fn has_affine_parameterization(&self) -> bool {
        matches!(self.parameterization, Parameterization::Affine)
    }

    /// 从权威图边构造完整来源映射，禁止调用点遗漏谱系字段。
    pub(crate) fn new(
        graph_edge: &ExactIntersectionEdge,
        graph_subrange: (f32, f32),
        brep_edge: EdgeId,
        brep_subrange: (f32, f32),
        reversed: bool,
        source_face: IntersectionFaceRef,
        leaf_face: FaceId,
    ) -> Self {
        Self {
            graph_edge: graph_edge.id,
            graph_subrange,
            parent_edge: graph_edge.parent_edge,
            strand_id: graph_edge.strand_id,
            brep_edge,
            brep_subrange,
            reversed,
            operand: source_face.operand,
            source_face,
            first_face: graph_edge.first_face,
            second_face: graph_edge.second_face,
            leaf_face,
            parameterization: Parameterization::Affine,
        }
    }

    /// 从“按图起终点顺序排列”的 B-Rep 参数构造映射。
    ///
    /// 重叠证书返回的两个 B-Rep 参数已经与 `graph_subrange` 的起终点逐一对应，
    /// 但它们不一定符合拓扑边的原生遍历方向。本入口统一把存储区间恢复为原生方向，
    /// 再单独记录图方向是否需要反转，防止调用方同时反转区间和方向标记。
    pub(crate) fn new_from_graph_ordered_brep_parameters(
        graph_edge: &ExactIntersectionEdge,
        graph_subrange: (f32, f32),
        brep_edge: EdgeId,
        brep_parameters_in_graph_order: (f32, f32),
        brep_native_range: (f32, f32),
        source_face: IntersectionFaceRef,
        leaf_face: FaceId,
    ) -> Self {
        let low = brep_parameters_in_graph_order
            .0
            .min(brep_parameters_in_graph_order.1);
        let high = brep_parameters_in_graph_order
            .0
            .max(brep_parameters_in_graph_order.1);
        let brep_subrange = if brep_native_range.1 >= brep_native_range.0 {
            (low, high)
        } else {
            (high, low)
        };
        let reversed = (brep_parameters_in_graph_order.1 - brep_parameters_in_graph_order.0)
            .signum()
            != (brep_subrange.1 - brep_subrange.0).signum();
        Self::new(
            graph_edge,
            graph_subrange,
            brep_edge,
            brep_subrange,
            reversed,
            source_face,
            leaf_face,
        )
    }

    /// 安装经几何认证的分段参数对应，不改变交线拓扑粒度。
    pub(crate) fn set_piecewise_parameterization(&mut self, samples: &[(f32, f32)]) -> bool {
        if !valid_piecewise_samples(
            samples,
            self.graph_subrange,
            self.brep_parameters_in_graph_order(),
        ) {
            return false;
        }
        self.parameterization = Parameterization::Piecewise(
            samples
                .iter()
                .map(|&(graph, brep)| ParameterPair { graph, brep })
                .collect(),
        );
        true
    }

    /// 把 B-Rep 子区间参数映射回对应的权威图子区间参数。
    pub fn graph_parameter_from_brep(&self, parameter: f32) -> Option<f32> {
        if let Parameterization::Piecewise(samples) = &self.parameterization {
            return map_piecewise(parameter, samples, false);
        }
        let brep = if self.reversed {
            (self.brep_subrange.1, self.brep_subrange.0)
        } else {
            self.brep_subrange
        };
        remap_parameter(parameter, brep, self.graph_subrange)
    }

    /// 把权威图子区间参数映射到对应的 B-Rep 子区间参数。
    pub fn brep_parameter_from_graph(&self, parameter: f32) -> Option<f32> {
        if let Parameterization::Piecewise(samples) = &self.parameterization {
            return map_piecewise(parameter, samples, true);
        }
        let brep = if self.reversed {
            (self.brep_subrange.1, self.brep_subrange.0)
        } else {
            self.brep_subrange
        };
        remap_parameter(parameter, self.graph_subrange, brep)
    }

    /// 返回图方向起终点对应的 B-Rep 原生参数。
    pub fn brep_parameters_in_graph_order(&self) -> (f32, f32) {
        if self.reversed {
            (self.brep_subrange.1, self.brep_subrange.0)
        } else {
            self.brep_subrange
        }
    }

    /// 在拓扑切边保留或迁移实体边 ID 后，原子更新该记录的 B-Rep 参数域。
    ///
    /// 仿射映射直接采用新域；分段映射保留内部几何对应，只把图方向两端
    /// 锚定到新子边端点，并重新验证严格单调性。
    pub(crate) fn retarget_brep_edge(
        &mut self,
        brep_edge: EdgeId,
        brep_subrange: (f32, f32),
    ) -> bool {
        if !brep_subrange.0.is_finite()
            || !brep_subrange.1.is_finite()
            || brep_subrange.0 == brep_subrange.1
        {
            return false;
        }
        if let Parameterization::Piecewise(samples) = &self.parameterization {
            let mut updated = samples.clone();
            let oriented = if self.reversed {
                (brep_subrange.1, brep_subrange.0)
            } else {
                brep_subrange
            };
            let Some(first) = updated.first_mut() else {
                return false;
            };
            first.brep = oriented.0;
            let Some(last) = updated.last_mut() else {
                return false;
            };
            last.brep = oriented.1;
            let pairs = updated
                .iter()
                .map(|sample| (sample.graph, sample.brep))
                .collect::<Vec<_>>();
            if !valid_piecewise_samples(&pairs, self.graph_subrange, oriented) {
                return false;
            }
            self.parameterization = Parameterization::Piecewise(updated);
        }
        self.brep_edge = brep_edge;
        self.brep_subrange = brep_subrange;
        true
    }

    /// 返回组合两个映射时必须保留的图参数断点。
    pub(crate) fn graph_parameter_breakpoints(&self) -> Vec<f32> {
        match &self.parameterization {
            Parameterization::Affine => vec![self.graph_subrange.0, self.graph_subrange.1],
            Parameterization::Piecewise(samples) => {
                samples.iter().map(|sample| sample.graph).collect()
            }
        }
    }
}

fn valid_piecewise_samples(
    samples: &[(f32, f32)],
    graph_range: (f32, f32),
    brep_range: (f32, f32),
) -> bool {
    if samples.len() < 2
        || samples[0].0.to_bits() != graph_range.0.to_bits()
        || samples[samples.len() - 1].0.to_bits() != graph_range.1.to_bits()
        || samples[0].1.to_bits() != brep_range.0.to_bits()
        || samples[samples.len() - 1].1.to_bits() != brep_range.1.to_bits()
    {
        return false;
    }
    let graph_direction = (graph_range.1 - graph_range.0).signum();
    let brep_direction = (brep_range.1 - brep_range.0).signum();
    graph_direction != 0.0
        && brep_direction != 0.0
        && samples.windows(2).all(|pair| {
            pair.iter()
                .all(|sample| sample.0.is_finite() && sample.1.is_finite())
                && (pair[1].0 - pair[0].0) * graph_direction > 0.0
                && (pair[1].1 - pair[0].1) * brep_direction > 0.0
        })
}

fn map_piecewise(parameter: f32, samples: &[ParameterPair], graph_to_brep: bool) -> Option<f32> {
    if !parameter.is_finite() {
        return None;
    }
    samples.windows(2).find_map(|pair| {
        let source = if graph_to_brep {
            (pair[0].graph, pair[1].graph)
        } else {
            (pair[0].brep, pair[1].brep)
        };
        let target = if graph_to_brep {
            (pair[0].brep, pair[1].brep)
        } else {
            (pair[0].graph, pair[1].graph)
        };
        remap_parameter(parameter, source, target)
    })
}

fn remap_parameter(parameter: f32, source: (f32, f32), target: (f32, f32)) -> Option<f32> {
    let span = source.1 - source.0;
    // 参数跨度没有固定物理量纲，不能用原点附近的绝对机器 epsilon 判退化。
    // 只要两个有限端点在当前浮点表示中不同，仿射映射就是有定义的。
    if !parameter.is_finite()
        || !span.is_finite()
        || span == 0.0
        || !target.0.is_finite()
        || !target.1.is_finite()
    {
        return None;
    }
    let fraction = (parameter - source.0) / span;
    let boundary_slack = f32::EPSILON * 8.0;
    if !fraction.is_finite() || fraction < -boundary_slack || fraction > 1.0 + boundary_slack {
        return None;
    }
    let bounded_fraction = fraction.clamp(0.0, 1.0);
    Some(target.0 + (target.1 - target.0) * bounded_fraction)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_child_brep_parameter_maps_only_to_graph_subrange() {
        let mapping = MaterializedIntersectionEdge {
            graph_edge: IntersectionEdgeId(3),
            graph_subrange: (4.0, 6.0),
            parent_edge: IntersectionParentEdgeId(1),
            strand_id: IntersectionStrandId(2),
            brep_edge: EdgeId(8),
            brep_subrange: (0.25, 0.5),
            reversed: false,
            operand: IntersectionOperand::Target,
            source_face: IntersectionFaceRef {
                operand: IntersectionOperand::Target,
                face_id: FaceId(4),
            },
            first_face: IntersectionFaceRef {
                operand: IntersectionOperand::Target,
                face_id: FaceId(4),
            },
            second_face: IntersectionFaceRef {
                operand: IntersectionOperand::Tool(0),
                face_id: FaceId(7),
            },
            leaf_face: FaceId(9),
            parameterization: Parameterization::Affine,
        };

        assert_eq!(mapping.graph_parameter_from_brep(0.25), Some(4.0));
        assert_eq!(mapping.graph_parameter_from_brep(0.375), Some(5.0));
        assert_eq!(mapping.graph_parameter_from_brep(0.5), Some(6.0));
        assert_eq!(mapping.graph_parameter_from_brep(0.2), None);
        assert_eq!(mapping.graph_parameter_from_brep(0.6), None);
    }

    #[test]
    fn representable_micro_interval_remains_affine_mappable() {
        let source = (-1.675_680_7e-8, -0.0);
        let target = (3.284_785_7, 3.284_786);

        assert_eq!(remap_parameter(source.0, source, target), Some(target.0));
        assert_eq!(remap_parameter(source.1, source, target), Some(target.1));
        let middle = remap_parameter((source.0 + source.1) * 0.5, source, (3.0, 4.0))
            .expect("可表示的微参数区间必须支持内部仿射映射");
        assert!(middle > 3.0 && middle < 4.0);
        assert_eq!(
            remap_parameter(source.1, (source.1, source.0), target),
            Some(target.0)
        );
    }

    #[test]
    fn reversed_child_mapping_preserves_graph_order() {
        let mut mapping = mapping();
        mapping.reversed = true;
        assert_eq!(mapping.graph_parameter_from_brep(0.25), Some(6.0));
        assert_eq!(mapping.graph_parameter_from_brep(0.5), Some(4.0));
        assert_eq!(mapping.brep_parameters_in_graph_order(), (0.5, 0.25));
    }

    #[test]
    fn graph_child_parameter_maps_back_to_only_its_brep_subrange() {
        let mapping = mapping();
        assert_eq!(mapping.brep_parameter_from_graph(4.0), Some(0.25));
        assert_eq!(mapping.brep_parameter_from_graph(5.0), Some(0.375));
        assert_eq!(mapping.brep_parameter_from_graph(6.0), Some(0.5));
        assert_eq!(mapping.brep_parameter_from_graph(3.0), None);
        assert_eq!(mapping.brep_parameter_from_graph(7.0), None);
    }

    #[test]
    fn graph_ordered_parameters_are_normalized_against_ascending_native_range() {
        let source = mapping();
        let mapping = MaterializedIntersectionEdge::new_from_graph_ordered_brep_parameters(
            &exact_edge(),
            (4.0, 6.0),
            EdgeId(8),
            (0.5, 0.25),
            (0.25, 0.5),
            source.source_face,
            source.leaf_face,
        );

        assert_eq!(mapping.brep_subrange, (0.25, 0.5));
        assert!(mapping.reversed);
        assert_eq!(mapping.brep_parameter_from_graph(4.0), Some(0.5));
        assert_eq!(mapping.brep_parameter_from_graph(6.0), Some(0.25));
    }

    #[test]
    fn graph_ordered_parameters_preserve_descending_native_range() {
        let source = mapping();
        let mapping = MaterializedIntersectionEdge::new_from_graph_ordered_brep_parameters(
            &exact_edge(),
            (4.0, 6.0),
            EdgeId(8),
            (0.5, 0.25),
            (0.5, 0.25),
            source.source_face,
            source.leaf_face,
        );

        assert_eq!(mapping.brep_subrange, (0.5, 0.25));
        assert!(!mapping.reversed);
        assert_eq!(mapping.brep_parameter_from_graph(4.0), Some(0.5));
        assert_eq!(mapping.brep_parameter_from_graph(6.0), Some(0.25));
    }

    fn mapping() -> MaterializedIntersectionEdge {
        MaterializedIntersectionEdge {
            graph_edge: IntersectionEdgeId(3),
            graph_subrange: (4.0, 6.0),
            parent_edge: IntersectionParentEdgeId(1),
            strand_id: IntersectionStrandId(2),
            brep_edge: EdgeId(8),
            brep_subrange: (0.25, 0.5),
            reversed: false,
            operand: IntersectionOperand::Target,
            source_face: IntersectionFaceRef {
                operand: IntersectionOperand::Target,
                face_id: FaceId(4),
            },
            first_face: IntersectionFaceRef {
                operand: IntersectionOperand::Target,
                face_id: FaceId(4),
            },
            second_face: IntersectionFaceRef {
                operand: IntersectionOperand::Tool(0),
                face_id: FaceId(7),
            },
            leaf_face: FaceId(9),
            parameterization: Parameterization::Affine,
        }
    }

    fn exact_edge() -> ExactIntersectionEdge {
        let mut graph = crate::ExactIntersectionGraph::new(1.0e-6).expect("图容差应有效");
        let edge = graph
            .add_segment(
                crate::ExactIntersectionCurve3::Line(crate::ExactLine {
                    origin: rcmg_core::XYZ::ZERO,
                    direction: rcmg_core::XYZ::new(1.0, 0.0, 0.0),
                }),
                (4.0, 6.0),
                IntersectionFaceRef {
                    operand: IntersectionOperand::Target,
                    face_id: FaceId(4),
                },
                IntersectionFaceRef {
                    operand: IntersectionOperand::Tool(0),
                    face_id: FaceId(7),
                },
                alloc::string::String::from("有向参数构造测试"),
            )
            .expect("图边应有效");
        graph.edges[edge.0].clone()
    }

    #[test]
    fn piecewise_mapping_preserves_non_uniform_correspondence_in_both_directions() {
        let mut mapping = mapping();
        assert!(mapping.set_piecewise_parameterization(&[(4.0, 0.25), (5.0, 0.3), (6.0, 0.5),]));
        assert_eq!(mapping.brep_parameter_from_graph(5.0), Some(0.3));
        assert_eq!(mapping.brep_parameter_from_graph(5.5), Some(0.4));
        assert_eq!(mapping.graph_parameter_from_brep(0.4), Some(5.5));
    }
}
