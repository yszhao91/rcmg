# RCMG 类型系统分析与设计

**分析时间**: 2026-04-27  
**参考标准**: OCCT gp_ 包、CGAL Kernel  
**目标**: 建立类型安全的几何类型系统

---

## 1. OCCT 类型系统设计模式

### 1.1 三层类型架构

OCCT 使用三层类型系统来区分不同的几何语义：

```cpp
// L0: 原始坐标数据（Raw Coordinates）
gp_XYZ coords(1.0, 2.0, 3.0);  // 只是三个数字，无语义

// L1: 语义类型（Semantic Types）
gp_Pnt point(1.0, 2.0, 3.0);   // 点（位置）
gp_Vec vector(1.0, 2.0, 3.0);  // 向量（位移）

// L2: 约束类型（Constrained Types）
gp_Dir direction(1.0, 2.0, 3.0); // 方向（单位向量）
```

### 1.2 运算符重载的语义约束

OCCT 通过**限制运算符重载**来强制几何语义：

| 运算 | gp_XYZ | gp_Pnt | gp_Vec | gp_Dir | 几何意义 |
|------|--------|--------|--------|--------|----------|
| `a + b` | ✅ | ❌ | ✅ | ❌ | 两个位置相加无意义 |
| `a - b` | ✅ | ✅→Vec | ✅ | ❌ | 两点相减得位移 |
| `a * scalar` | ✅ | ❌ | ✅ | ❌ | 点不能缩放 |
| `a / scalar` | ✅ | ❌ | ✅ | ❌ | 点不能缩放 |
| `dot(a, b)` | ✅ | ❌ | ✅ | ✅ | 点没有点积 |
| `cross(a, b)` | ✅ | ❌ | ✅ | ✅ | 点没有叉积 |

**关键设计原则**：
- `gp_XYZ`: 完全开放的算术运算（内部计算用）
- `gp_Pnt`: 只允许几何上有意义的操作（位置语义）
- `gp_Vec`: 允许向量空间的所有运算（位移语义）
- `gp_Dir`: 保证归一化，禁止破坏单位长度的运算

### 1.3 类型转换规则

```cpp
// ✅ 允许的转换
gp_Pnt p1(1, 2, 3);
gp_Pnt p2(4, 5, 6);
gp_Vec v = p2 - p1;           // 两点相减 → 向量
gp_Pnt p3 = p1.Translated(v); // 点 + 向量 → 点
gp_Dir d(v);                  // 向量 → 方向（自动归一化）

// ❌ 禁止的操作（编译错误）
// gp_Pnt p4 = p1 + p2;       // 两点相加无意义
// gp_Pnt p5 = p1 * 2.0;      // 点不能缩放
// gp_Dir d2 = d * 2.0;       // 方向不能缩放（破坏单位长度）
```

---

## 2. CGAL 类型系统设计模式

### 2.1 Kernel 参数化设计

CGAL 使用 **Kernel 模板参数** 来统一管理几何类型：

```cpp
// 选择 Kernel（决定数值类型和精度）
typedef CGAL::Exact_predicates_inexact_constructions_kernel K;

// 从 Kernel 获取类型
typedef K::Point_3    Point_3;
typedef K::Vector_3   Vector_3;
typedef K::Direction_3 Direction_3;

// 使用
Point_3 p1(1, 2, 3);
Point_3 p2(4, 5, 6);
Vector_3 v = p2 - p1;  // 两点相减 → 向量
```

### 2.2 类型安全的运算符

CGAL 同样通过运算符重载限制来保证类型安全：

```cpp
// ✅ 允许的操作
Point_3 p1(1, 2, 3);
Point_3 p2(4, 5, 6);
Vector_3 v = p2 - p1;      // Point - Point → Vector
Point_3 p3 = p1 + v;       // Point + Vector → Point
Vector_3 v2 = v * 2.0;     // Vector * Scalar → Vector
Direction_3 d(v);          // Vector → Direction（归一化）

// ❌ 禁止的操作（编译错误）
// Point_3 p4 = p1 + p2;   // Point + Point 不允许
// Point_3 p5 = p1 * 2.0;  // Point * Scalar 不允许
```

