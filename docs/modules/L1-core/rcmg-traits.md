# rcmg-traits 模块规格

> 层级：L1 - 核心原语层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
定义 RCMG 生态系统的核心 trait 体系，提供统一的接口抽象，支持泛型编程和多态。

### 要实现的功能

#### 数值 Traits
```rust
pub trait Zero {
    fn zero() -> Self;
    fn is_zero(&self) -> bool;
}

pub trait One {
    fn one() -> Self;
    fn is_one(&self) -> bool;
}

pub trait Num: Zero + One + PartialEq + PartialOrd {
    fn abs(self) -> Self;
    fn signum(self) -> Self;
}

pub trait Float: Num {
    fn nan() -> Self;
    fn infinity() -> Self;
    fn neg_infinity() -> Self;
    fn is_nan(&self) -> bool;
    fn is_infinite(&self) -> bool;
    fn is_finite(&self) -> bool;
}
```

#### 向量 Traits
```rust
pub trait VectorSpace: Sized {
    type Scalar: Scalar;
    
    fn add(&self, other: &Self) -> Self;
    fn sub(&self, other: &Self) -> Self;
    fn mul(&self, scalar: Self::Scalar) -> Self;
    fn div(&self, scalar: Self::Scalar) -> Self;
    fn neg(&self) -> Self;
}

pub trait InnerProduct: VectorSpace {
    fn dot(&self, other: &Self) -> Self::Scalar;
    fn norm_squared(&self) -> Self::Scalar;
    fn norm(&self) -> Self::Scalar;
    fn normalize(&self) -> Self;
    fn distance(&self, other: &Self) -> Self::Scalar;
}

pub trait CrossProduct: VectorSpace {
    fn cross(&self, other: &Self) -> Self;
}
```

#### 矩阵 Traits
```rust
pub trait Matrix: Sized {
    type Scalar: Scalar;
    type Row: VectorSpace<Scalar = Self::Scalar>;
    type Column: VectorSpace<Scalar = Self::Scalar>;
    
    fn rows(&self) -> usize;
    fn cols(&self) -> usize;
    fn get(&self, row: usize, col: usize) -> Self::Scalar;
    fn set(&mut self, row: usize, col: usize, value: Self::Scalar);
    
    fn transpose(&self) -> Self;
    fn determinant(&self) -> Self::Scalar;
    fn inverse(&self) -> Option<Self>;
}

pub trait SquareMatrix: Matrix {
    fn identity() -> Self;
    fn trace(&self) -> Self::Scalar;
    fn is_diagonal(&self) -> bool;
    fn is_symmetric(&self) -> bool;
}
```

#### 几何 Traits
```rust
pub trait Transform<T> {
    fn transform(&self, point: &T) -> T;
    fn transform_vector(&self, vector: &T) -> T;
    fn transform_normal(&self, normal: &T) -> T;
}

pub trait Interpolate {
    fn lerp(&self, other: &Self, t: f64) -> Self;
    fn slerp(&self, other: &Self, t: f64) -> Self;
}

pub trait BoundingVolume {
    type Point;
    
    fn contains(&self, point: &Self::Point) -> bool;
    fn intersects(&self, other: &Self) -> bool;
    fn merge(&self, other: &Self) -> Self;
    fn expand(&self, point: &Self::Point) -> Self;
}
```

#### 拓扑 Traits
```rust
pub trait Topology {
    type Vertex;
    type Edge;
    type Face;
    
    fn vertices(&self) -> &[Self::Vertex];
    fn edges(&self) -> &[Self::Edge];
    fn faces(&self) -> &[Self::Face];
    
    fn euler_characteristic(&self) -> i32;
    fn is_manifold(&self) -> bool;
    fn is_closed(&self) -> bool;
}

pub trait Mesh: Topology {
    fn vertex_count(&self) -> usize;
    fn edge_count(&self) -> usize;
    fn face_count(&self) -> usize;
}
```

#### 优化 Traits
```rust
pub trait Objective<T> {
    fn evaluate(&self, x: &T) -> f64;
    fn gradient(&self, x: &T) -> T;
    fn hessian(&self, x: &T) -> Matrix;
}

pub trait Constraint<T> {
    fn is_satisfied(&self, x: &T) -> bool;
    fn violation(&self, x: &T) -> f64;
    fn project(&self, x: &T) -> T;
}
```

### 拥有的能力
- 统一接口：为所有数学对象提供一致的 trait 抽象
- 泛型编程：支持编译时多态和类型安全
- 可扩展性：用户可以为自定义类型实现 trait
- 零成本抽象：trait 方法在编译时单态化，无运行时开销
- 组合性：trait 可以组合和继承

### 边界

**做什么**：
- 定义核心 trait 体系
- 提供默认实现
- 保证类型安全

**不做什么**：
- 不实现具体的数据结构（由其他模块实现）
- 不包含算法实现（仅接口定义）
- 不处理运行时多态（仅编译时）

**依赖**：
- rcmg-scalar（标量类型）

**被依赖**：
- rcmg-core（实现 trait）
- rcmg-linalg（实现 trait）
- rcmg-geometry（实现 trait）
- 所有上层模块

### 文件结构

```
rcmg-traits/
├── Cargo.toml
├── src/
│   ├── lib.rs              # 模块入口
│   ├── num.rs              # 数值 traits
│   ├── vector.rs           # 向量 traits
│   ├── matrix.rs           # 矩阵 traits
│   ├── geometry.rs         # 几何 traits
│   ├── topology.rs         # 拓扑 traits
│   ├── optim.rs            # 优化 traits
│   └── util.rs             # 工具 traits
├── tests/
│   └── traits_test.rs
└── examples/
    └── custom_impl.rs
```


# L2: 数学基础层

