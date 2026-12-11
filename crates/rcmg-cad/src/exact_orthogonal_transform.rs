//! 统一的三维正交仿射变换与精确 B-Rep 求值。

use crate::exact_orthogonal_geometry::{
    ExactGeometryTransform, ParameterPolicy, transform_curve, transform_surface,
};
use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId};

/// 允许行列式为 `+1` 或 `-1` 的正交仿射变换。
#[derive(Debug, Clone, Copy)]
pub struct ExactOrthogonalTransform {
    matrix: [[f32; 3]; 3],
    translation: XYZ<f32>,
    determinant: f32,
}
impl ExactOrthogonalTransform {
    /// 从行主序正交矩阵和位移构造变换。
    pub fn new(
        matrix: [[f32; 3]; 3],
        translation: XYZ<f32>,
    ) -> Result<Self, ExactOrthogonalTransformError> {
        if !finite(translation) || matrix.iter().flatten().any(|v| !v.is_finite()) {
            return Err(ExactOrthogonalTransformError::InvalidOrthogonalMatrix);
        }
        let determinant = determinant(matrix);
        let orthogonal = (0..3).all(|r| {
            (0..3).all(|c| {
                let value = dot(matrix[r], matrix[c]);
                (value - if r == c { 1.0 } else { 0.0 }).abs() <= 1.0e-4
            })
        });
        if !orthogonal || (determinant.abs() - 1.0).abs() > 1.0e-4 {
            return Err(ExactOrthogonalTransformError::InvalidOrthogonalMatrix);
        }
        Ok(Self::unchecked(matrix, translation, determinant.signum()))
    }
    /// 从平移和 `[x,y,z,w]` 四元数构造右手刚体变换。
    pub fn from_quaternion_translation(
        translation: XYZ<f32>,
        quaternion: [f32; 4],
    ) -> Result<Self, ExactOrthogonalTransformError> {
        let [mut x, mut y, mut z, mut w] = quaternion;
        let length = (x * x + y * y + z * z + w * w).sqrt();
        if !length.is_finite() || length <= 1.0e-8 || !finite(translation) {
            return Err(ExactOrthogonalTransformError::InvalidQuaternion);
        }
        x /= length;
        y /= length;
        z /= length;
        w /= length;
        Self::new(
            [
                [
                    1.0 - 2.0 * (y * y + z * z),
                    2.0 * (x * y - z * w),
                    2.0 * (x * z + y * w),
                ],
                [
                    2.0 * (x * y + z * w),
                    1.0 - 2.0 * (x * x + z * z),
                    2.0 * (y * z - x * w),
                ],
                [
                    2.0 * (x * z - y * w),
                    2.0 * (y * z + x * w),
                    1.0 - 2.0 * (x * x + y * y),
                ],
            ],
            translation,
        )
    }
    /// 构造平面反射。
    pub fn plane_reflection(
        origin: XYZ<f32>,
        normal: XYZ<f32>,
    ) -> Result<Self, ExactOrthogonalTransformError> {
        let length = normal.length();
        if !finite(origin) || !finite(normal) || !length.is_finite() || length <= 1.0e-8 {
            return Err(ExactOrthogonalTransformError::InvalidPlane);
        }
        let n = normal / length;
        let matrix = [
            [1.0 - 2.0 * n.x * n.x, -2.0 * n.x * n.y, -2.0 * n.x * n.z],
            [-2.0 * n.y * n.x, 1.0 - 2.0 * n.y * n.y, -2.0 * n.y * n.z],
            [-2.0 * n.z * n.x, -2.0 * n.z * n.y, 1.0 - 2.0 * n.z * n.z],
        ];
        Ok(Self::unchecked(
            matrix,
            origin - apply(matrix, origin),
            -1.0,
        ))
    }
    /// 单位变换。
    pub const fn identity() -> Self {
        Self::unchecked(
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            XYZ::new(0.0, 0.0, 0.0),
            1.0,
        )
    }
    /// 返回 `self(before(value))` 的组合变换。
    pub fn compose(self, before: Self) -> Self {
        let matrix = multiply(self.matrix, before.matrix);
        Self::unchecked(
            matrix,
            self.vector(before.translation) + self.translation,
            self.determinant * before.determinant,
        )
    }
    /// 返回逆变换。
    pub fn inverse(self) -> Self {
        let matrix = transpose(self.matrix);
        Self::unchecked(
            matrix,
            apply(matrix, self.translation) * -1.0,
            self.determinant,
        )
    }
    /// 变换空间点。
    pub fn point(self, value: XYZ<f32>) -> XYZ<f32> {
        self.vector(value) + self.translation
    }
    /// 变换极向量。
    pub fn vector(self, value: XYZ<f32>) -> XYZ<f32> {
        apply(self.matrix, value)
    }
    /// 变换轴向量。
    pub fn axial_vector(self, value: XYZ<f32>) -> XYZ<f32> {
        self.vector(value) * self.determinant
    }
    /// 返回正交部分行列式符号。
    pub const fn determinant(self) -> f32 {
        self.determinant
    }
    /// 返回行主序正交矩阵。
    pub const fn matrix(self) -> [[f32; 3]; 3] {
        self.matrix
    }
    /// 返回位移。
    pub const fn translation(self) -> XYZ<f32> {
        self.translation
    }
    pub(crate) const fn from_validated_parts(
        matrix: [[f32; 3]; 3],
        translation: XYZ<f32>,
        determinant: f32,
    ) -> Self {
        Self::unchecked(matrix, translation, determinant)
    }
    const fn unchecked(matrix: [[f32; 3]; 3], translation: XYZ<f32>, determinant: f32) -> Self {
        Self {
            matrix,
            translation,
            determinant,
        }
    }
}

