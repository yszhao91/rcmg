//! Python bindings for RCMG

use pyo3::prelude::*;

mod mat4;
mod pytorch;
mod quat;
mod tensor;
mod vec3;

pub use mat4::PyMat4;
pub use pytorch::{supports_zero_copy, torch_available};
pub use quat::PyQuat;
pub use tensor::PyTensor;
pub use vec3::PyVec3;

/// RCMG Python module
#[pymodule]
fn rcmg(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_class::<PyVec3>()?;
    m.add_class::<PyMat4>()?;
    m.add_class::<PyQuat>()?;
    m.add_class::<PyTensor>()?;
    m.add_function(wrap_pyfunction!(torch_available, m)?)?;
    m.add_function(wrap_pyfunction!(supports_zero_copy, m)?)?;
    Ok(())
}