### 2.3 Kernel 的优势

1. **数值类型灵活性**：可以切换精确算术和浮点算术
2. **类型一致性**：所有几何类型来自同一个 Kernel
3. **算法泛型**：算法可以对不同 Kernel 工作
4. **编译期检查**：类型错误在编译期捕获

---

## 3. RCMG 当前问题分析

### 3.1 问题 1：XYZ 类型语义混淆

**当前实现**：
```rust
// crates/rcmg-core/src/xyz.rs
pub struct XYZ<T> {
    pub x: T,
    pub y: T,
    pub z: T,
}

// ❌ 问题：XYZ 既用于点，又用于向量
let p1 = XYZ::new(1.0, 2.0, 3.0);  // 是点还是向量？不知道！
let p2 = XYZ::new(4.0, 5.0, 6.0);
let v = p2 - p1;                    // 可以编译，但语义不明确
let p3 = p1 + p2;                   // ❌ 可以编译，但数学上错误！
```

**根本原因**：
- XYZ 类型没有区分点和向量的语义
- 运算符重载允许所有算术运算
- 类型系统无法阻止无意义的操作

### 3.2 问题 2：缺少 Vec3/Vec2 类型

**当前状态**：
```rust
// ❌ 没有独立的 Vec3 类型
// rcmg-core 只有 XYZ，没有 Vec3
// rcmg-geometry 的 Point3 内部使用 XYZ
```

**应该有的设计**：
```rust
// ✅ 应该有三个独立类型
pub struct XYZ<T> { x: T, y: T, z: T }      // L0: 原始坐标
pub struct Point3<T> { inner: XYZ<T> }      // L1: 点（位置）
pub struct Vec3<T> { inner: XYZ<T> }        // L1: 向量（位移）
pub struct Direction3<T> { inner: Vec3<T> } // L2: 方向（单位向量）
```

### 3.3 问题 3：运算符重载过于宽松

**当前实现**：
```rust
// crates/rcmg-geometry/src/primitives.rs
impl<T: Scalar> Add for Point3<T> {
    type Output = Point3<T>;
    fn add(self, other: Point3<T>) -> Point3<T> {
        // ❌ 允许 Point + Point，数学上无意义！
        Point3::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}
```

**应该的设计**：
```rust
// ✅ Point + Point 应该编译错误
// impl Add<Point3> for Point3 { ... }  // 删除这个实现

// ✅ 只允许 Point + Vec3 → Point
impl<T: Scalar> Add<Vec3<T>> for Point3<T> {
    type Output = Point3<T>;
    fn add(self, v: Vec3<T>) -> Point3<T> { ... }
}

// ✅ 只允许 Point - Point → Vec3
impl<T: Scalar> Sub<Point3<T>> for Point3<T> {
    type Output = Vec3<T>;
    fn sub(self, other: Point3<T>) -> Vec3<T> { ... }
}
```

---

## 4. RCMG 类型系统设计方案

### 4.1 类型层次结构

```
L0: 原始坐标（Raw Coordinates）
├── XYZ<T>  - 三维坐标（内部使用）
└── XY<T>   - 二维坐标（内部使用）

L1: 语义类型（Semantic Types）
├── Point3<T>  - 三维点（位置）
├── Point2<T>  - 二维点（位置）
├── Vec3<T>    - 三维向量（位移）
└── Vec2<T>    - 二维向量（位移）

L2: 约束类型（Constrained Types）
├── Direction3<T>  - 三维方向（单位向量）
└── Direction2<T>  - 二维方向（单位向量）
```

### 4.2 运算符重载规则

