//! Python bindings for Tensor

use pyo3::prelude::*;
use rcmg_tensor::Tensor;

/// N-dimensional tensor
#[pyclass(name = "Tensor")]
pub struct PyTensor {
    pub(crate) inner: Tensor,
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
        let tensor = {
            checked_shape(&shape)?;
            Tensor::from_slice(&data, shape)
                .ok_or_else(|| value_error("Shape/data length mismatch"))?
        };
        Ok(Self { inner: tensor })
    }

    /// Create a zero tensor
    #[staticmethod]
    pub fn zeros(shape: Vec<usize>) -> PyResult<Self> {
        let tensor = {
            checked_shape(&shape)?;
            Tensor::zeros(shape)
        };
        Ok(Self { inner: tensor })
    }

    /// Create a ones tensor
    #[staticmethod]
    pub fn ones(shape: Vec<usize>) -> PyResult<Self> {
        let tensor = {
            checked_shape(&shape)?;
            Tensor::ones(shape)
        };
        Ok(Self { inner: tensor })
    }

    /// Get tensor shape
    #[getter]
    pub fn shape(&self) -> Vec<usize> {
        self.inner.shape.to_vec()
    }

    /// Get tensor data as list
    pub fn to_list(&self) -> Vec<f32> {
        self.inner.data.to_vec()
    }

    /// Get element at index
    pub fn get(&self, index: Vec<usize>) -> PyResult<f32> {
        self.inner
            .get(&index)
            .ok_or_else(|| PyErr::new::<pyo3::exceptions::PyIndexError, _>("Index out of bounds"))
    }

    /// Set element at index
    pub fn set(&mut self, index: Vec<usize>, value: f32) -> PyResult<()> {
        if self.inner.set(&index, value) {
            Ok(())
        } else {
            Err(pyo3::exceptions::PyIndexError::new_err(
                "Index out of bounds",
            ))
        }
    }

    /// Reshape tensor
    pub fn reshape(&self, new_shape: Vec<usize>) -> PyResult<Self> {
        checked_shape(&new_shape)?;
        let tensor = self
            .inner
            .reshape(new_shape)
            .ok_or_else(|| value_error("Incompatible tensor shape or rank"))?;
        Ok(Self { inner: tensor })
    }

    /// Transpose tensor
    pub fn transpose(&self) -> PyResult<Self> {
        let tensor = self
            .inner
            .transpose()
            .ok_or_else(|| value_error("Incompatible tensor shape or rank"))?;
        Ok(Self { inner: tensor })
    }

    /// Add two tensors
    pub fn __add__(&self, other: &Self) -> PyResult<Self> {
        let tensor = self
            .inner
            .add(&other.inner)
            .ok_or_else(|| value_error("Incompatible tensor shape or rank"))?;
        Ok(Self { inner: tensor })
    }

    /// Subtract two tensors
    pub fn __sub__(&self, other: &Self) -> PyResult<Self> {
        let tensor = self
            .inner
            .sub(&other.inner)
            .ok_or_else(|| value_error("Incompatible tensor shape or rank"))?;
        Ok(Self { inner: tensor })
    }

    /// Multiply two tensors (element-wise)
    pub fn __mul__(&self, other: &Self) -> PyResult<Self> {
        let tensor = self
            .inner
            .mul(&other.inner)
            .ok_or_else(|| value_error("Incompatible tensor shape or rank"))?;
        Ok(Self { inner: tensor })
    }

    /// Matrix multiplication
    pub fn matmul(&self, other: &Self) -> PyResult<Self> {
        let tensor = self
            .inner
            .matmul(&other.inner)
            .ok_or_else(|| value_error("Incompatible tensor shape or rank"))?;
        Ok(Self { inner: tensor })
    }

    /// Sum all elements
    pub fn sum(&self) -> f32 {
        self.inner.sum(None).data[0]
    }

    /// Mean of all elements
    pub fn mean(&self) -> f32 {
        self.inner.mean(None).data[0]
    }

    /// Maximum element
    pub fn max(&self) -> f32 {
        self.inner.max(None).data[0]
    }

    /// Minimum element
    pub fn min(&self) -> f32 {
        self.inner.min(None).data[0]
    }

    /// String representation
    pub fn __repr__(&self) -> String {
        format!("Tensor(shape={:?}, data=[...])", self.inner.shape)
    }

    /// 复制到独立NumPy存储；修改数组不会修改原张量。
    #[cfg(feature = "numpy")]
    pub fn to_numpy<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        use numpy::{PyArray1, PyArrayMethods};
        // 第三方NumPy初始化可能panic，先显式验证依赖导入并传播Python错误。
        py.import("numpy")?;
        Ok(PyArray1::from_slice(py, &self.inner.data)
            .reshape(self.inner.shape.clone())?
            .into_any())
    }

    /// 按逻辑行主序复制任意合法步幅数组，不共享外部可变存储。
    #[cfg(feature = "numpy")]
    #[staticmethod]
    pub fn from_numpy(array: &Bound<'_, PyAny>) -> PyResult<Self> {
        use numpy::PyUntypedArrayMethods;
        // 缺少NumPy时先返回正常Python异常，不能触发第三方C API初始化panic。
        array.py().import("numpy")?;
        let array: numpy::PyReadonlyArrayDyn<'_, f32> = array.extract()?;
        let shape = array.shape().to_vec();
        let data = array.as_array().iter().copied().collect();
        Self::new(shape, data)
    }

    /// 复制到PyTorch；NumPy中间存储也不与原张量共享。
    pub fn to_torch<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        super::pytorch::to_torch(py, self)
    }

    /// 从CPU PyTorch张量复制数据；设备/梯度限制由PyTorch原异常说明。
    #[staticmethod]
    pub fn from_torch(tensor: &Bound<'_, PyAny>) -> PyResult<Self> {
        super::pytorch::from_torch(tensor)
    }
}

fn value_error(message: &str) -> PyErr {
    pyo3::exceptions::PyValueError::new_err(message.to_owned())
}

/// FFI准入检查原Tensor的行主序步幅/存储容量，不引入第二种张量。
fn checked_shape(shape: &[usize]) -> PyResult<()> {
    let mut product = 1usize;
    for &dimension in shape.iter().rev() {
        product = product
            .checked_mul(dimension)
            .ok_or_else(|| value_error("Tensor shape overflow"))?;
        if product > isize::MAX as usize / core::mem::size_of::<f32>() {
            return Err(value_error("Tensor storage exceeds addressable capacity"));
        }
    }
    Ok(())
}
