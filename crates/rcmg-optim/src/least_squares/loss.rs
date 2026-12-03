//! 残差尺度与稳健 M-estimator。

use alloc::vec::Vec;

/// 非线性最小二乘稳健损失。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum RobustLoss {
    /// 标准平方损失。
    #[default]
    None,
    /// 小残差二次、大残差线性的 Huber 损失。
    Huber {
        /// 二次区与线性区的正分界尺度，单位与已经应用 `residual_scales` 的残差一致。
        scale: f64,
    },
    /// 平滑抑制离群点的 Cauchy 损失。
    Cauchy {
        /// 控制损失由二次增长转为对数增长的正尺度，单位与已缩放残差一致。
        scale: f64,
    },
    /// 对远端离群点赋零权重的 Tukey biweight。
    Tukey {
        /// 残差权重降为零的正截断尺度，单位与已经应用 `residual_scales` 的残差一致。
        scale: f64,
    },
}

impl RobustLoss {
    pub(crate) fn is_valid(self) -> bool {
        match self {
            Self::None => true,
            Self::Huber { scale } | Self::Cauchy { scale } | Self::Tukey { scale } => {
                scale.is_finite() && scale > 0.0
            }
        }
    }
}

pub(crate) struct ResidualEvaluation {
    pub cost: f64,
    pub norm: f64,
    pub metric: Vec<f64>,
}

pub(crate) fn evaluate(
    residual: &[f64],
    scales: Option<&[f64]>,
    loss: RobustLoss,
) -> Option<ResidualEvaluation> {
    if !loss.is_valid()
        || scales.is_some_and(|values| {
            values.len() != residual.len()
                || values
                    .iter()
                    .any(|value| !value.is_finite() || *value <= 0.0)
        })
    {
        return None;
    }
    let mut cost = 0.0;
    let mut norm_squared = 0.0;
    let mut metric = Vec::with_capacity(residual.len());
    for (index, value) in residual.iter().copied().enumerate() {
        let scale = scales.map_or(1.0, |values| values[index]);
        let scaled = scale * value;
        let (rho, weight) = rho_weight(scaled, loss);
        let row_metric = scale * scale * weight;
        cost += rho;
        norm_squared += row_metric * value * value;
        metric.push(row_metric);
    }
    (cost.is_finite() && norm_squared.is_finite() && metric.iter().all(|value| value.is_finite()))
        .then_some(ResidualEvaluation {
            cost,
            norm: norm_squared.sqrt(),
            metric,
        })
}

fn rho_weight(value: f64, loss: RobustLoss) -> (f64, f64) {
    let magnitude = value.abs();
    match loss {
        RobustLoss::None => (0.5 * value * value, 1.0),
        RobustLoss::Huber { scale } if magnitude <= scale => (0.5 * value * value, 1.0),
        RobustLoss::Huber { scale } => (
            scale * (magnitude - 0.5 * scale),
            scale / magnitude.max(f64::MIN_POSITIVE),
        ),
        RobustLoss::Cauchy { scale } => {
            let ratio = value / scale;
            (
                0.5 * scale * scale * libm::log1p(ratio * ratio),
                1.0 / (1.0 + ratio * ratio),
            )
        }
        RobustLoss::Tukey { scale } if magnitude < scale => {
            let ratio = value / scale;
            let remaining = 1.0 - ratio * ratio;
            (
                scale * scale / 6.0 * (1.0 - remaining * remaining * remaining),
                remaining * remaining,
            )
        }
        RobustLoss::Tukey { scale } => (scale * scale / 6.0, 0.0),
    }
}
