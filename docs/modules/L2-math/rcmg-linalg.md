# rcmg-linalg 模块规格

> 层级：L2 - 数学基础层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供线性代数核心算法，包括矩阵分解、线性方程组求解、特征值计算等，是数值计算的基础。

### 要实现的功能

#### 矩阵分解
```rust
pub struct LU<T: Scalar> {
    pub l: Matrix<T>,
    pub u: Matrix<T>,
    pub p: Vec<usize>,
}

impl<T: Scalar> LU<T> {
    pub fn decompose(matrix: &Matrix<T>) -> Result<Self, Error>;
    pub fn solve(&self, b: &Vector<T>) -> Vector<T>;
    pub fn determinant(&self) -> T;
    pub fn inverse(&self) -> Matrix<T>;
}

pub struct QR<T: Scalar> {
    pub q: Matrix<T>,
    pub r: Matrix<T>,
}

impl<T: Scalar> QR<T> {
    pub fn decompose(matrix: &Matrix<T>) -> Result<Self, Error>;
    pub fn solve(&self, b: &Vector<T>) -> Vector<T>;
}

pub struct SVD<T: Scalar> {
    pub u: Matrix<T>,
    pub s: Vector<T>,
    pub vt: Matrix<T>,
}

impl<T: Scalar> SVD<T> {
    pub fn decompose(matrix: &Matrix<T>) -> Result<Self, Error>;
    pub fn rank(&self, tolerance: T) -> usize;
    pub fn condition_number(&self) -> T;
    pub fn pseudo_inverse(&self) -> Matrix<T>;
}

pub struct Cholesky<T: Scalar> {
    pub l: Matrix<T>,
}

impl<T: Scalar> Cholesky<T> {
    pub fn decompose(matrix: &Matrix<T>) -> Result<Self, Error>;
    pub fn solve(&self, b: &Vector<T>) -> Vector<T>;
}
```

#### 特征值问题
```rust
pub struct Eigen<T: Scalar> {
    pub values: Vector<T>,
    pub vectors: Matrix<T>,
}

impl<T: Scalar> Eigen<T> {
    pub fn compute(matrix: &Matrix<T>) -> Result<Self, Error>;
    pub fn compute_symmetric(matrix: &Matrix<T>) -> Result<Self, Error>;
    pub fn power_method(matrix: &Matrix<T>, max_iter: usize) -> Result<(T, Vector<T>), Error>;
}
```

#### 线性方程组
```rust
pub fn solve_linear_system<T: Scalar>(a: &Matrix<T>, b: &Vector<T>) -> Result<Vector<T>, Error>;
pub fn solve_least_squares<T: Scalar>(a: &Matrix<T>, b: &Vector<T>) -> Result<Vector<T>, Error>;
pub fn solve_overdetermined<T: Scalar>(a: &Matrix<T>, b: &Vector<T>) -> Result<Vector<T>, Error>;
pub fn solve_underdetermined<T: Scalar>(a: &Matrix<T>, b: &Vector<T>) -> Result<Vector<T>, Error>;
```

#### 矩阵运算
```rust
pub fn matrix_multiply<T: Scalar>(a: &Matrix<T>, b: &Matrix<T>) -> Matrix<T>;
pub fn matrix_add<T: Scalar>(a: &Matrix<T>, b: &Matrix<T>) -> Matrix<T>;
pub fn matrix_sub<T: Scalar>(a: &Matrix<T>, b: &Matrix<T>) -> Matrix<T>;
pub fn matrix_scale<T: Scalar>(a: &Matrix<T>, scalar: T) -> Matrix<T>;

pub fn matrix_transpose<T: Scalar>(a: &Matrix<T>) -> Matrix<T>;
pub fn matrix_trace<T: Scalar>(a: &Matrix<T>) -> T;
pub fn matrix_determinant<T: Scalar>(a: &Matrix<T>) -> T;
pub fn matrix_inverse<T: Scalar>(a: &Matrix<T>) -> Option<Matrix<T>>;

pub fn matrix_norm_frobenius<T: Scalar>(a: &Matrix<T>) -> T;
pub fn matrix_norm_1<T: Scalar>(a: &Matrix<T>) -> T;
pub fn matrix_norm_inf<T: Scalar>(a: &Matrix<T>) -> T;
```

