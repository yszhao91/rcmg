# rcmg-gpu

GPU 计算库 - 提供 GPU 加速的数学计算功能。

## 功能特性

- **CUDA 支持** - CUDA 内核封装
- **OpenCL 支持** - OpenCL 内核封装
- **矩阵运算** - GPU 加速的矩阵乘法
- **向量运算** - 批量向量计算
- **并行归约** - 求和、最大值、最小值
- **内存管理** - 设备内存分配和传输

## 快速开始

```rust
use rcmg_gpu::{CudaContext, DeviceBuffer};

// 创建 CUDA 上下文
let ctx = CudaContext::new()?;

// 分配设备内存
let mut buffer = DeviceBuffer::new(1024)?;

// 传输数据
buffer.copy_from_host(&host_data)?;

// 执行内核
ctx.launch_kernel("vector_add", &[buffer_a, buffer_b, buffer_c])?;

// 读取结果
buffer_c.copy_to_host(&mut result)?;
```

## 依赖关系

- `rcmg-core` - 核心数学类型
- `cuda-sys` (可选) - CUDA 绑定
- `opencl-sys` (可选) - OpenCL 绑定

## 参考资料

- [CUDA Programming Guide](https://docs.nvidia.com/cuda/cuda-c-programming-guide/)
- [OpenCL Specification](https://www.khronos.org/opencl/)
