//! PyTorch边界只转换数据；通用数学仍由原Tensor负责。
use super::PyTensor;
use pyo3::prelude::*;

pub(super) fn to_torch<'py>(py: Python<'py>, tensor: &PyTensor) -> PyResult<Bound<'py, PyAny>> {
    let torch = py.import("torch")?;
    #[cfg(feature = "numpy")]
    {
        torch.call_method1("from_numpy", (tensor.to_numpy(py)?,))
    }
    #[cfg(not(feature = "numpy"))]
    {
        torch
            .call_method1("tensor", (tensor.to_list(),))?
            .call_method1("reshape", (tensor.shape(),))
    }
}

pub(super) fn from_torch(tensor: &Bound<'_, PyAny>) -> PyResult<PyTensor> {
    #[cfg(feature = "numpy")]
    {
        PyTensor::from_numpy(&tensor.call_method0("numpy")?)
    }
    #[cfg(not(feature = "numpy"))]
    {
        let shape = tensor.getattr("shape")?.extract()?;
        let data = tensor
            .call_method0("flatten")?
            .call_method0("tolist")?
            .extract()?;
        PyTensor::new(shape, data)
    }
}

/// 真实导入检查；失败仅表示该Python环境中不可导入。
#[pyfunction]
pub fn torch_available(py: Python<'_>) -> bool {
    py.import("torch").is_ok()
}

/// 历史入口保留，但当前转换包含复制，必须如实返回false。
#[pyfunction]
pub fn supports_zero_copy() -> bool {
    false
}