#### 向量运算
```rust
pub fn vector_dot<T: Scalar>(a: &Vector<T>, b: &Vector<T>) -> T;
pub fn vector_cross(a: &Vector3, b: &Vector3) -> Vector3;
pub fn vector_norm<T: Scalar>(a: &Vector<T>) -> T;
pub fn vector_normalize<T: Scalar>(a: &Vector<T>) -> Vector<T>;
pub fn vector_distance<T: Scalar>(a: &Vector<T>, b: &Vector<T>) -> T;

pub fn vector_add<T: Scalar>(a: &Vector<T>, b: &Vector<T>) -> Vector<T>;
pub fn vector_sub<T: Scalar>(a: &Vector<T>, b: &Vector<T>) -> Vector<T>;
pub fn vector_scale<T: Scalar>(a: &Vector<T>, scalar: T) -> Vector<T>;
```

#### 稀疏矩阵
```rust
pub struct SparseMatrix<T: Scalar> {
    rows: usize,
    cols: usize,
    data: Vec<(usize, usize, T)>,
}

impl<T: Scalar> SparseMatrix<T> {
    pub fn new(rows: usize, cols: usize) -> Self;
    pub fn insert(&mut self, row: usize, col: usize, value: T);
    pub fn get(&self, row: usize, col: usize) -> Option<T>;
    pub fn to_dense(&self) -> Matrix<T>;
    
    pub fn multiply(&self, other: &SparseMatrix<T>) -> SparseMatrix<T>;
    pub fn multiply_vector(&self, v: &Vector<T>) -> Vector<T>;
}
```

### 拥有的能力
- 矩阵分解：LU、QR、SVD、Cholesky 分解
- 特征值计算：对称矩阵、一般矩阵的特征值和特征向量
- 线性方程组：直接法、迭代法、最小二乘法
- 矩阵运算：乘法、加法、转置、求逆、范数
- 稀疏矩阵：高效存储和运算

### 边界

**做什么**：
- 实现线性代数核心算法
- 提供数值稳定的实现
- 支持稀疏矩阵运算

**不做什么**：
- 不实现符号计算（仅数值计算）
- 不支持分布式计算（单机内存）
- 不处理超大规模矩阵（> 10^6 维）

**依赖**：
- rcmg-core（向量、矩阵类型）
- rcmg-scalar（标量运算）
- rcmg-traits（trait 定义）
- rcmg-simd（可选，加速）

**被依赖**：
- rcmg-calculus（数值微分）
- rcmg-optim（优化算法）
- rcmg-physics（物理模拟）
- rcmg-ai（机器学习）

### 文件结构

```
rcmg-linalg/
├── Cargo.toml
├── src/
│   ├── lib.rs              # 模块入口
│   ├── decomp/
│   │   ├── mod.rs          # 分解算法
│   │   ├── lu.rs           # LU 分解
│   │   ├── qr.rs           # QR 分解
│   │   ├── svd.rs          # SVD 分解
│   │   └── cholesky.rs     # Cholesky 分解
│   ├── eigen/
│   │   ├── mod.rs          # 特征值算法
│   │   ├── symmetric.rs    # 对称矩阵
│   │   ├── general.rs      # 一般矩阵
│   │   └── power.rs        # 幂法
│   ├── solve/
│   │   ├── mod.rs          # 线性方程组
│   │   ├── direct.rs       # 直接法
│   │   ├── iterative.rs    # 迭代法
│   │   └── least_squares.rs # 最小二乘
│   ├── ops/
│   │   ├── mod.rs          # 矩阵运算
│   │   ├── multiply.rs     # 矩阵乘法
│   │   ├── transpose.rs    # 转置
│   │   ├── inverse.rs      # 求逆
│   │   └── norm.rs         # 范数
│   ├── sparse/
│   │   ├── mod.rs          # 稀疏矩阵
│   │   ├── csr.rs          # CSR 格式
│   │   ├── csc.rs          # CSC 格式
│   │   └── coo.rs          # COO 格式
│   └── util.rs             # 工具函数
├── tests/
│   ├── decomp_test.rs
│   ├── eigen_test.rs
│   ├── solve_test.rs
│   └── sparse_test.rs
└── benches/
    └── linalg_bench.rs
```


