# rcmg-traits

RCMG 核心 Trait 体系 - 为整个 RCMG 生态系统提供统一的抽象接口，支持泛型编程和多态。

## 功能特性

- **数值抽象** - Zero, One, Num traits 提供基础数值类型抽象
- **向量空间** - VectorSpace, InnerProduct, CrossProduct 定义向量运算
- **矩阵运算** - Matrix, SquareMatrix 提供矩阵操作接口
- **几何变换** - Transform, Interpolate, BoundingVolume 支持几何操作
- **拓扑结构** - Topology, Mesh 定义拓扑抽象
- **优化算法** - Objective, Constraint 支持优化问题建模
- **no_std 支持** - 可在嵌入式环境使用

## 快速开始

```rust
use rcmg_traits::{Zero, One, VectorSpace, InnerProduct};

// 使用 Zero trait 检查原点
fn is_origin<T: Zero + PartialEq>(point: &T) -> bool {
    point.is_zero()
}

// 使用 VectorSpace trait 计算中点
fn midpoint<V: VectorSpace>(a: &V, b: &V) -> V
where
    V::Scalar: From<f64>
{
    let half = V::Scalar::from(0.5);
    a.add(b).mul(half)
}

// 使用 InnerProduct trait 计算夹角
fn angle<V: InnerProduct>(a: &V, b: &V) -> V::Scalar
where
    V::Scalar: From<f64>
{
    let cos_theta = a.dot(b) / (a.norm() * b.norm());
    // 返回 cos 值，实际使用需要 acos
    cos_theta
}
```

## 核心 API

### 数值 Traits (num)

- `Zero` - 加法单位元，提供 `zero()` 和 `is_zero()`
- `One` - 乘法单位元，提供 `one()` 和 `is_one()`
- `Num` - 组合数值操作，提供 `abs()` 和 `signum()`

### 向量 Traits (vector)

- `VectorSpace` - 向量空间基本操作（加减乘除、取反）
- `InnerProduct` - 内积空间（点积、范数、归一化、距离）
- `CrossProduct` - 三维向量叉积

### 矩阵 Traits (matrix)

- `Matrix` - 通用矩阵操作（转置、行列访问）
- `SquareMatrix` - 方阵操作（行列式、逆矩阵、迹）

### 几何 Traits (geometry)

- `Transform` - 几何变换（变换点、向量、法向量）
- `Interpolate` - 插值操作（线性插值、球面插值）
- `BoundingVolume` - 包围体（包含判断、相交检测、合并）

### 拓扑 Traits (topology)

- `Topology` - 拓扑结构基本操作
- `Mesh` - 网格数据结构接口

### 优化 Traits (optim)

- `Objective` - 目标函数接口
- `Constraint` - 约束条件接口

## 使用示例

### 示例 1: 泛型向量运算

```rust
use rcmg_traits::{VectorSpace, InnerProduct};

// 泛型函数：计算向量投影
fn project<V: InnerProduct>(v: &V, onto: &V) -> V
where
    V::Scalar: Copy
{
    let scale = v.dot(onto) / onto.norm_squared();
    onto.mul(scale)
}

// 泛型函数：判断向量是否正交
fn is_orthogonal<V: InnerProduct>(a: &V, b: &V) -> bool
where
    V::Scalar: PartialEq + From<f64>
{
    let dot = a.dot(b);
    let zero = V::Scalar::from(0.0);
    dot == zero
}
```

### 示例 2: 几何变换

```rust
use rcmg_traits::Transform;

// 批量变换点集
fn transform_points<T, P>(transform: &T, points: &[P]) -> Vec<P>
where
    T: Transform<P>,
    P: Clone,
{
    points.iter().map(|p| transform.transform(p)).collect()
}
```

### 示例 3: 包围体操作

```rust
use rcmg_traits::BoundingVolume;

// 计算点集的包围体
fn compute_bounds<B: BoundingVolume>(points: &[B::Point]) -> Option<B>
where
    B::Point: Clone,
{
    let mut iter = points.iter();
    let first = iter.next()?;
    
    // 需要初始包围体实现
    // 这里仅展示接口使用
    None
}
```

## 性能特性

- **零成本抽象** - Trait 方法通常内联，无运行时开销
- **编译时多态** - 通过泛型实现，无虚函数调用
- **no_std 兼容** - 使用 libm 提供数学函数，支持嵌入式环境

## 依赖关系

### 直接依赖
- `libm` (0.2) - no_std 环境的数学函数

### 被依赖模块
- `rcmg-core` - 核心数学类型实现这些 traits
- `rcmg-geometry` - 几何类型实现这些 traits
- `rcmg-linalg` - 线性代数类型实现这些 traits
- 几乎所有 RCMG 模块都依赖此 crate

## 设计原则

1. **最小化依赖** - 仅依赖 libm，保持轻量
2. **关注点分离** - 每个模块专注一类抽象
3. **可组合性** - Traits 可以组合使用
4. **向后兼容** - 遵循语义化版本控制

## 参考资料

- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) - Rust API 设计指南
- [num-traits](https://docs.rs/num-traits/) - 数值 traits 参考
- [nalgebra](https://docs.rs/nalgebra/) - 线性代数 traits 参考
