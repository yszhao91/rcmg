//! Python bindings for Tensor

use pyo3::prelude::*;
use pyo3::types::PyList;
use rcmg_tensor::Tensor;

/// N-dimensional tensor
#[pyclass(name = "Tensor")]
pub struct PyTensor {
    pub(crate) inner: Tensor<f32>,
}

#[pymethods]
impl PyTensor {
    /// Create a tensor from shape and data
    ///
    /// # Example
    ///
    /// ```python
    /// import rcmg
    /// tensor = rcmg.Tensor([2, 3], [1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    /// ```
    #[new]
    pub fn new(shape: Vec<usize>, data: Vec<f32>) -> PyResult<Self> {
        let tensor = Tensor::new(shape, data)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(format!("{:?}", e)))?;
        Ok(Self { inner: tensor })
    }

    /// Create a zero tensor
    #[staticmethod]
    pub fn zeros(shape: Vec<usize>) -> PyResult<Self> {
        let tensor = Tensor::zeros(shape)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(format!("{:?}", e)))?;
        Ok(Self { inner: tensor })
    }

    /// Create a ones tensor
    #[staticmethod]
    pub fn ones(shape: Vec<usize>) -> PyResult<Self> {
        let tensor = Tensor::ones(shape)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(format!("{:?}", e)))?;
        Ok(Self { inner: tensor })
    }

    /// Get tensor shape
    #[getter]
    pub fn shape(&self) -> Vec<usize> {
        self.inner.shape().to_vec()
    }

    /// Get tensor data as list
    pub fn to_list(&self) -> Vec<f32> {
        self.inner.data().to_vec()
    }

    /// Get element at index
    pub fn get(&self, index: Vec<usize>) -> PyResult<f32> {
        self.inner
            .get(&index)
            .copied()
            .ok_or_else(|| PyErr::new::<pyo3::exceptions::PyIndexError, _>("Index out of bounds"))
    }

    /// Set element at index
    pub fn set(&mut self, index: Vec<usize>, value: f32) -> PyResult<()> {
        self.inner
            .set(&index, value)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyIndexError, _>(format!("{:?}", e)))
    }

    /// Reshape tensor
    pub fn reshape(&self, new_shape: Vec<usize>) -> PyResult<Self> {
        let tensor = self
            .inner
            .reshape(&new_shape)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(format!("{:?}", e)))?;
        Ok(Self { inner: tensor })
    }

    /// Transpose tensor
    pub fn transpose(&self) -> PyResult<Self> {
        let tensor = self
            .inner
            .transpose()
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(format!("{:?}", e)))?;
        Ok(Self { inner: tensor })
    }

    /// Add two tensors
    pub fn __add__(&self, other: &Self) -> PyResult<Self> {
        let tensor = (&self.inner + &other.inner)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(format!("{:?}", e)))?;
        Ok(Self { inner: tensor })
    }

    /// Subtract two tensors
    pub fn __sub__(&self, other: &Self) -> PyResult<Self> {
        let tensor = (&self.inner - &other.inner)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(format!("{:?}", e)))?;
        Ok(Self { inner: tensor })
    }

    /// Multiply two tensors (element-wise)
    pub fn __mul__(&self, other: &Self) -> PyResult<Self> {
        let tensor = (&self.inner * &other.inner)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(format!("{:?}", e)))?;
        Ok(Self { inner: tensor })
    }

    /// Matrix multiplication
    pub fn matmul(&self, other: &Self) -> PyResult<Self> {
        let tensor = self
            .inner
            .matmul(&other.inner)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(format!("{:?}", e)))?;
        Ok(Self { inner: tensor })
    }

    /// Sum all elements
    pub fn sum(&self) -> f32 {
        self.inner.sum()
    }

    /// Mean of all elements
    pub fn mean(&self) -> f32 {
        self.inner.mean()
    }

    /// Maximum element
    pub fn max(&self) -> f32 {
        self.inner.max()
    }

    /// Minimum element
    pub fn min(&self) -> f32 {
        self.inner.min()
    }

    /// String representation
    pub fn __repr__(&self) -> String {
        format!("Tensor(shape={:?}, data=[...])", self.inner.shape())
    }

    /// Convert to NumPy array (zero-copy if possible)
    #[cfg(feature = "numpy")]
    pub fn to_numpy<'py>(&self, py: Python<'py>) -> PyResult<&'py PyAny> {
        use numpy::{PyArray, ToPyArray};
        let shape = self.inner.shape();
        let data = self.inner.data();

        // Create NumPy array
        let array = PyArray::from_slice(py, data);
        let reshaped = array
            .reshape(shape)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(format!("{:?}", e)))?;

        Ok(reshaped.into_py(py).into_ref(py))
    }

    /// Create from NumPy array (zero-copy if possible)
    #[cfg(feature = "numpy")]
    #[staticmethod]
    pub fn from_numpy(array: &PyAny) -> PyResult<Self> {
        use numpy::PyArrayDyn;

        let array: &PyArrayDyn<f32> = array.extract()?;
        let shape = array.shape().to_vec();
        let data = array.to_vec()?;

        let tensor = Tensor::new(shape, data)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(format!("{:?}", e)))?;

        Ok(Self { inner: tensor })
    }
}
