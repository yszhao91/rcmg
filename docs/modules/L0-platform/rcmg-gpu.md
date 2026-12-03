# rcmg-gpu 模块规格

> 层级：L0 - 平台抽象层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供跨平台 GPU 计算抽象层，支持 CUDA、Metal、Vulkan Compute 等后端，为高性能并行计算提供统一接口。

### 要实现的功能

#### 核心结构体
```rust
pub struct GpuDevice {
    backend: GpuBackend,
    device_id: u32,
    compute_units: u32,
    memory_size: usize,
}

pub struct GpuBuffer<T> {
    device: Arc<GpuDevice>,
    ptr: *mut T,
    len: usize,
    capacity: usize,
}

pub struct GpuKernel {
    device: Arc<GpuDevice>,
    source: String,
    entry_point: String,
    compiled: Option<CompiledKernel>,
}

pub enum GpuBackend {
    Cuda,
    Metal,
    Vulkan,
    OpenCL,
    WebGPU,
}
```

#### 设备管理
```rust
pub fn enumerate_devices() -> Vec<GpuDevice>;
pub fn get_device(index: usize) -> Result<GpuDevice, GpuError>;
pub fn get_default_device() -> Result<GpuDevice, GpuError>;

impl GpuDevice {
    pub fn name(&self) -> &str;
    pub fn backend(&self) -> GpuBackend;
    pub fn compute_capability(&self) -> (u32, u32);
    pub fn max_threads_per_block(&self) -> u32;
    pub fn max_shared_memory(&self) -> usize;
}
```

#### 内存管理
```rust
impl<T> GpuBuffer<T> {
    pub fn new(device: &GpuDevice, len: usize) -> Result<Self, GpuError>;
    pub fn from_slice(device: &GpuDevice, data: &[T]) -> Result<Self, GpuError>;
    pub fn to_vec(&self) -> Result<Vec<T>, GpuError>;
    pub fn copy_from_host(&mut self, data: &[T]) -> Result<(), GpuError>;
    pub fn copy_to_host(&self, data: &mut [T]) -> Result<(), GpuError>;
    pub fn copy_from_buffer(&mut self, src: &GpuBuffer<T>) -> Result<(), GpuError>;
}
```

#### 内核编译与执行
```rust
impl GpuKernel {
    pub fn from_source(device: &GpuDevice, source: &str, entry: &str) -> Result<Self, GpuError>;
    pub fn compile(&mut self) -> Result<(), GpuError>;
    pub fn launch<Args>(&self, grid: GridSize, block: BlockSize, args: Args) -> Result<(), GpuError>;
    pub fn launch_async<Args>(&self, grid: GridSize, block: BlockSize, args: Args, stream: &GpuStream) -> Result<(), GpuError>;
}

pub struct GridSize {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

pub struct BlockSize {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}
```

#### 流与同步
```rust
pub struct GpuStream {
    device: Arc<GpuDevice>,
    handle: StreamHandle,
}

impl GpuStream {
    pub fn new(device: &GpuDevice) -> Result<Self, GpuError>;
    pub fn synchronize(&self) -> Result<(), GpuError>;
    pub fn is_complete(&self) -> bool;
}

pub fn synchronize_device(device: &GpuDevice) -> Result<(), GpuError>;
```

### 拥有的能力
- 跨平台 GPU 抽象：统一的 API 支持 CUDA、Metal、Vulkan、OpenCL、WebGPU
- 设备管理：枚举、选择、查询 GPU 设备信息
- 内存管理：主机-设备内存传输、设备间拷贝、零拷贝优化
- 内核编译：运行时编译 GPU 内核代码，支持多种着色器语言
- 异步执行：流式计算、异步内核启动、事件同步

### 边界

**做什么**：
- 提供跨平台 GPU 计算抽象
- 管理 GPU 设备和内存
- 编译和执行 GPU 内核

**不做什么**：
- 不实现具体的计算算法（由上层模块实现）
- 不处理图形渲染（专注于通用计算）
- 不提供高级 DSL（仅提供底层 API）

**依赖**：
- 平台相关：CUDA SDK、Metal Framework、Vulkan SDK
- 可选：OpenCL、WebGPU

**被依赖**：
- rcmg-linalg（矩阵运算加速）
- rcmg-tensor（张量计算加速）
- rcmg-algo（算法加速）

### 文件结构

```
rcmg-gpu/
├── Cargo.toml
├── src/
│   ├── lib.rs              # 模块入口
│   ├── device.rs           # 设备管理
│   ├── buffer.rs           # 内存管理
│   ├── kernel.rs           # 内核编译与执行
│   ├── stream.rs           # 流与同步
│   ├── error.rs            # 错误类型
│   ├── backend/
│   │   ├── mod.rs          # 后端抽象
│   │   ├── cuda.rs         # CUDA 实现
│   │   ├── metal.rs        # Metal 实现
│   │   ├── vulkan.rs       # Vulkan 实现
│   │   ├── opencl.rs       # OpenCL 实现
│   │   └── webgpu.rs       # WebGPU 实现
│   └── util/
│       ├── mod.rs
│       └── compiler.rs     # 内核编译工具
├── tests/
│   ├── device_test.rs
│   ├── buffer_test.rs
│   └── kernel_test.rs
└── benches/
    └── gpu_bench.rs
```


