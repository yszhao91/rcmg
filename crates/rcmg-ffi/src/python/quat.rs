//! Python bindings for Quat

use super::vec3::PyVec3;
use pyo3::prelude::*;
use rcmg_core::{Quat, XYZ};

/// Quaternion for 3D rotations
#[pyclass(name = "Quat", skip_from_py_object)]
#[derive(Clone, Copy)]
pub struct PyQuat {
    pub(crate) inner: Quat<f32>,
}

#[pymethods]
impl PyQuat {
    /// Create a new quaternion
    #[new]
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self {
            inner: Quat { x, y, z, w },
        }
    }

    /// Identity quaternion
    #[staticmethod]
    pub fn identity() -> Self {
        Self {
            inner: Quat::identity(),
        }
    }

    /// Create quaternion from axis and angle (radians)
    #[staticmethod]
    pub fn from_axis_angle(axis: &PyVec3, angle: f32) -> Self {
        Self {
            inner: Quat::from_axis_angle(XYZ::new(axis.x(), axis.y(), axis.z()), angle),
        }
    }

    /// Create quaternion from Euler angles (radians)
    #[staticmethod]
    pub fn from_euler(roll: f32, pitch: f32, yaw: f32) -> Self {
        Self {
            inner: Quat::from_euler(roll, pitch, yaw),
        }
    }

    /// Get x component
    #[getter]
    pub fn x(&self) -> f32 {
        self.inner.x
    }

    /// Get y component
    #[getter]
    pub fn y(&self) -> f32 {
        self.inner.y
    }

    /// Get z component
    #[getter]
    pub fn z(&self) -> f32 {
        self.inner.z
    }

    /// Get w component
    #[getter]
    pub fn w(&self) -> f32 {
        self.inner.w
    }

    /// Normalize the quaternion
    pub fn normalize(&self) -> Self {
        Self {
            inner: self.inner.normalize(),
        }
    }

    /// Quaternion multiplication
    pub fn __mul__(&self, other: &Self) -> Self {
        Self {
            inner: self.inner * other.inner,
        }
    }

    /// Rotate a vector
    pub fn rotate(&self, v: &PyVec3) -> PyVec3 {
        let vec = XYZ::new(v.x(), v.y(), v.z());
        let result = self.inner.mul_vec3(vec);
        PyVec3::new(result.x, result.y, result.z)
    }

    /// String representation
    pub fn __repr__(&self) -> String {
        format!(
            "Quat({}, {}, {}, {})",
            self.inner.x, self.inner.y, self.inner.z, self.inner.w
        )
    }
}
