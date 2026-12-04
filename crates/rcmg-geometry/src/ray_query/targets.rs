//! 有界混合图元射线批查询；单图元相交继续复用本模块的既有内核。
use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::{Ray3, RayError, RayHit, ray_aabb, ray_plane, ray_sphere, ray_triangle};

/// 一个射线查询目标；坐标沿用调用场景自身单位，输入在查询时完整校验。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RayTarget3 {
    /// 轴对齐包围盒。
    Aabb {
        /// 最小坐标，与射线使用同一长度单位。
        min: XYZ<f64>,
        /// 最大坐标，与射线使用同一长度单位。
        max: XYZ<f64>,
    },
    /// 球体，半径允许为零以表示点目标。
    Sphere {
        /// 球心，与射线使用同一坐标系和长度单位。
        center: XYZ<f64>,
        /// 非负半径，单位同球心坐标。
        radius: f64,
    },
    /// 三角形，命中返回顶点顺序对应的重心坐标。
    Triangle {
        /// 第一个顶点，单位同射线坐标。
        a: XYZ<f64>,
        /// 第二个顶点，单位同射线坐标。
        b: XYZ<f64>,
        /// 第三个顶点，单位同射线坐标。
        c: XYZ<f64>,
    },
    /// 由平面上一点和法线定义的双面平面。
    Plane {
        /// 平面上一点，单位同射线坐标。
        point: XYZ<f64>,
        /// 有限非零法线，无量纲。
        normal: XYZ<f64>,
    },
}

/// 命中图元的类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum RayTargetKind {
    /// 轴对齐包围盒。
    Aabb,
    /// 球体。
    Sphere,
    /// 三角形。
    Triangle,
    /// 平面。
    Plane,
}

/// 单个目标命中；索引对应调用方的 `targets` 输入顺序。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayTargetHit {
    /// 输入目标索引。
    pub target_index: usize,
    /// 图元类型。
    pub kind: RayTargetKind,
    /// 最近非负表面距离。
    pub distance: f64,
    /// 命中位置。
    pub point: XYZ<f64>,
    /// 三角形重心坐标，其他目标为空。
    pub barycentric: Option<[f64; 3]>,
}

/// 批量查询的目标预算；CLI/MCP 等宿主可以使用更严格的协议级限制。
#[derive(Debug, Clone, Copy)]
pub struct RayQueryLimits {
    /// 允许参与单次查询的最大目标数。
    pub max_targets: usize,
}

impl Default for RayQueryLimits {
    fn default() -> Self {
        Self {
            max_targets: 1_048_576,
        }
    }
}

/// 查询错误；目标无效时携带原输入索引，且不返回部分命中。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RayQueryError {
    /// 输入目标数超过调用方预算。
    Budget {
        /// 实际输入数量。
        requested: usize,
        /// 调用方提供的数量上限。
        maximum: usize,
    },
    /// 指定目标的数值或形状合同无效。
    InvalidTarget {
        /// 无效目标在原输入中的索引。
        index: usize,
        /// 原几何核返回的合同错误。
        source: RayError,
    },
}

impl core::fmt::Display for RayQueryError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Budget { requested, maximum } => {
                write!(f, "射线目标数{requested}超过预算{maximum}")
            }
            Self::InvalidTarget { index, source } => {
                write!(f, "射线目标{index}无效：{source}")
            }
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for RayQueryError {}

/// 查询多个不同形状并按距离、输入索引排序；非法目标会使整次调用失败。
/// 数值相同的距离（含正负零）统一按输入索引排序，不改变原单图元命中值。
pub fn ray_query(
    ray: &Ray3,
    targets: &[RayTarget3],
    limits: RayQueryLimits,
) -> Result<Vec<RayTargetHit>, RayQueryError> {
    if targets.len() > limits.max_targets {
        return Err(RayQueryError::Budget {
            requested: targets.len(),
            maximum: limits.max_targets,
        });
    }

    let mut hits = Vec::new();
    for (target_index, target) in targets.iter().enumerate() {
        let (kind, intersection) = match *target {
            RayTarget3::Aabb { min, max } => (RayTargetKind::Aabb, ray_aabb(ray, min, max)),
            RayTarget3::Sphere { center, radius } => {
                (RayTargetKind::Sphere, ray_sphere(ray, center, radius))
            }
            RayTarget3::Triangle { a, b, c } => {
                (RayTargetKind::Triangle, ray_triangle(ray, a, b, c))
            }
            RayTarget3::Plane { point, normal } => {
                (RayTargetKind::Plane, ray_plane(ray, point, normal))
            }
        };
        let intersection = intersection.map_err(|source| RayQueryError::InvalidTarget {
            index: target_index,
            source,
        })?;
        if let Some(RayHit {
            distance,
            point,
            barycentric,
        }) = intersection
        {
            hits.push(RayTargetHit {
                target_index,
                kind,
                distance,
                point,
                barycentric,
            });
        }
    }

    hits.sort_by(|left, right| {
        // +0和-0是同一几何距离；不能先按IEEE符号位破坏原目标身份的平局顺序。
        if left.distance == right.distance {
            left.target_index.cmp(&right.target_index)
        } else {
            left.distance.total_cmp(&right.distance)
        }
    });
    Ok(hits)
}