| 运算 | Point3 | Vec3 | Direction3 | 返回类型 | 几何意义 |
|------|--------|------|------------|----------|----------|
| `Point + Point` | ❌ | - | - | - | 无意义 |
| `Point - Point` | ✅ | - | - | Vec3 | 位移 |
| `Point + Vec3` | ✅ | - | - | Point3 | 平移 |
| `Point - Vec3` | ✅ | - | - | Point3 | 平移 |
| `Vec3 + Vec3` | - | ✅ | - | Vec3 | 向量加法 |
| `Vec3 - Vec3` | - | ✅ | - | Vec3 | 向量减法 |
| `Vec3 * Scalar` | - | ✅ | - | Vec3 | 缩放 |
| `Vec3 / Scalar` | - | ✅ | - | Vec3 | 缩放 |
| `Vec3.dot(Vec3)` | - | ✅ | ✅ | Scalar | 点积 |
| `Vec3.cross(Vec3)` | - | ✅ | ✅ | Vec3 | 叉积 |
| `Direction3 * Scalar` | - | - | ❌ | - | 破坏单位长度 |

### 4.3 类型转换规则

```rust
// ✅ 允许的转换
let p1 = Point3::new(1.0, 2.0, 3.0);
let p2 = Point3::new(4.0, 5.0, 6.0);
let v: Vec3 = p2 - p1;              // Point - Point → Vec3
let p3 = p1 + v;                    // Point + Vec3 → Point
let dir = Direction3::from_vec(v);  // Vec3 → Direction3（归一化）
let v2 = dir.as_vec();              // Direction3 → Vec3

// ❌ 禁止的转换（编译错误）
// let p4 = p1 + p2;                // Point + Point 不允许
// let p5 = p1 * 2.0;               // Point * Scalar 不允许
// let dir2 = dir * 2.0;            // Direction * Scalar 不允许
```

### 4.4 内部实现策略

```rust
// L0: 原始坐标（私有，内部使用）
#[derive(Debug, Clone, Copy)]
struct XYZ<T> {
    pub(crate) x: T,
    pub(crate) y: T,
    pub(crate) z: T,
}

// L1: 点类型（公开）
#[derive(Debug, Clone, Copy)]
pub struct Point3<T> {
    inner: XYZ<T>,  // 使用 XYZ 作为内部存储
}

impl<T: Scalar> Point3<T> {
    pub fn new(x: T, y: T, z: T) -> Self {
        Self { inner: XYZ { x, y, z } }
    }
    
    pub fn x(&self) -> T { self.inner.x }
    pub fn y(&self) -> T { self.inner.y }
    pub fn z(&self) -> T { self.inner.z }
}

// L1: 向量类型（公开）
#[derive(Debug, Clone, Copy)]
pub struct Vec3<T> {
    inner: XYZ<T>,  // 使用 XYZ 作为内部存储
}

impl<T: Scalar> Vec3<T> {
    pub fn new(x: T, y: T, z: T) -> Self {
        Self { inner: XYZ { x, y, z } }
    }
    
    pub fn x(&self) -> T { self.inner.x }
    pub fn y(&self) -> T { self.inner.y }
    pub fn z(&self) -> T { self.inner.z }
    
    pub fn dot(&self, other: &Vec3<T>) -> T {
        self.inner.x * other.inner.x +
        self.inner.y * other.inner.y +
        self.inner.z * other.inner.z
    }
    
    pub fn cross(&self, other: &Vec3<T>) -> Vec3<T> {
        Vec3::new(
            self.inner.y * other.inner.z - self.inner.z * other.inner.y,
            self.inner.z * other.inner.x - self.inner.x * other.inner.z,
            self.inner.x * other.inner.y - self.inner.y * other.inner.x,
        )
    }
    
    pub fn length(&self) -> T {
        (self.dot(self)).sqrt()
    }
    
    pub fn normalize(&self) -> Vec3<T> {
        let len = self.length();
        Vec3::new(
            self.inner.x / len,
            self.inner.y / len,
            self.inner.z / len,
        )
    }
}

// L2: 方向类型（公开，保证归一化）
#[derive(Debug, Clone, Copy)]
pub struct Direction3<T> {
    inner: Vec3<T>,  // 保证 inner.length() == 1.0
}

impl<T: Float> Direction3<T> {
    pub fn from_vec(v: Vec3<T>) -> Self {
        Self { inner: v.normalize() }
    }
    
    pub fn as_vec(&self) -> Vec3<T> {
        self.inner
    }
    
    pub fn dot(&self, other: &Direction3<T>) -> T {
        self.inner.dot(&other.inner)
    }
    
    pub fn cross(&self, other: &Direction3<T>) -> Direction3<T> {
        Direction3::from_vec(self.inner.cross(&other.inner))
    }
}
```

