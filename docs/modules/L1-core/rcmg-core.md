# rcmg-core 模块规格

> 层级：L1 - 核心原语层
> 当前状态：已有基础类型、集合、图关系和修订等实现，实际API以源码/导出为准；未声明全模块验收完成。
> 更新：2026-10-19；下文2026-04-26接口草案保留历史语境，不作为当前API签名或完成状态。

## 当前通用有向图合同

`rcmg-core::DirectedGraph<N>` 保留原基础有向关系所有权；`N: Ord + Clone`仅表达稳定身份。
节点与有序邻接集合保持原布局，`add_node/add_edge`仍去重边、登记两端，不取代领域作者。
其排序委托同一 `directed_graph::topological_order`；通用核不携带资源、CAD、修订或UI类型。

- 借用排序接收可克隆节点迭代器、纯邻接闭包和 `ReadyQueue` 静态策略；只维护临时入度/就绪/输出，
  不复制领域载荷或邻接。Ord/Eq一致、节点唯一、调用期间快照和邻接枚举稳定是前置条件。
- `BTreeSet`、`VecDeque`、`Vec`直接提供升序、FIFO、LIFO；首批就绪节点按身份升序登记，后续遵从邻接枚举。
  返回 `GraphOrder { order, complete }`，有环时保留最大可执行前缀；重复身份和未登记目标显式返回错误。
  平行边按枚举次数计数/递减；原拥有型图的边去重合同保持。
- 原 `try_topological_order`保留完整无环Option合同；公开前缀查询与 `analyze`的真实循环SCC诊断分开，
  不为只需排序的调用方额外计算SCC。
- `depth_first_finish`使用显式迭代器栈，保持根与邻接顺序、返回完成序和独立循环标记。
  所有可达节点参与，空邻接是叶子，不要求根列举全部节点；用于依赖排序时必须检查循环标记。
  SCC完成序与渲染DFS复用该核，避免深链递归栈溢出，不复制邻接。

当前BTree临时表的排序/DFS成本为O((V+E)log V)，额外状态O(V)，领域邻接自身查询成本另计。
核心不猜测领域数量/内存预算；外部输入上限、边方向、单位、选定子图、错误文本仍由原适配器负责。
没有逐元素Python调用、第二份长生命周期图注册器或运行时策略分派。
ECS、资产、脚本、修订、三处CAD及渲染已接通各自原合同；960组选集与64组渲染顺序同旧版，
512种三节点图×三队列与独立可达性oracle一致，DFS覆盖五万节点链。

`RevisionDag::validate`的环由已登记修订的作者父关系决定，缺父项、重复父项和派生children问题独立报告。
原父引用扫描证明严格递增序号的关系无环；否则借用父数组反向遍历同一Kahn核，反转全部边不改变循环真值。
不复制整图、不信任children、不修改Arc快照或分支/撤销，也不把合法非单调序号视作非法。
同进程交替测量4096节点环查询p50旧整图投影31.4493 ms、借用10.0497 ms；不等于完整validate或App延迟。

