//! PyTorch 互操作
//!
//! 提供 RCMG Tensor 与 PyTorch 的转换接线；当前 RCMG/NumPy 边界包含复制。
//! NumPy 与 PyTorch 可能共享中间数组，不代表原 RCMG 存储端到端零拷贝。

use crate::python::PyTensor;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyModule};

/// PyTorch 互操作工具
pub struct PyTorchInterop;

impl PyTorchInterop {
    /// 将 RCMG Tensor 转换为 PyTorch Tensor（包含 RCMG 数据复制）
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
    /// # 转换为 PyTorch Tensor（包含 RCMG 数据复制）
    /// torch_tensor = rcmg_tensor.to_torch()
    /// ```
    pub fn to_torch<'py>(py: Python<'py>, tensor: &PyTensor) -> PyResult<&'py PyAny> {
        // 导入 torch 模块
        let torch = PyModule::import(py, "torch")?;

        // 获取张量数据和形状
        let shape = tensor.shape();
        let data = tensor.to_list();

        // 创建 PyTorch Tensor
        // from_numpy 可共享中间 NumPy 数组，但 to_numpy 已复制原 RCMG 数据。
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

    /// 从 PyTorch Tensor 创建 RCMG Tensor（包含 RCMG 数据复制）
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
    /// # 转换为 RCMG Tensor（包含 RCMG 数据复制）
    /// rcmg_tensor = rcmg.Tensor.from_torch(torch_tensor)
    /// ```
    pub fn from_torch(torch_tensor: &PyAny) -> PyResult<PyTensor> {
        #[cfg(feature = "numpy")]
        {
            // numpy() 可暴露 PyTorch 的数组；from_numpy 随后复制到 RCMG 存储。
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

    /// 查询 numpy feature 是否启用；历史函数名不证明端到端零拷贝。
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
    /// 转换为 PyTorch Tensor（包含 RCMG 数据复制）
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

    /// 从 PyTorch Tensor 创建 RCMG Tensor（包含 RCMG 数据复制）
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

/// 查询 numpy feature 是否启用；历史函数名不证明端到端零拷贝。
///
/// # 示例
///
/// ```python
/// import rcmg
///
/// if rcmg.supports_zero_copy():
///     print("NumPy interop feature is enabled; RCMG conversion copies data")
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