/// 正交变换和精确几何求值错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactOrthogonalTransformError {
    #[doc = "反射或切分平面无效。"]
    InvalidPlane,
    #[doc = "旋转四元数无效。"]
    InvalidQuaternion,
    #[doc = "矩阵不是有效正交矩阵。"]
    InvalidOrthogonalMatrix,
    #[doc = "曲线类型不支持该变换。"]
    UnsupportedCurve(&'static str),
    #[doc = "曲面类型不受当前操作支持。"]
    UnsupportedSurface(&'static str),
    #[doc = "指定面的参数曲线重建失败。"]
    ParameterCurveRebuildFailed(FaceId),
}
impl fmt::Display for ExactOrthogonalTransformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPlane => write!(f, "正交变换的反射平面无效"),
            Self::InvalidQuaternion => write!(f, "正交变换的四元数无效"),
            Self::InvalidOrthogonalMatrix => write!(f, "矩阵不是有限正交矩阵"),
            Self::UnsupportedCurve(k) => write!(f, "曲线不支持正交变换: {k}"),
            Self::UnsupportedSurface(k) => write!(f, "曲面不支持正交变换: {k}"),
            Self::ParameterCurveRebuildFailed(id) => {
                write!(f, "变换后面 {} 的参数曲线重建失败", id.0)
            }
        }
    }
}

/// 使用统一正交内核变换完整 B-Rep，保持拓扑 ID 和邻接关系。
pub fn transform_brep_orthogonal(
    source: &BRepTopology,
    transform: ExactOrthogonalTransform,
    tolerance: f32,
) -> Result<BRepTopology, ExactOrthogonalTransformError> {
    transform_brep_geometry(
        source,
        ExactGeometryTransform::new(transform, 1.0),
        tolerance,
    )
}
pub(crate) fn transform_brep_geometry(
    source: &BRepTopology,
    transform: ExactGeometryTransform,
    tolerance: f32,
) -> Result<BRepTopology, ExactOrthogonalTransformError> {
    let mut output = source.clone();
    for vertex in &mut output.vertices {
        vertex.point = transform.point(vertex.point);
    }
    for edge in &mut output.edges {
        edge.curve = transform_curve(&edge.curve, transform)?;
    }
    let mut rebuild = alloc::vec::Vec::new();
    let translation_only = transform.is_translation();
    for face in &mut output.faces {
        let (surface, policy) = transform_surface(&face.surface, transform)?;
        face.surface = surface;
        // 平移不改变任何曲面的原参数图；重新采样会丢掉解析pcurve与周期边身份。
        let policy = if translation_only {
            ParameterPolicy::Preserve
        } else {
            policy
        };
        if policy == ParameterPolicy::Preserve && transform.handedness() < 0.0 {
            face.reverse_orientation();
        } else if policy == ParameterPolicy::Rebuild {
            rebuild.push(face.id);
        }
    }
    output
        .pcurves
        .retain(|item| !rebuild.contains(&item.face_id));
    for face_id in rebuild {
        crate::exact_import_pcurve::populate_imported_face_pcurves(
            &mut output,
            face_id,
            tolerance.max(1.0e-6),
        )
        .map_err(|_| ExactOrthogonalTransformError::ParameterCurveRebuildFailed(face_id))?;
    }
    Ok(output)
}

fn apply(m: [[f32; 3]; 3], v: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(
        dot(m[0], [v.x, v.y, v.z]),
        dot(m[1], [v.x, v.y, v.z]),
        dot(m[2], [v.x, v.y, v.z]),
    )
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn determinant(m: [[f32; 3]; 3]) -> f32 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}
fn transpose(m: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    [
        [m[0][0], m[1][0], m[2][0]],
        [m[0][1], m[1][1], m[2][1]],
        [m[0][2], m[1][2], m[2][2]],
    ]
}
fn multiply(a: [[f32; 3]; 3], b: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut c = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            c[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    c
}
fn finite(v: XYZ<f32>) -> bool {
    v.x.is_finite() && v.y.is_finite() && v.z.is_finite()
}
