# rcmg-tensor 模块规格

> 层级：L2 - 数学基础层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供多维张量数据结构和运算，支持深度学习和科学计算，包括张量代数、自动微分、广播机制。

### 要实现的功能

#### 张量数据结构
```rust
pub struct Tensor<T: Scalar> {
    data: Vec<T>,
    shape: Vec<usize>,
    strides: Vec<usize>,
}

impl<T: Scalar> Tensor<T> {
    pub fn new(data: Vec<T>, shape: Vec<usize>) -> Self;
    pub fn zeros(shape: Vec<usize>) -> Self;
    pub fn ones(shape: Vec<usize>) -> Self;
    pub fn fill(shape: Vec<usize>, value: T) -> Self;
    pub fn rand(shape: Vec<usize>) -> Self;
    pub fn randn(shape: Vec<usize>) -> Self;
    
    pub fn shape(&self) -> &[usize];
    pub fn ndim(&self) -> usize;
    pub fn size(&self) -> usize;
    pub fn get(&self, indices: &[usize]) -> T;
    pub fn set(&mut self, indices: &[usize], value: T);
    
    pub fn reshape(&self, shape: Vec<usize>) -> Self;
    pub fn transpose(&self, axes: &[usize]) -> Self;
    pub fn permute(&self, axes: &[usize]) -> Self;
    pub fn squeeze(&self, axis: Option<usize>) -> Self;
    pub fn unsqueeze(&self, axis: usize) -> Self;
}
```

#### 张量运算
```rust
impl<T: Scalar> Tensor<T> {
    pub fn add(&self, other: &Tensor<T>) -> Tensor<T>;
    pub fn sub(&self, other: &Tensor<T>) -> Tensor<T>;
    pub fn mul(&self, other: &Tensor<T>) -> Tensor<T>;
    pub fn div(&self, other: &Tensor<T>) -> Tensor<T>;
    
    pub fn matmul(&self, other: &Tensor<T>) -> Tensor<T>;
    pub fn dot(&self, other: &Tensor<T>) -> T;
    
    pub fn sum(&self, axis: Option<usize>, keepdim: bool) -> Tensor<T>;
    pub fn mean(&self, axis: Option<usize>, keepdim: bool) -> Tensor<T>;
    pub fn max(&self, axis: Option<usize>, keepdim: bool) -> Tensor<T>;
    pub fn min(&self, axis: Option<usize>, keepdim: bool) -> Tensor<T>;
    
    pub fn exp(&self) -> Tensor<T>;
    pub fn log(&self) -> Tensor<T>;
    pub fn sqrt(&self) -> Tensor<T>;
    pub fn pow(&self, n: T) -> Tensor<T>;
    
    pub fn sin(&self) -> Tensor<T>;
    pub fn cos(&self) -> Tensor<T>;
    pub fn tan(&self) -> Tensor<T>;
}
```

#### 广播机制
```rust
pub fn broadcast_shapes(shape1: &[usize], shape2: &[usize]) -> Option<Vec<usize>>;
pub fn broadcast_tensors<T: Scalar>(a: &Tensor<T>, b: &Tensor<T>) -> (Tensor<T>, Tensor<T>);

impl<T: Scalar> Tensor<T> {
    pub fn broadcast_to(&self, shape: Vec<usize>) -> Self;
    pub fn expand(&self, shape: Vec<usize>) -> Self;
}
```

#### 索引和切片
```rust
pub enum Index {
    Single(usize),
    Range(usize, usize),
    RangeFrom(usize),
    RangeTo(usize),
    Full,
}

impl<T: Scalar> Tensor<T> {
    pub fn slice(&self, indices: &[Index]) -> Self;
    pub fn index_select(&self, axis: usize, indices: &[usize]) -> Self;
    pub fn masked_select(&self, mask: &Tensor<bool>) -> Self;
    pub fn gather(&self, axis: usize, indices: &Tensor<usize>) -> Self;
    pub fn scatter(&mut self, axis: usize, indices: &Tensor<usize>, values: &Tensor<T>);
}
```

#### 自动微分
```rust
pub struct Variable<T: Scalar> {
    data: Tensor<T>,
    grad: Option<Tensor<T>>,
    requires_grad: bool,
}

impl<T: Scalar> Variable<T> {
    pub fn new(data: Tensor<T>, requires_grad: bool) -> Self;
    pub fn backward(&mut self);
    pub fn zero_grad(&mut self);
    pub fn grad(&self) -> Option<&Tensor<T>>;
}

pub trait Function<T: Scalar> {
    fn forward(&self, inputs: &[&Tensor<T>]) -> Tensor<T>;
    fn backward(&self, grad_output: &Tensor<T>) -> Vec<Tensor<T>>;
}
```

