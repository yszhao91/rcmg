//! PyTorch 互操作
//!
//! 提供 RCMG Tensor 与 PyTorch Tensor 之间的零拷贝转换

use crate::python::PyTensor;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyModule};

/// PyTorch 互操作工具
pub struct PyTorchInterop;

impl PyTorchInterop {
    /// 将 RCMG Tensor 转换为 PyTorch Tensor（零拷贝）
    ///
    /// # 参数
    /// - `py`: Python 解释器
    /// - `tensor`: RCMG Tensor
    ///
    /// # 返回
    /// PyTorch Tensor
    ///
    /// # 示例
    ///
    /// ```python
    /// import rcmg
    /// import torch
    ///
    /// # 创建 RCMG Tensor
    /// rcmg_tensor = rcmg.Tensor([2, 3], [1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    ///
    /// # 转换为 PyTorch Tensor（零拷贝）
    /// torch_tensor = rcmg_tensor.to_torch()
    /// ```
    pub fn to_torch<'py>(py: Python<'py>, tensor: &PyTensor) -> PyResult<&'py PyAny> {
        // 导入 torch 模块
        let torch = PyModule::import(py, "torch")?;

        // 获取张量数据和形状
        let shape = tensor.shape();
        let data = tensor.to_list();

        // 创建 PyTorch Tensor
        // 注意：这里使用 from_numpy 实现零拷贝
        #[cfg(feature = "numpy")]
        {
            let numpy_array = tensor.to_numpy(py)?;
            let torch_tensor = torch.call_method1("from_numpy", (numpy_array,))?;
            Ok(torch_tensor)
        }

        #[cfg(not(feature = "numpy"))]
        {
            // 如果没有 numpy 特性，使用标准方式（有拷贝）
            let torch_tensor = torch.call_method1("tensor", (data,))?;
            let reshaped = torch_tensor.call_method1("reshape", (shape,))?;
            Ok(reshaped)
        }
    }

    /// 从 PyTorch Tensor 创建 RCMG Tensor（零拷贝）
    ///
    /// # 参数
    /// - `torch_tensor`: PyTorch Tensor
    ///
    /// # 返回
    /// RCMG Tensor
    ///
    /// # 示例
    ///
    /// ```python
    /// import rcmg
    /// import torch
    ///
    /// # 创建 PyTorch Tensor
    /// torch_tensor = torch.tensor([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
    ///
    /// # 转换为 RCMG Tensor（零拷贝）
    /// rcmg_tensor = rcmg.Tensor.from_torch(torch_tensor)
    /// ```
    pub fn from_torch(torch_tensor: &PyAny) -> PyResult<PyTensor> {
        #[cfg(feature = "numpy")]
        {
            // 使用 numpy() 方法实现零拷贝
            let numpy_array = torch_tensor.call_method0("numpy")?;
            PyTensor::from_numpy(numpy_array)
        }

        #[cfg(not(feature = "numpy"))]
        {
            // 如果没有 numpy 特性，使用标准方式（有拷贝）
            let shape: Vec<usize> = torch_tensor.getattr("shape")?.extract()?;
            let data: Vec<f32> = torch_tensor
                .call_method0("flatten")?
                .call_method0("tolist")?
                .extract()?;
            PyTensor::new(shape, data)
        }
    }

    /// 检查是否支持零拷贝
    ///
    /// # 返回
    /// 如果启用了 numpy 特性，返回 true
    pub fn supports_zero_copy() -> bool {
        cfg!(feature = "numpy")
    }
}

/// 为 PyTensor 添加 PyTorch 互操作方法
#[pymethods]
impl PyTensor {
    /// 转换为 PyTorch Tensor（零拷贝）
    ///
    /// # 示例
    ///
    /// ```python
    /// import rcmg
    /// import torch
    ///
    /// rcmg_tensor = rcmg.Tensor([2, 3], [1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    /// torch_tensor = rcmg_tensor.to_torch()
    /// ```
    pub fn to_torch<'py>(&self, py: Python<'py>) -> PyResult<&'py PyAny> {
        PyTorchInterop::to_torch(py, self)
    }

    /// 从 PyTorch Tensor 创建 RCMG Tensor（零拷贝）
    ///
    /// # 示例
    ///
    /// ```python
    /// import rcmg
    /// import torch
    ///
    /// torch_tensor = torch.tensor([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
    /// rcmg_tensor = rcmg.Tensor.from_torch(torch_tensor)
    /// ```
    #[staticmethod]
    pub fn from_torch(torch_tensor: &PyAny) -> PyResult<Self> {
        PyTorchInterop::from_torch(torch_tensor)
    }
}

/// 检查 PyTorch 是否可用
///
/// # 示例
///
/// ```python
/// import rcmg
///
/// if rcmg.torch_available():
///     print("PyTorch is available")
/// ```
#[pyfunction]
pub fn torch_available(py: Python) -> bool {
    PyModule::import(py, "torch").is_ok()
}

/// 检查是否支持零拷贝
///
/// # 示例
///
/// ```python
/// import rcmg
///
/// if rcmg.supports_zero_copy():
///     print("Zero-copy is supported")
/// ```
#[pyfunction]
pub fn supports_zero_copy() -> bool {
    PyTorchInterop::supports_zero_copy()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_copy_support() {
        #[cfg(feature = "numpy")]
        assert!(PyTorchInterop::supports_zero_copy());

        #[cfg(not(feature = "numpy"))]
        assert!(!PyTorchInterop::supports_zero_copy());
    }
}