核心std配置267项通过、3项性能默认忽略；libm主机配置的五个明确公开目标20项通过、1项性能默认忽略，
对应严格Clippy通过。全部配置、最低Rust1.94、嵌入式、Release、真实App/GPU仍未验收。
准入及剩余沿[权威规划第3.2节](../../../RCMG_PROFESSIONAL_MATH_ARCHITECTURE.md#algorithm-adapter-migration)；
本批范围、兼容边界与证据见[收尾回执](../../../../process/reviews/GRAPH_MIGRATION_COMPLETION_2026-10-19.md)。

## 当前四元数与配置合同

`Quat<f32>::slerp_simd` 保留公开名称和签名，复用已有泛型 `Quat<T>::slerp`，
不再维护错误的acos/sin近似副本，也不承诺该兼容入口具有独立SIMD加速。
有限单位输入及插值区间[0,1]是当前旋转合同的前提；最短路径、等价反号、近重合、轴角及非同轴方向均有独立oracle。
`slerp_fast`仍为nlerp近似，乘法和快速归一化各保留原语义；非法输入可失败层和近似误差预算仍需后续审计。
数值调用复用原FloatScalar的std/libm分派；集合只补齐alloc导入，不改Arena身份、回滚或领域访问者。

该四元数切片当时std配置252项、libm公开合同12项通过；当前图迁移后的组合结果见上节，
两种明确目标范围的严格Clippy通过；这些测试不能替代嵌入式目标、全部feature、Release或真实GPU/App验收。
记录及剩余见[本片回执](../../../../process/reviews/QUATERNION_PORTABILITY_2026-10-19.md)，沿原权威规划继续逐项迁移。

## 2026-04-26接口草案（历史参考）


### 模块定位
提供 RCMG 项目的核心基础类型、常量定义和通用工具函数，是所有其他模块的基石。

### 要实现的功能

#### 1. 向量类型

##### 1.1 Vec2 - 2D 向量

```rust
// src/vec.rs

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Vec2<T = f32> {
    pub x: T,
    pub y: T,
}

impl<T: Numeric> Vec2<T> {
    pub fn new(x: T, y: T) -> Self;
    pub fn zero() -> Self;
    pub fn one() -> Self;
    pub fn unit_x() -> Self;
    pub fn unit_y() -> Self;
    
    // 基础运算
    pub fn dot(self, rhs: Self) -> T;
    pub fn length(self) -> T;
    pub fn length_squared(self) -> T;
    pub fn normalize(self) -> Self;
    pub fn distance(self, rhs: Self) -> T;
    pub fn lerp(self, rhs: Self, t: T) -> Self;
    
    // 2D 特有
    pub fn perp(self) -> Self;  // 垂直向量
    pub fn cross(self, rhs: Self) -> T;  // 2D 叉积（标量）
    pub fn angle(self) -> T;
    pub fn rotate(self, angle: T) -> Self;
}
```

##### 1.2 Vec3 - 3D 向量

```rust
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Vec3<T = f32> {
    pub x: T,
    pub y: T,
    pub z: T,
}

impl<T: Numeric> Vec3<T> {
    pub fn new(x: T, y: T, z: T) -> Self;
    pub fn zero() -> Self;
    pub fn one() -> Self;
    pub fn unit_x() -> Self;
    pub fn unit_y() -> Self;
    pub fn unit_z() -> Self;
    
    // 基础运算
    pub fn dot(self, rhs: Self) -> T;
    pub fn cross(self, rhs: Self) -> Self;
    pub fn length(self) -> T;
    pub fn length_squared(self) -> T;
    pub fn normalize(self) -> Self;
    pub fn distance(self, rhs: Self) -> T;
    pub fn lerp(self, rhs: Self, t: T) -> Self;
    
    // 几何运算
    pub fn angle(self, rhs: Self) -> T;
    pub fn project(self, onto: Self) -> Self;
    pub fn reject(self, from: Self) -> Self;
    pub fn reflect(self, normal: Self) -> Self;
    
    // 分量操作
    pub fn min(self, rhs: Self) -> Self;
    pub fn max(self, rhs: Self) -> Self;
    pub fn clamp(self, min: Self, max: Self) -> Self;
}
```

##### 1.3 Vec4 - 4D 向量

```rust
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Vec4<T = f32> {
    pub x: T,
    pub y: T,
    pub z: T,
    pub w: T,
}

impl<T: Numeric> Vec4<T> {
    pub fn new(x: T, y: T, z: T, w: T) -> Self;
    pub fn from_vec3(v: Vec3<T>, w: T) -> Self;
    pub fn xyz(self) -> Vec3<T>;
    
    // 基础运算
    pub fn dot(self, rhs: Self) -> T;
    pub fn length(self) -> T;
    pub fn normalize(self) -> Self;
}
```

#### 2. 矩阵类型

##### 2.1 Mat2 - 2x2 矩阵

```rust
// src/mat.rs

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Mat2<T = f32> {
    pub cols: [Vec2<T>; 2],
}

impl<T: Numeric> Mat2<T> {
    pub fn identity() -> Self;
    pub fn zero() -> Self;
    pub fn from_cols(c0: Vec2<T>, c1: Vec2<T>) -> Self;
    pub fn from_angle(angle: T) -> Self;
    
    pub fn transpose(self) -> Self;
    pub fn determinant(self) -> T;
    pub fn inverse(self) -> Option<Self>;
    pub fn mul_vec(self, v: Vec2<T>) -> Vec2<T>;
}
```

##### 2.2 Mat3 - 3x3 矩阵

```rust
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Mat3<T = f32> {
    pub cols: [Vec3<T>; 3],
}

impl<T: Numeric> Mat3<T> {
    pub fn identity() -> Self;
    pub fn zero() -> Self;
    pub fn from_cols(c0: Vec3<T>, c1: Vec3<T>, c2: Vec3<T>) -> Self;
    
    // 2D 变换（齐次坐标）
    pub fn from_translation_2d(v: Vec2<T>) -> Self;
    pub fn from_rotation_2d(angle: T) -> Self;
    pub fn from_scale_2d(v: Vec2<T>) -> Self;
    
    // 3D 旋转
    pub fn from_rotation_x(angle: T) -> Self;
    pub fn from_rotation_y(angle: T) -> Self;
    pub fn from_rotation_z(angle: T) -> Self;
    pub fn from_axis_angle(axis: Vec3<T>, angle: T) -> Self;
    pub fn from_quat(q: Quat<T>) -> Self;
    
    pub fn transpose(self) -> Self;
    pub fn determinant(self) -> T;
    pub fn inverse(self) -> Option<Self>;
    pub fn mul_vec(self, v: Vec3<T>) -> Vec3<T>;
}
```

##### 2.3 Mat4 - 4x4 矩阵

```rust
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Mat4<T = f32> {
    pub cols: [Vec4<T>; 4],
}

impl<T: Numeric> Mat4<T> {
    pub fn identity() -> Self;
    pub fn zero() -> Self;
    pub fn from_cols(c0: Vec4<T>, c1: Vec4<T>, c2: Vec4<T>, c3: Vec4<T>) -> Self;
    
    // 3D 变换
    pub fn from_translation(v: Vec3<T>) -> Self;
    pub fn from_rotation_x(angle: T) -> Self;
    pub fn from_rotation_y(angle: T) -> Self;
    pub fn from_rotation_z(angle: T) -> Self;
    pub fn from_scale(v: Vec3<T>) -> Self;
    pub fn from_quat(q: Quat<T>) -> Self;
    
    // 组合变换
    pub fn look_at(eye: Vec3<T>, target: Vec3<T>, up: Vec3<T>) -> Self;
    pub fn look_at_rh(eye: Vec3<T>, target: Vec3<T>, up: Vec3<T>) -> Self;
    pub fn look_at_lh(eye: Vec3<T>, target: Vec3<T>, up: Vec3<T>) -> Self;
    
    // 投影矩阵
    pub fn perspective(fov: T, aspect: T, near: T, far: T) -> Self;
    pub fn perspective_rh(fov: T, aspect: T, near: T, far: T) -> Self;
    pub fn perspective_lh(fov: T, aspect: T, near: T, far: T) -> Self;
    pub fn orthographic(left: T, right: T, bottom: T, top: T, near: T, far: T) -> Self;
    
    // 矩阵运算
    pub fn transpose(self) -> Self;
    pub fn determinant(self) -> T;
    pub fn inverse(self) -> Option<Self>;
    pub fn mul_vec(self, v: Vec4<T>) -> Vec4<T>;
    pub fn transform_point3(self, p: Vec3<T>) -> Vec3<T>;
    pub fn transform_vector3(self, v: Vec3<T>) -> Vec3<T>;
}
```

#### 3. 四元数类型

```rust
// src/quat.rs

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Quat<T = f32> {
    pub x: T,
    pub y: T,
    pub z: T,
    pub w: T,
}

impl<T: Numeric> Quat<T> {
    pub fn identity() -> Self;
    pub fn from_xyzw(x: T, y: T, z: T, w: T) -> Self;
    pub fn from_axis_angle(axis: Vec3<T>, angle: T) -> Self;
    pub fn from_euler(roll: T, pitch: T, yaw: T) -> Self;
    pub fn from_rotation_matrix(mat: Mat3<T>) -> Self;
    
    pub fn conjugate(self) -> Self;
    pub fn inverse(self) -> Self;
    pub fn normalize(self) -> Self;
    pub fn dot(self, rhs: Self) -> T;
    pub fn length(self) -> T;
    
    // 插值
    pub fn lerp(self, rhs: Self, t: T) -> Self;
    pub fn slerp(self, rhs: Self, t: T) -> Self;
    
    // 旋转
    pub fn rotate_vec(self, v: Vec3<T>) -> Vec3<T>;
    pub fn to_matrix(self) -> Mat3<T>;
    pub fn to_euler(self) -> (T, T, T);
}
```

#### 4. 变换类型

```rust
// src/transform.rs

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Transform<T = f32> {
    pub translation: Vec3<T>,
    pub rotation: Quat<T>,
    pub scale: Vec3<T>,
}

impl<T: Numeric> Transform<T> {
    pub fn identity() -> Self;
    pub fn from_translation(translation: Vec3<T>) -> Self;
    pub fn from_rotation(rotation: Quat<T>) -> Self;
    pub fn from_scale(scale: Vec3<T>) -> Self;
    pub fn from_trs(translation: Vec3<T>, rotation: Quat<T>, scale: Vec3<T>) -> Self;
    
    pub fn to_matrix(self) -> Mat4<T>;
    pub fn inverse(self) -> Self;
    pub fn transform_point(self, point: Vec3<T>) -> Vec3<T>;
    pub fn transform_vector(self, vector: Vec3<T>) -> Vec3<T>;
    pub fn lerp(self, rhs: Self, t: T) -> Self;
}
```

#### 5. 核心数值类型

```rust
// 核心数值类型别名
pub type Float = f64;
pub type Int = i64;
pub type UInt = u64;

// 数学常量
pub mod constants {
    pub const PI: f64 = std::f64::consts::PI;
    pub const TAU: f64 = std::f64::consts::TAU;
    pub const E: f64 = std::f64::consts::E;
    pub const SQRT_2: f64 = std::f64::consts::SQRT_2;
    pub const EPSILON: f64 = 1e-10;
    pub const INFINITY: f64 = f64::INFINITY;
}

// 精度控制
pub struct Tolerance {
    pub absolute: f64,
    pub relative: f64,
}

impl Tolerance {
    pub fn new(absolute: f64, relative: f64) -> Self;
    pub fn default() -> Self;
    pub fn strict() -> Self;
    pub fn loose() -> Self;
    pub fn is_zero(&self, value: f64) -> bool;
    pub fn is_equal(&self, a: f64, b: f64) -> bool;
}

// 内存布局控制
#[repr(C)]
pub struct Aligned<T, const ALIGN: usize> {
    data: T,
}

impl<T, const ALIGN: usize> Aligned<T, ALIGN> {
    pub fn new(data: T) -> Self;
    pub fn get(&self) -> &T;
    pub fn get_mut(&mut self) -> &mut T;
}

// 错误处理
#[derive(Debug, Clone, PartialEq)]
pub enum RcmgError {
    InvalidInput(String),
    DimensionMismatch { expected: usize, got: usize },
    NumericalInstability(String),
    NotConverged { iterations: usize, residual: f64 },
    OutOfBounds { index: usize, len: usize },
    Unsupported(String),
}

pub type Result<T> = std::result::Result<T, RcmgError>;

// 通用工具函数
pub mod utils {
    pub fn clamp<T: PartialOrd>(value: T, min: T, max: T) -> T;
    pub fn lerp(a: f64, b: f64, t: f64) -> f64;
    pub fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64;
    pub fn remap(value: f64, from_min: f64, from_max: f64, to_min: f64, to_max: f64) -> f64;
    pub fn approx_eq(a: f64, b: f64, epsilon: f64) -> bool;
}

// 内存池（用于高性能场景）
pub struct MemoryPool<T> {
    chunks: Vec<Vec<T>>,
    chunk_size: usize,
    free_list: Vec<*mut T>,
}

impl<T> MemoryPool<T> {
    pub fn new(chunk_size: usize) -> Self;
    pub fn allocate(&mut self) -> *mut T;
    pub fn deallocate(&mut self, ptr: *mut T);
    pub fn clear(&mut self);
}

// 位操作工具
pub mod bits {
    pub fn count_ones(value: u64) -> u32;
    pub fn count_zeros(value: u64) -> u32;
    pub fn leading_zeros(value: u64) -> u32;
    pub fn trailing_zeros(value: u64) -> u32;
    pub fn next_power_of_two(value: u64) -> u64;
    pub fn is_power_of_two(value: u64) -> bool;
}

// 哈希工具
pub mod hash {
    pub fn hash_combine(seed: u64, value: u64) -> u64;
    pub fn hash_f64(value: f64) -> u64;
    pub fn hash_slice<T: Hash>(slice: &[T]) -> u64;
}

// 序列化支持（可选特性）
#[cfg(feature = "serde")]
pub mod serde_support {
    pub fn serialize_f64_array<S>(array: &[f64], serializer: S) -> Result<S::Ok, S::Error>;
    pub fn deserialize_f64_array<'de, D>(deserializer: D) -> Result<Vec<f64>, D::Error>;
}
```

### 拥有的能力

1. **基础数学类型**（所有模块的唯一来源）
   - 向量类型：Vec2/Vec3/Vec4<T>（泛型支持 f32/f64）
   - 矩阵类型：Mat2/Mat3/Mat4<T>（列主序存储）
   - 四元数类型：Quat<T>（旋转表示）
   - 变换类型：Transform<T>（TRS 组合）
   - C 兼容的内存布局（#[repr(C)]）

2. **类型系统基础**
   - 统一的数值类型别名（Float/Int/UInt）
   - 内存对齐控制（Aligned<T, ALIGN>）
   - 泛型数值 trait（Numeric）

3. **精度控制**
   - 可配置的容差系统（Tolerance）
   - 浮点数比较工具（approx_eq）
   - 多级精度预设（default/strict/loose）

4. **错误处理**
   - 统一的错误类型（RcmgError）
   - 详细的错误信息（维度不匹配、数值不稳定等）
   - Result 类型别名

5. **性能优化工具**
   - 内存池（MemoryPool）用于减少分配开销
   - 位操作工具（bits 模块）
   - 哈希工具（hash 模块）

6. **通用工具函数**
   - 数学插值（lerp/smoothstep/remap）
   - 值域限制（clamp）
   - 序列化支持（可选）

### 边界

**做什么**：
- 提供所有基础数学类型（Vec2/3/4, Mat2/3/4, Quat, Transform）
- 提供所有模块共享的基础类型和常量
- 定义统一的错误处理机制
- 提供通用的数学和工具函数
- 管理内存对齐和布局
- 提供性能优化的基础设施（内存池、位操作）

**不做什么**：
- 不实现高级数学算法（由 rcmg-linalg、rcmg-calculus 等负责）
- 不提供工程语义类型（Point, Direction, Axis 由 rcmg-geometry 负责）
- 不处理 SIMD 或 GPU 加速（由 rcmg-simd、rcmg-gpu 负责）
- 不实现领域特定逻辑（由 L5/L6 层负责）

**依赖关系**：
- 上游依赖：无（零依赖）
- 下游依赖：被所有其他 RCMG 模块依赖
- 外部依赖：仅标准库（std）

### 文件结构

```
rcmg-core/
├── Cargo.toml
├── src/
│   ├── lib.rs              # 模块入口，导出所有公共 API
│   ├── vec.rs              # 向量类型（Vec2/Vec3/Vec4）
│   ├── mat.rs              # 矩阵类型（Mat2/Mat3/Mat4）
│   ├── quat.rs             # 四元数类型（Quat）
│   ├── transform.rs        # 变换类型（Transform）
│   ├── numeric.rs          # 数值 trait（Numeric）
│   ├── types.rs            # 核心类型别名（Float/Int/UInt）
│   ├── constants.rs        # 数学常量定义
│   ├── tolerance.rs        # 精度控制（Tolerance）
│   ├── error.rs            # 错误类型和 Result 别名
│   ├── aligned.rs          # 内存对齐类型（Aligned<T, ALIGN>）
│   ├── utils.rs            # 通用工具函数（clamp/lerp/smoothstep）
│   ├── memory_pool.rs      # 内存池实现
│   ├── bits.rs             # 位操作工具
│   ├── hash.rs             # 哈希工具
│   └── serde_support.rs    # 序列化支持（feature gated）
├── tests/
│   ├── vec_tests.rs        # 向量测试
│   ├── mat_tests.rs        # 矩阵测试
│   ├── quat_tests.rs       # 四元数测试
│   ├── transform_tests.rs  # 变换测试
│   ├── tolerance_tests.rs  # 精度控制测试
│   ├── utils_tests.rs      # 工具函数测试
│   ├── memory_pool_tests.rs # 内存池测试
│   └── bits_tests.rs       # 位操作测试
├── benches/
│   ├── vec.rs              # 向量性能基准
│   ├── mat.rs              # 矩阵性能基准
│   ├── memory_pool.rs      # 内存池性能基准
│   └── utils.rs            # 工具函数性能基准
└── examples/
    ├── vec_math.rs         # 向量数学示例
    ├── mat_transform.rs    # 矩阵变换示例
    ├── quat_rotation.rs    # 四元数旋转示例
    ├── tolerance.rs        # 精度控制示例
    └── memory_pool.rs      # 内存池使用示例
```

