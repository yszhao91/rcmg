# rcmg-ffi

外部语言绑定 - C/Python/JavaScript FFI

## 功能特性

- **C ABI**: 稳定的 C 语言接口
- **Python 绑定**: 通过 PyO3 提供 Python 接口
- **PyTorch 互操作**: 零拷贝转换（需要 numpy 特性）
- **JavaScript 绑定**: `javascript` feature 通过 wasm-bindgen 暴露线段最近点证书、平面多孔三角化。其余 Rust API 尚未绑定；详见 [Rust/Web 使用边界](../../docs/WEB_AND_RUST_USAGE.md)。

## Python 绑定

### 安装

#### 从源码安装

```bash
# 安装 maturin（Python 包构建工具）
pip install maturin

# 开发模式安装（推荐）
cd crates/rcmg-ffi
maturin develop --features python,numpy

# 生产模式安装
maturin build --release --features python,numpy
pip install target/wheels/rcmg-*.whl
```

### 基础使用

```python
import rcmg

# 创建 3D 向量
v1 = rcmg.Vec3(1.0, 2.0, 3.0)
v2 = rcmg.Vec3(4.0, 5.0, 6.0)
v3 = v1 + v2
print(f"v1 + v2 = {v3}")  # Vec3(5.0, 7.0, 9.0)

# 创建 4x4 矩阵
mat = rcmg.Mat4.identity()
mat = mat.translate(rcmg.Vec3(1.0, 2.0, 3.0))

# 创建四元数
q = rcmg.Quat.from_axis_angle(rcmg.Vec3(0.0, 1.0, 0.0), 1.57)

# 创建张量
tensor = rcmg.Tensor([2, 3], [1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
print(f"shape: {tensor.shape}")  # [2, 3]
print(f"sum: {tensor.sum()}")    # 21.0
```

### PyTorch 互操作

```python
import rcmg
import torch

# RCMG Tensor → PyTorch Tensor（零拷贝）
rcmg_tensor = rcmg.Tensor([2, 3], [1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
torch_tensor = rcmg_tensor.to_torch()
print(torch_tensor)  # tensor([[1., 2., 3.], [4., 5., 6.]])

# PyTorch Tensor → RCMG Tensor（零拷贝）
torch_tensor = torch.tensor([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
rcmg_tensor = rcmg.Tensor.from_torch(torch_tensor)
print(rcmg_tensor.shape)  # [2, 3]

# 检查 PyTorch 是否可用
if rcmg.torch_available():
    print("PyTorch is available")

# 检查是否支持零拷贝
if rcmg.supports_zero_copy():
    print("Zero-copy is supported")
```

### NumPy 互操作

```python
import rcmg
import numpy as np

# RCMG Tensor → NumPy Array
rcmg_tensor = rcmg.Tensor([2, 3], [1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
numpy_array = rcmg_tensor.to_numpy()
print(numpy_array)  # [[1. 2. 3.] [4. 5. 6.]]

# NumPy Array → RCMG Tensor
numpy_array = np.array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
rcmg_tensor = rcmg.Tensor.from_numpy(numpy_array)
print(rcmg_tensor.shape)  # [2, 3]
```

## 测试

### 运行 Python 测试

```bash
# PyTorch 互操作测试
python crates/rcmg-ffi/tests/test_pytorch.py
```

### 运行 Rust 测试

```bash
cargo test -p rcmg-ffi --features python,numpy
```

## 性能

### 零拷贝优化

启用 `numpy` 特性后，RCMG Tensor 与 PyTorch/NumPy 之间的转换使用零拷贝优化：

- **RCMG → PyTorch**: 通过 NumPy 数组共享内存
- **PyTorch → RCMG**: 通过 NumPy 数组共享内存
- **性能验证**: 需在实际 Python/NumPy/PyTorch 版本与目标负载上测量，不承诺固定倍数。

### 基准测试

```python
import rcmg
import torch
import time

# 创建大张量 (1000x1000)
size = 1000
data = [float(x) for x in range(size * size)]
rcmg_tensor = rcmg.Tensor([size, size], data)

# 测试转换性能
start = time.time()
torch_tensor = rcmg_tensor.to_torch()
elapsed = time.time() - start

print(f"转换 {size}x{size} 张量耗时: {elapsed*1000:.2f} ms")
```

## 特性标志

- `python`: 启用 Python 绑定（需要 PyO3）
- `numpy`: 启用 NumPy 互操作（需要 numpy 包）
- `javascript`: 启用当前两项 JavaScript 几何绑定，不引入 Python/NumPy

## 状态

各语言分别验收；已有源码不等于当前环境已编译或执行通过。

- [x] Vec3 绑定
- [x] Mat4 绑定
- [x] Quat 绑定
- [x] Tensor 绑定
- [x] NumPy 互操作（零拷贝）
- [x] PyTorch 互操作（零拷贝）
- [ ] 完整文档
- [ ] 完整测试
- [ ] 示例代码

## 依赖

- **pyo3**: Python 绑定框架
- **numpy**: NumPy 互操作（可选）
- **rcmg-core**: RCMG 核心类型
- **rcmg-tensor**: RCMG 张量库

## 注意

只有启用 `python` / `numpy` 特性才需要对应 Python 环境；C ABI 默认构建与 `javascript` 特性不要求安装 Python。JavaScript 的 WASM 编译、Node 执行和浏览器执行分别核验。

## 许可证

MIT OR Apache-2.0
