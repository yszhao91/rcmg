//! Python bindings for Mat4

use super::quat::PyQuat;
use super::vec3::PyVec3;
use pyo3::prelude::*;
use rcmg_core::{Mat4, XYZ, XYZW};

/// 4x4 matrix
#[pyclass(name = "Mat4", skip_from_py_object)]
#[derive(Clone, Copy)]
pub struct PyMat4 {
    pub(crate) inner: Mat4<f32>,
}

#[pymethods]
impl PyMat4 {
    /// Create identity matrix
    #[staticmethod]
    pub fn identity() -> Self {
        Self {
            inner: Mat4::identity(),
        }
    }

    /// Create zero matrix
    #[staticmethod]
    pub fn zero() -> Self {
        Self {
            inner: Mat4::zero(),
        }
    }

    /// Create translation matrix
    #[staticmethod]
    pub fn from_translation(translation: &PyVec3) -> Self {
        Self {
            inner: Mat4::from_translation(XYZ::new(
                translation.x(),
                translation.y(),
                translation.z(),
            )),
        }
    }

    /// Create rotation matrix from quaternion
    #[staticmethod]
    pub fn from_quat(quat: &PyQuat) -> Self {
        Self {
            inner: quat.inner.to_mat4(),
        }
    }

    /// Create scale matrix
    #[staticmethod]
    pub fn from_scale(scale: &PyVec3) -> Self {
        Self {
            inner: Mat4::from_scale(XYZ::new(scale.x(), scale.y(), scale.z())),
        }
    }

    /// Matrix multiplication
    pub fn __mul__(&self, other: &Self) -> Self {
        Self {
            inner: self.inner * other.inner,
        }
    }

    /// Transform a vector
    pub fn transform_point(&self, point: &PyVec3) -> PyVec3 {
        let p = XYZ::new(point.x(), point.y(), point.z());
        let result = (self.inner * XYZW::from_xyz(p, 1.0)).truncate();
        PyVec3::new(result.x, result.y, result.z)
    }

    /// Transpose the matrix
    pub fn transpose(&self) -> Self {
        Self {
            inner: self.inner.transpose(),
        }
    }

    /// String representation
    pub fn __repr__(&self) -> String {
        "Mat4(...)".to_owned()
    }
}
