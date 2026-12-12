//! Python bindings for Vec3

use pyo3::prelude::*;
use rcmg_core::XYZ;

/// 3D vector
#[pyclass(name = "Vec3", skip_from_py_object)]
#[derive(Clone, Copy)]
pub struct PyVec3 {
    inner: XYZ<f32>,
}

#[pymethods]
impl PyVec3 {
    /// Create a new Vec3
    ///
    /// # Example
    ///
    /// ```python
    /// import rcmg
    /// v = rcmg.Vec3(1.0, 2.0, 3.0)
    /// ```
    #[new]
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self {
            inner: XYZ::new(x, y, z),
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

    /// Set x component
    #[setter]
    pub fn set_x(&mut self, x: f32) {
        self.inner.x = x;
    }

    /// Set y component
    #[setter]
    pub fn set_y(&mut self, y: f32) {
        self.inner.y = y;
    }

    /// Set z component
    #[setter]
    pub fn set_z(&mut self, z: f32) {
        self.inner.z = z;
    }

    /// Vector length
    pub fn length(&self) -> f32 {
        self.inner.length()
    }

    /// Normalize the vector
    pub fn normalize(&self) -> Self {
        Self {
            inner: self.inner.normalize(),
        }
    }

    /// Dot product
    pub fn dot(&self, other: &Self) -> f32 {
        self.inner.dot(other.inner)
    }

    /// Cross product
    pub fn cross(&self, other: &Self) -> Self {
        Self {
            inner: self.inner.cross(other.inner),
        }
    }

    /// Add two vectors
    pub fn __add__(&self, other: &Self) -> Self {
        Self {
            inner: self.inner + other.inner,
        }
    }

    /// Subtract two vectors
    pub fn __sub__(&self, other: &Self) -> Self {
        Self {
            inner: self.inner - other.inner,
        }
    }

    /// Multiply by scalar
    pub fn __mul__(&self, scalar: f32) -> Self {
        Self {
            inner: self.inner * scalar,
        }
    }

    /// Divide by scalar
    pub fn __truediv__(&self, scalar: f32) -> Self {
        Self {
            inner: self.inner / scalar,
        }
    }

    /// String representation
    pub fn __repr__(&self) -> String {
        format!("Vec3({}, {}, {})", self.inner.x, self.inner.y, self.inner.z)
    }

    /// Zero vector
    #[staticmethod]
    pub fn zero() -> Self {
        Self {
            inner: XYZ::new(0.0, 0.0, 0.0),
        }
    }

    /// Unit X vector
    #[staticmethod]
    pub fn unit_x() -> Self {
        Self {
            inner: XYZ::new(1.0, 0.0, 0.0),
        }
    }

    /// Unit Y vector
    #[staticmethod]
    pub fn unit_y() -> Self {
        Self {
            inner: XYZ::new(0.0, 1.0, 0.0),
        }
    }

    /// Unit Z vector
    #[staticmethod]
    pub fn unit_z() -> Self {
        Self {
            inner: XYZ::new(0.0, 0.0, 1.0),
        }
    }
}