#### 张量分解
```rust
pub fn tensor_svd<T: Scalar>(tensor: &Tensor<T>) -> (Tensor<T>, Tensor<T>, Tensor<T>);
pub fn tensor_qr<T: Scalar>(tensor: &Tensor<T>) -> (Tensor<T>, Tensor<T>);
pub fn tensor_eig<T: Scalar>(tensor: &Tensor<T>) -> (Tensor<T>, Tensor<T>);

pub fn tucker_decomposition<T: Scalar>(tensor: &Tensor<T>, ranks: &[usize]) -> (Tensor<T>, Vec<Tensor<T>>);
pub fn cp_decomposition<T: Scalar>(tensor: &Tensor<T>, rank: usize) -> Vec<Tensor<T>>;
```

#### 卷积运算
```rust
pub fn conv1d<T: Scalar>(input: &Tensor<T>, kernel: &Tensor<T>, stride: usize, padding: usize) -> Tensor<T>;
pub fn conv2d<T: Scalar>(input: &Tensor<T>, kernel: &Tensor<T>, stride: (usize, usize), padding: (usize, usize)) -> Tensor<T>;
pub fn conv3d<T: Scalar>(input: &Tensor<T>, kernel: &Tensor<T>, stride: (usize, usize, usize), padding: (usize, usize, usize)) -> Tensor<T>;

pub fn max_pool1d<T: Scalar>(input: &Tensor<T>, kernel_size: usize, stride: usize) -> Tensor<T>;
pub fn max_pool2d<T: Scalar>(input: &Tensor<T>, kernel_size: (usize, usize), stride: (usize, usize)) -> Tensor<T>;
pub fn avg_pool2d<T: Scalar>(input: &Tensor<T>, kernel_size: (usize, usize), stride: (usize, usize)) -> Tensor<T>;
```

### 拥有的能力
- 张量数据结构：多维数组，支持任意维度
- 张量运算：加减乘除、矩阵乘法、聚合运算
- 广播机制：自动扩展维度，支持不同形状运算
- 索引切片：灵活的索引和切片操作
- 自动微分：反向传播，梯度计算
- 张量分解：SVD、QR、Tucker、CP 分解
- 卷积运算：1D/2D/3D 卷积和池化

### 边界

**做什么**：
- 实现张量数据结构和运算
- 提供自动微分机制
- 支持深度学习基础运算

**不做什么**：
- 不实现完整的深度学习框架（仅基础）
- 不支持分布式训练（单机）
- 不处理模型序列化（由上层实现）

**依赖**：
- rcmg-core（向量、矩阵）
- rcmg-scalar（标量运算）
- rcmg-linalg（线性代数）
- rcmg-simd（可选，加速）
- rcmg-gpu（可选，GPU 加速）

**被依赖**：
- rcmg-ai（机器学习）
- 深度学习应用

### 文件结构

```
rcmg-tensor/
├── Cargo.toml
├── src/
│   ├── lib.rs              # 模块入口
│   ├── tensor.rs           # 张量数据结构
│   ├── ops/
│   │   ├── mod.rs          # 张量运算
│   │   ├── arithmetic.rs   # 算术运算
│   │   ├── matmul.rs       # 矩阵乘法
│   │   ├── reduce.rs       # 聚合运算
│   │   └── elementwise.rs  # 逐元素运算
│   ├── broadcast.rs        # 广播机制
│   ├── indexing/
│   │   ├── mod.rs          # 索引和切片
│   │   ├── slice.rs        # 切片
│   │   ├── select.rs       # 选择
│   │   └── gather.rs       # 聚集
│   ├── autograd/
│   │   ├── mod.rs          # 自动微分
│   │   ├── variable.rs     # 变量
│   │   ├── function.rs     # 函数
│   │   └── backward.rs     # 反向传播
│   ├── decomp/
│   │   ├── mod.rs          # 张量分解
│   │   ├── svd.rs          # SVD
│   │   ├── tucker.rs       # Tucker 分解
│   │   └── cp.rs           # CP 分解
│   └── conv/
│       ├── mod.rs          # 卷积运算
│       ├── conv1d.rs       # 1D 卷积
│       ├── conv2d.rs       # 2D 卷积
│       ├── conv3d.rs       # 3D 卷积
│       └── pool.rs         # 池化
├── tests/
│   ├── tensor_test.rs
│   ├── ops_test.rs
│   ├── autograd_test.rs
│   └── conv_test.rs
└── benches/
    └── tensor_bench.rs
```


