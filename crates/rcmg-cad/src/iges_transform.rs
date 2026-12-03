//! IGES Type 124 仿射变换及 Directory Entry 变换链解析。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;

use rcmg_core::{RcmgError, Result, XYZ};

/// IGES Type 124 的三维仿射变换。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IgesTransformation {
    /// 3x3 线性部分，按行存储。
    pub linear: [[f32; 3]; 3],
    /// 平移向量。
    pub translation: XYZ<f32>,
}

impl IgesTransformation {
    /// 单位变换。
    pub const fn identity() -> Self {
        Self {
            linear: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            translation: XYZ::new(0.0, 0.0, 0.0),
        }
    }

    /// 变换一个位置。
    pub fn transform_point(self, point: XYZ<f32>) -> XYZ<f32> {
        self.transform_vector(point) + self.translation
    }

    /// 变换一个方向或位移。
    pub fn transform_vector(self, vector: XYZ<f32>) -> XYZ<f32> {
        XYZ::new(
            self.linear[0][0] * vector.x + self.linear[0][1] * vector.y + self.linear[0][2] * vector.z,
            self.linear[1][0] * vector.x + self.linear[1][1] * vector.y + self.linear[1][2] * vector.z,
            self.linear[2][0] * vector.x + self.linear[2][1] * vector.y + self.linear[2][2] * vector.z,
        )
    }

    /// 返回 `self(other(point))` 的组合变换。
    pub fn compose(self, other: Self) -> Self {
        let mut linear = [[0.0; 3]; 3];
        for (row, values) in linear.iter_mut().enumerate() {
            for (column, value) in values.iter_mut().enumerate() {
                *value = (0..3).map(|index| self.linear[row][index] * other.linear[index][column]).sum();
            }
        }
        Self {
            linear,
            translation: self.transform_vector(other.translation) + self.translation,
        }
    }

    /// 若线性部分是刚体、镜像或均匀缩放，返回绝对缩放量。
    pub fn similarity_scale(self, tolerance: f32) -> Option<f32> {
        let columns = [
            XYZ::new(self.linear[0][0], self.linear[1][0], self.linear[2][0]),
            XYZ::new(self.linear[0][1], self.linear[1][1], self.linear[2][1]),
            XYZ::new(self.linear[0][2], self.linear[1][2], self.linear[2][2]),
        ];
        let scale = columns[0].length();
        if !scale.is_finite() || scale <= tolerance { return None }
        let limit = tolerance.max(scale * tolerance);
        if columns.iter().any(|column| (column.length() - scale).abs() > limit)
            || columns[0].dot(columns[1]).abs() > limit * scale
            || columns[0].dot(columns[2]).abs() > limit * scale
            || columns[1].dot(columns[2]).abs() > limit * scale
        {
            return None;
        }
        Some(scale)
    }

    /// 使用逆转置变换法向；奇异矩阵返回错误。
    pub fn transform_normal(self, normal: XYZ<f32>) -> Result<XYZ<f32>> {
        let inverse = inverse(self.linear).ok_or_else(|| parse_error("IGES Type 124 线性矩阵奇异"))?;
        let transformed = XYZ::new(
            inverse[0][0] * normal.x + inverse[1][0] * normal.y + inverse[2][0] * normal.z,
            inverse[0][1] * normal.x + inverse[1][1] * normal.y + inverse[2][1] * normal.z,
            inverse[0][2] * normal.x + inverse[1][2] * normal.y + inverse[2][2] * normal.z,
        );
        let length = transformed.length();
        if !length.is_finite() || length <= 1.0e-12 {
            return Err(parse_error("IGES Type 124 变换后的法向退化"));
        }
        Ok(transformed / length)
    }

    /// 判断是否为数值单位变换。
    pub fn is_identity(self, tolerance: f32) -> bool {
        let identity = Self::identity();
        (self.translation - identity.translation).length() <= tolerance
            && self.linear.iter().flatten().zip(identity.linear.iter().flatten())
                .all(|(left, right)| (*left - *right).abs() <= tolerance)
    }
}

pub(crate) fn parse_transformation(params: &[&str]) -> Result<IgesTransformation> {
    if params.len() < 13 { return Err(parse_error("IGES Type 124 参数不足")) }
    let mut values = [0.0_f32; 12];
    for (target, source) in values.iter_mut().zip(params.iter().skip(1)) {
        *target = real(source)?;
    }
    Ok(IgesTransformation {
        linear: [
            [values[0], values[1], values[2]],
            [values[4], values[5], values[6]],
            [values[8], values[9], values[10]],
        ],
        translation: XYZ::new(values[3], values[7], values[11]),
    })
}

pub(crate) fn resolve_transformation(
    entity: i32,
    references: &BTreeMap<i32, i32>,
    transformations: &BTreeMap<i32, IgesTransformation>,
) -> Result<IgesTransformation> {
    let mut result = IgesTransformation::identity();
    let mut current = entity;
    let mut visited = BTreeSet::new();
    while let Some(reference) = references.get(&current).copied() {
        if !visited.insert(reference) {
            return Err(parse_error(format!("IGES Directory Entry 变换引用形成循环: D{reference}")));
        }
        let transformation = transformations.get(&reference)
            .copied().ok_or_else(|| parse_error(format!("IGES 缺少 Type 124 变换 D{reference}")))?;
        result = transformation.compose(result);
        current = reference;
    }
    Ok(result)
}

fn inverse(value: [[f32; 3]; 3]) -> Option<[[f32; 3]; 3]> {
    let determinant = value[0][0] * (value[1][1] * value[2][2] - value[1][2] * value[2][1])
        - value[0][1] * (value[1][0] * value[2][2] - value[1][2] * value[2][0])
        + value[0][2] * (value[1][0] * value[2][1] - value[1][1] * value[2][0]);
    if !determinant.is_finite() || determinant.abs() <= 1.0e-20 { return None }
    let inverse = 1.0 / determinant;
    Some([
        [(value[1][1] * value[2][2] - value[1][2] * value[2][1]) * inverse,
            (value[0][2] * value[2][1] - value[0][1] * value[2][2]) * inverse,
            (value[0][1] * value[1][2] - value[0][2] * value[1][1]) * inverse],
        [(value[1][2] * value[2][0] - value[1][0] * value[2][2]) * inverse,
            (value[0][0] * value[2][2] - value[0][2] * value[2][0]) * inverse,
            (value[0][2] * value[1][0] - value[0][0] * value[1][2]) * inverse],
        [(value[1][0] * value[2][1] - value[1][1] * value[2][0]) * inverse,
            (value[0][1] * value[2][0] - value[0][0] * value[2][1]) * inverse,
            (value[0][0] * value[1][1] - value[0][1] * value[1][0]) * inverse],
    ])
}

fn real(value: &str) -> Result<f32> {
    value.trim().replace(['D', 'd'], "E").parse()
        .map_err(|_| parse_error(format!("IGES Type 124 实数无效: {value}")))
}

fn parse_error(message: impl Into<alloc::string::String>) -> RcmgError {
    RcmgError::ParseError(message.into())
}