---

## 5. 实施计划

### 5.1 P0 - 类型系统基础（必须立即修复）

1. **添加 Vec3 和 Vec2 类型**
   - 位置：`crates/rcmg-core/src/vec3.rs`
   - 位置：`crates/rcmg-core/src/vec2.rs`
   - 实现：基本向量运算、点积、叉积、归一化

2. **修复 Point3/Point2 运算符重载**
   - 删除：`impl Add<Point3> for Point3`（Point + Point）
   - 删除：`impl Mul<Scalar> for Point3`（Point * Scalar）
   - 添加：`impl Add<Vec3> for Point3`（Point + Vec3 → Point）
   - 添加：`impl Sub<Point3> for Point3`（Point - Point → Vec3）

3. **更新 Direction3/Direction2**
   - 修改内部存储：从 `XYZ` 改为 `Vec3`
   - 禁止缩放运算符：删除 `impl Mul<Scalar> for Direction3`

### 5.2 P1 - 几何图元补充

4. **统一 Box 定义**
   - 从 `rcmg-collision` 移动到 `rcmg-geometry`
   - 重命名为 `Box3` 以保持命名一致性

5. **补充缺失的几何图元**
   - `Sphere<T>` - 球体
   - `Cylinder<T>` - 圆柱体
   - `Cone<T>` - 圆锥体
   - `Torus<T>` - 圆环体
   - `OBB<T>` - 有向包围盒

### 5.3 P2 - 清理重复定义

6. **统一 BoundingBox 定义**
   - 删除 `rcmg-bim::BoundingBox`
   - 删除 `rcmg-autonomous::BoundingBox3D`
   - 统一使用 `rcmg-geometry::AABB`

---

## 6. 测试策略

### 6.1 编译期测试（类型安全）

```rust
#[test]
fn test_type_safety() {
    let p1 = Point3::new(1.0, 2.0, 3.0);
    let p2 = Point3::new(4.0, 5.0, 6.0);
    
    // ✅ 应该编译通过
    let v: Vec3<f64> = p2 - p1;
    let p3 = p1 + v;
    
    // ❌ 应该编译失败（取消注释会报错）
    // let p4 = p1 + p2;  // Point + Point
    // let p5 = p1 * 2.0; // Point * Scalar
}
```

### 6.2 运行时测试（数值正确性）

```rust
#[test]
fn test_vector_operations() {
    let v1 = Vec3::new(1.0, 0.0, 0.0);
    let v2 = Vec3::new(0.0, 1.0, 0.0);
    
    // 点积
    assert_eq!(v1.dot(&v2), 0.0);
    
    // 叉积
    let v3 = v1.cross(&v2);
    assert_eq!(v3.x(), 0.0);
    assert_eq!(v3.y(), 0.0);
    assert_eq!(v3.z(), 1.0);
    
    // 归一化
    let v4 = Vec3::new(3.0, 4.0, 0.0);
    let v5 = v4.normalize();
    assert!((v5.length() - 1.0).abs() < 1e-10);
}
```

---

## 7. 参考资料

### 7.1 OCCT 文档
- [OCCT gp Package](https://dev.opencascade.org/doc/refman/html/package_gp.html)
- gp_XYZ: 原始坐标类
- gp_Pnt: 点类
- gp_Vec: 向量类
- gp_Dir: 方向类

### 7.2 CGAL 文档
- [CGAL Kernel Manual](https://doc.cgal.org/latest/Kernel_23/index.html)
- Point_3: 点类
- Vector_3: 向量类
- Direction_3: 方向类

### 7.3 设计原则
- **类型安全优先**：用类型系统防止错误，而不是运行时检查
- **语义明确**：每个类型有清晰的几何意义
- **零成本抽象**：类型包装不应引入运行时开销
- **编译期检查**：错误应该在编译期捕获，而不是运行时

---

**分析人**: Claude Opus 4.7  
**参考标准**: OCCT 7.x, CGAL 5.x  
**置信度**: 高（基于成熟库的设计模式）
