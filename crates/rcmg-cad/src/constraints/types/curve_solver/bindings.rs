//! 显式选择可动的曲线系数。索引与作者控制点一致，方向向量和权重均无量纲。
use crate::constraints::{Constraint, EntityId, GeometricEntity};
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
use rcmg_traits::DifferentiableScalar;

pub(crate) fn weight<T>(curve: &ParametricCurve<T>, i: usize) -> Option<&T> {
    match curve {
        ParametricCurve::RationalQuadratic { weight, .. } if i == 1 => Some(weight),
        ParametricCurve::BSpline { weights, .. } => weights.get(i),
        _ => None,
    }
}

pub(crate) fn normal(entity: &GeometricEntity) -> Option<XYZ<f32>> {
    match entity {
        GeometricEntity::Circle { normal, .. }
        | GeometricEntity::Arc { normal, .. }
        | GeometricEntity::Curve(
            ParametricCurve::Circle { normal, .. } | ParametricCurve::CircularArc { normal, .. },
        ) => Some(*normal),
        _ => None,
    }
}

/// 每条曲线只保留一次相同极点的变量。原生变量前缀和未绑定字段不变。
#[derive(Default, Debug, Clone)]
pub(crate) struct Shape {
    pub(crate) axis: bool,
    weights: Vec<usize>,
}

impl Shape {
    pub(crate) fn layout(n: usize, relations: &[Constraint], fixed: &[EntityId]) -> Vec<Self> {
        Self::from_relations(n, relations.iter(), fixed)
    }
    pub(crate) fn from_relations<'a>(
        n: usize,
        relations: impl Iterator<Item = &'a Constraint>,
        fixed: &[EntityId],
    ) -> Vec<Self> {
        let mut result = alloc::vec![Self::default();n];
        for c in relations {
            match *c {
                Constraint::CurveWeight { curve, index, .. }
                    if curve.0 < n && !fixed.contains(&curve) =>
                {
                    let ids = &mut result[curve.0].weights;
                    if let Err(k) = ids.binary_search(&index) {
                        ids.insert(k, index);
                    }
                }
                Constraint::NormalAxis { entity, .. }
                    if entity.0 < n && !fixed.contains(&entity) =>
                {
                    result[entity.0].axis = true
                }
                _ => {}
            }
        }
        result
    }
    pub(crate) fn count(&self) -> usize {
        self.weights.len() + if self.axis { 3 } else { 0 }
    }

    pub(crate) fn append(&self, e: &GeometricEntity, state: &mut Vec<f64>) -> Option<()> {
        if self.axis {
            let p = normal(e)?;
            let d = p.length();
            if !d.is_finite() || d <= 1e-6 {
                return None;
            }
            state.extend([p.x, p.y, p.z].map(|x| f64::from(x / d)));
        }
        if let GeometricEntity::Curve(curve) = e {
            for &i in &self.weights {
                // 用平方根作为优化坐标，试探步越过零也不会把权重翻成负数。
                state.push(libm::sqrt(f64::from(*weight(curve, i)?)));
            }
        }
        Some(())
    }

    pub(crate) fn project<S: DifferentiableScalar>(
        &self,
        curve: &mut ParametricCurve<S>,
        values: &[S],
    ) {
        match curve {
            ParametricCurve::Circle { normal, .. }
            | ParametricCurve::CircularArc { normal, .. }
                if self.axis =>
            {
                *normal = XYZ::new(values[0].clone(), values[1].clone(), values[2].clone());
            }
            ParametricCurve::RationalQuadratic { weight, .. } if !self.weights.is_empty() => {
                *weight = values[0].clone() * values[0].clone();
            }
            ParametricCurve::BSpline { weights, .. } => {
                for (&i, x) in self.weights.iter().zip(values) {
                    weights[i] = x.clone() * x.clone();
                }
            }
            _ => {}
        }
    }

    pub(crate) fn apply(&self, e: &mut GeometricEntity, values: &[f32]) {
        match e {
            GeometricEntity::Circle { normal, .. } | GeometricEntity::Arc { normal, .. }
                if self.axis =>
            {
                *normal = XYZ::new(values[0], values[1], values[2]);
            }
            GeometricEntity::Curve(c) => self.project(c, values),
            _ => {}
        }
    }
}
