# rcmg-ffi 模块规格

> 层级：L0 - 平台抽象层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供 C/C++/Python 等语言的外部函数接口（FFI），使 RCMG 能够被其他语言调用，或调用外部库。

### 要实现的功能

#### C FFI 导出
```rust
#[repr(C)]
pub struct CVector3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[repr(C)]
pub struct CMatrix4x4 {
    pub data: [f64; 16],
}

#[no_mangle]
pub extern "C" fn rcmg_vector3_new(x: f64, y: f64, z: f64) -> CVector3;

#[no_mangle]
pub extern "C" fn rcmg_vector3_dot(a: *const CVector3, b: *const CVector3) -> f64;

#[no_mangle]
pub extern "C" fn rcmg_vector3_cross(a: *const CVector3, b: *const CVector3, out: *mut CVector3);

#[no_mangle]
pub extern "C" fn rcmg_matrix4x4_multiply(a: *const CMatrix4x4, b: *const CMatrix4x4, out: *mut CMatrix4x4);
```

#### Python 绑定
```rust
use pyo3::prelude::*;

#[pyclass]
pub struct PyVector3 {
    inner: Vector3,
}

#[pymethods]
impl PyVector3 {
    #[new]
    fn new(x: f64, y: f64, z: f64) -> Self;
    
    fn dot(&self, other: &PyVector3) -> f64;
    fn cross(&self, other: &PyVector3) -> PyVector3;
    fn normalize(&self) -> PyVector3;
    
    #[getter]
    fn x(&self) -> f64;
    
    #[setter]
    fn set_x(&mut self, value: f64);
}

#[pymodule]
fn rcmg(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_class::<PyVector3>()?;
    m.add_class::<PyMatrix4x4>()?;
    Ok(())
}
```

#### 类型转换
```rust
pub trait ToCType {
    type CType;
    fn to_c(&self) -> Self::CType;
}

pub trait FromCType {
    type CType;
    unsafe fn from_c(c: Self::CType) -> Self;
}

impl ToCType for Vector3 {
    type CType = CVector3;
    fn to_c(&self) -> CVector3 {
        CVector3 { x: self.x, y: self.y, z: self.z }
    }
}

impl FromCType for Vector3 {
    type CType = CVector3;
    unsafe fn from_c(c: CVector3) -> Self {
        Vector3::new(c.x, c.y, c.z)
    }
}
```

#### 错误处理
```rust
#[repr(C)]
pub enum CErrorCode {
    Success = 0,
    NullPointer = 1,
    InvalidArgument = 2,
    OutOfMemory = 3,
    ComputationError = 4,
}

#[no_mangle]
pub extern "C" fn rcmg_get_last_error() -> CErrorCode;

#[no_mangle]
pub extern "C" fn rcmg_get_error_message(buffer: *mut u8, len: usize) -> usize;
```

#### 内存管理
```rust
#[no_mangle]
pub extern "C" fn rcmg_alloc(size: usize) -> *mut u8;

#[no_mangle]
pub extern "C" fn rcmg_free(ptr: *mut u8);

#[no_mangle]
pub extern "C" fn rcmg_vector3_array_new(len: usize) -> *mut CVector3;

#[no_mangle]
pub extern "C" fn rcmg_vector3_array_free(ptr: *mut CVector3, len: usize);
```

### 拥有的能力
- C FFI 导出：提供 C 兼容的函数接口，支持动态库调用
- Python 绑定：通过 PyO3 提供 Python 模块
- 类型转换：Rust 类型与 C/Python 类型的安全转换
- 错误处理：跨语言的错误传递机制
- 内存管理：跨语言的内存分配与释放

### 边界

**做什么**：
- 提供 C/C++/Python 的 FFI 接口
- 处理跨语言类型转换
- 管理跨语言内存安全

**不做什么**：
- 不实现具体的数学算法（仅封装）
- 不支持所有语言（仅 C/C++/Python）
- 不处理复杂的对象生命周期（由调用方管理）

**依赖**：
- rcmg-core（核心类型）
- pyo3（Python 绑定，可选）

**被依赖**：
- 外部 C/C++ 项目
- Python 数据科学生态

### 文件结构

```
rcmg-ffi/
├── Cargo.toml
├── src/
│   ├── lib.rs              # 模块入口
│   ├── c/
│   │   ├── mod.rs          # C FFI 导出
│   │   ├── types.rs        # C 类型定义
│   │   ├── vector.rs       # 向量 FFI
│   │   ├── matrix.rs       # 矩阵 FFI
│   │   ├── geometry.rs     # 几何 FFI
│   │   └── error.rs        # 错误处理
│   ├── python/
│   │   ├── mod.rs          # Python 绑定
│   │   ├── vector.rs       # 向量绑定
│   │   ├── matrix.rs       # 矩阵绑定
│   │   └── geometry.rs     # 几何绑定
│   └── convert.rs          # 类型转换
├── include/
│   └── rcmg.h              # C 头文件
├── tests/
│   ├── c_ffi_test.rs
│   └── python_test.py
└── examples/
    ├── c_example.c
    └── python_example.py
```




