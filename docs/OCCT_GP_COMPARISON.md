# OCCT gp 包与 RCMG 对照表

**OCCT gp** = Geometry Package（几何包），是 Open CASCADE 的基础数学类型库。

---

## 1. 基础向量和点

| OCCT | RCMG | 说明 | 状态 |
|------|------|------|------|
| `gp_XYZ` | `rcmg_core::XYZ<T>` | 三维坐标（底层数据） | ✅ 已实现 |
| `gp_XY` | `rcmg_core::XY<T>` | 二维坐标（底层数据） | ✅ 已实现 |
| `gp_Pnt` | `rcmg_geometry::Point3` | 三维点（位置） | ✅ 已实现 |
| `gp_Pnt2d` | - | 二维点 | ⚠️ 需要添加 |
| `gp_Vec` | - | 三维向量（位移、速度） | ⚠️ 需要添加 Vec3 类型 |
| `gp_Vec2d` | - | 二维向量 | ⚠️ 需要添加 Vec2 类型 |
| `gp_Dir` | `rcmg_geometry::Direction3` | 单位方向向量（从 Pnt 和 Vec 计算） | ✅ 已实现 |
| `gp_Dir2d` | `rcmg_geometry::Direction2` | 二维单位方向 | ✅ 已实现 |

**重要概念差异**：

### OCCT 的类型语义
```cpp
gp_XYZ xyz(1, 2, 3);           // 底层坐标数据（无语义）
gp_Pnt point(1, 2, 3);         // 点（表示位置）
gp_Vec vector(1, 2, 3);        // 向量（表示位移、速度、力）
gp_Dir direction(1, 0, 0);     // 单位方向向量（自动归一化）

// 语义区别：
gp_Pnt p1, p2;
gp_Vec v = p2 - p1;            // 两点相减得到向量
gp_Pnt p3 = p1 + v;            // 点加向量得到点
// gp_Pnt p4 = p1 + p2;        // ❌ 错误！两点不能相加
```

### RCMG 当前的问题
```rust
// ❌ 当前 RCMG 混用 XYZ 表示点和向量，语义不清晰
let p1 = XYZ::new(1.0, 2.0, 3.0);  // 是点还是向量？
let p2 = XYZ::new(4.0, 5.0, 6.0);
let v = p2 - p1;                    // 可以编译，但语义不明确
let p3 = p1 + p2;                   // ❌ 可以编译，但数学上错误！
```

### 应该如何修正
```rust
// ✅ 正确的类型系统
let p1 = Point3::new(1.0, 2.0, 3.0);   // 点（位置）
let p2 = Point3::new(4.0, 5.0, 6.0);
let v = p2 - p1;                        // 得到 Vec3（向量）
let p3 = p1 + v;                        // 点 + 向量 = 点
// let p4 = p1 + p2;                    // ❌ 编译错误！类型系统阻止
```

**设计建议**：
- `XYZ<T>` - 底层坐标数据（类似 gp_XYZ）
- `Point3` - 点类型，包装 XYZ（类似 gp_Pnt）
- **需要添加 `Vec3`** - 向量类型，包装 XYZ（类似 gp_Vec）
- `Direction3` - 单位方向，包装 XYZ（类似 gp_Dir）

---

## 2. 坐标系和轴

| OCCT | RCMG | 说明 | 状态 |
|------|------|------|------|
| `gp_Ax1` | `rcmg_geometry::Axis` | 轴（点 + 方向） | ✅ 已实现 |
| `gp_Ax2` | `rcmg_geometry::CoordinateSystem` | 右手坐标系（原点 + Z轴 + X轴） | ✅ 已实现 |
| `gp_Ax3` | `rcmg_geometry::CoordinateSystem` | 完整坐标系（原点 + 三轴） | ✅ 已实现 |
| `gp_Ax2d` | - | 二维坐标系 | ⚠️ 需要添加 |

**OCCT 坐标系层次**：
```cpp
gp_Ax1  // 轴：位置 + 方向
gp_Ax2  // 右手坐标系：原点 + Z轴 + X轴（Y轴自动计算）
gp_Ax3  // 完整坐标系：原点 + Z轴 + X轴 + Y轴
```

**RCMG 实现**：
```rust
Axis              // 对应 gp_Ax1
CoordinateSystem  // 同时对应 gp_Ax2 和 gp_Ax3
```

---

## 3. 变换

| OCCT | RCMG | 说明 | 状态 |
|------|------|------|------|
| `gp_Trsf` | `rcmg_core::Mat4<T>` | 刚体变换（平移 + 旋转） | ✅ 已实现 |
| `gp_GTrsf` | `rcmg_core::Mat4<T>` | 通用变换（含缩放、剪切） | ✅ 已实现 |
| `gp_Quaternion` | `rcmg_core::Quat<T>` | 四元数旋转 | ✅ 已实现 |

**设计差异**：
- OCCT 区分 `gp_Trsf`（刚体）和 `gp_GTrsf`（通用）
- RCMG 使用统一的 `Mat4<T>`，通过 API 区分用途：
  - `Mat4::from_translation()` - 平移
  - `Mat4::from_rotation()` - 旋转
  - `Mat4::from_scale()` - 缩放
  - `CoordinateSystem` - CAD 专用刚体变换

---

## 4. 基础几何图元（曲线）

| OCCT | RCMG | 说明 | 状态 |
|------|------|------|------|
| `gp_Lin` | `rcmg_geometry::Line3` | 三维直线 | ✅ 已实现 |
| `gp_Lin2d` | - | 二维直线 | ⚠️ 需要添加 |
| `gp_Circ` | `rcmg_geometry::Circle3` | 三维圆 | ✅ 已实现 |
| `gp_Circ2d` | - | 二维圆 | ⚠️ 需要添加 |
| `gp_Elips` | `rcmg_curve::EllipseArc` | 椭圆 | ✅ 已实现 |
| `gp_Elips2d` | - | 二维椭圆 | ⚠️ 需要添加 |
| `gp_Hypr` | - | 双曲线 | ❌ 未实现 |
| `gp_Hypr2d` | - | 二维双曲线 | ❌ 未实现 |
| `gp_Parab` | - | 抛物线 | ❌ 未实现 |
| `gp_Parab2d` | - | 二维抛物线 | ❌ 未实现 |

---

## 5. 基础几何图元（曲面和实体）

| OCCT | RCMG | 说明 | 状态 |
|------|------|------|------|
| `gp_Pln` | `rcmg_geometry::Plane` | 平面（点法式） | ✅ 已实现 |
| `gp_Pln` | `rcmg_geometry::Plane3` | 平面（方程式） | ✅ 已实现 |
| `gp_Cylinder` | - | 圆柱面 | ❌ 未实现 |
| `gp_Cone` | - | 圆锥面 | ❌ 未实现 |
| `gp_Sphere` | - | 球面 | ❌ 未实现 |
| `gp_Torus` | - | 圆环面 | ❌ 未实现 |
| `Bnd_Box` | `rcmg_geometry::AABB` | 轴对齐包围盒 | ✅ 已实现 |
| `Bnd_OBB` | - | 有向包围盒 | ❌ 未实现 |

**注意**：OCCT 的 `Bnd_Box` 在 `Bnd` 包中，不在 `gp` 包。但它是基础几何类型。

### 实体几何图元（需要添加）

| 类型 | OCCT | RCMG | 状态 |
|------|------|------|------|
| 长方体 | `BRepPrimAPI_MakeBox` | - | ❌ 需要添加 Box |
| 球体 | `BRepPrimAPI_MakeSphere` | - | ❌ 需要添加 Sphere |
| 圆柱体 | `BRepPrimAPI_MakeCylinder` | - | ❌ 需要添加 Cylinder |
| 圆锥体 | `BRepPrimAPI_MakeCone` | - | ❌ 需要添加 Cone |
| 圆环体 | `BRepPrimAPI_MakeTorus` | - | ❌ 需要添加 Torus |

**发现的问题**：
- `rcmg_collision::Box` 存在，但在碰撞检测模块
- `rcmg_bim::BoundingBox` 和 `rcmg_autonomous::BoundingBox3D` 重复定义
- **应该在 rcmg-geometry 统一定义基础几何图元**

---

## 6. 其他工具类型

| OCCT | RCMG | 说明 | 状态 |
|------|------|------|------|
| `gp_Mat` | `rcmg_core::Mat3<T>` | 3×3 矩阵 | ✅ 已实现 |
| `gp_Mat2d` | `rcmg_core::Mat2<T>` | 2×2 矩阵 | ✅ 已实现 |
| `Bnd_Box` | `rcmg_geometry::AABB` | 轴对齐包围盒 | ✅ 已实现 |

---

## 7. RCMG 特有类型（OCCT 没有）

| RCMG | 说明 | 用途 |
|------|------|------|
| `XYA<T>` | 二维向量（16 字节对齐） | SIMD 优化 |
| `XYZA<T>` | 三维向量（16 字节对齐） | SIMD 优化 |
| `XYZW<T>` | 四维向量 | 齐次坐标、颜色 |
| `Mat4Simd` | SIMD 优化的 4×4 矩阵 | 高性能图形渲染 |
| `Ray` | 射线（起点 + 方向） | 光线追踪、碰撞检测 |

---

## 8. 模块对应关系

| OCCT 包 | RCMG 模块 | 说明 |
|---------|-----------|------|
| `gp` | `rcmg-core` + `rcmg-geometry` | 基础几何类型 |
| `Geom` | `rcmg-curve` + `rcmg-surface` | 参数化曲线曲面 |
| `BRep` | `rcmg-topo` | 边界表示拓扑 |
| `TopAbs` | `rcmg-topo` | 拓扑枚举类型 |
| `TopoDS` | `rcmg-topo` | 拓扑数据结构 |
| `BRepAlgo` | `rcmg-algo` | 布尔运算 |
| `BRepFilletAPI` | `rcmg-cad::fillet` | 圆角倒角 |
| `BRepOffsetAPI` | `rcmg-algo::offset` | 偏移算法 |

---

## 9. 关键设计差异

### 9.1 类型系统（重要！）

**OCCT 的正确设计**:
```cpp
gp_XYZ xyz(1.0, 2.0, 3.0);        // 底层坐标数据（无语义）
gp_Pnt p(1.0, 2.0, 3.0);          // 点（表示位置）
gp_Vec v(1.0, 2.0, 3.0);          // 向量（表示位移、速度、力）
gp_Dir d(1.0, 0.0, 0.0);          // 单位方向（自动归一化）

// 类型安全的运算：
gp_Pnt p1(0, 0, 0), p2(1, 1, 1);
gp_Vec v = p2.XYZ() - p1.XYZ();   // 两点相减 → 向量
gp_Pnt p3 = p1.Translated(v);     // 点 + 向量 → 点
// gp_Pnt p4 = p1 + p2;           // ❌ 编译错误！两点不能相加
```

**RCMG 当前的问题**:
```rust
// ❌ XYZ 混用于点和向量，语义不清晰
let p1 = XYZ::new(1.0, 2.0, 3.0);  // 是点还是向量？不知道！
let p2 = XYZ::new(4.0, 5.0, 6.0);
let v = p2 - p1;                    // 可以编译，但语义不明确
let p3 = p1 + p2;                   // ❌ 可以编译，但数学上错误！
                                    // 两个位置相加没有意义
```

**应该如何设计**:
```rust
// ✅ 类型系统区分语义
let p1 = Point3::new(1.0, 2.0, 3.0);   // 点（位置）
let p2 = Point3::new(4.0, 5.0, 6.0);
let v: Vec3 = p2 - p1;                  // 两点相减 → 向量
let p3 = p1 + v;                        // 点 + 向量 → 点
// let p4 = p1 + p2;                    // ❌ 编译错误！类型系统阻止

let dir = Direction3::from_vec(v);     // 向量 → 单位方向
```

**为什么这很重要**：
1. **数学正确性** - 两个位置相加没有物理意义
2. **类型安全** - 编译期捕获错误，而非运行时
3. **代码可读性** - 一眼看出是点还是向量
4. **API 一致性** - 与 OCCT、glm、Eigen 等库保持一致

### 9.2 泛型支持

**OCCT**: 固定使用 `double`（64 位浮点）

**RCMG**: 支持泛型 `T`
```rust
XYZ<f32>   // 32 位浮点（游戏、实时渲染）
XYZ<f64>   // 64 位浮点（CAD、科学计算）
XYZ<i32>   // 32 位整数（体素、网格索引）
```

### 9.3 内存布局

**OCCT**: 
- 不保证 ABI 稳定性
- 内存布局可能因版本变化

**RCMG**:
- `#[repr(C)]` 保证 ABI 稳定
- 支持 FFI 互操作
- 提供对齐版本（SIMD 优化）

### 9.4 变换系统

**OCCT**:
```cpp
gp_Trsf trsf;
trsf.SetTranslation(gp_Vec(10, 0, 0));
trsf.SetRotation(gp_Ax1(gp_Pnt(0,0,0), gp_Dir(0,0,1)), M_PI/2);
gp_Pnt p2 = p.Transformed(trsf);
```

**RCMG**:
```rust
let cs = CoordinateSystem::identity()
    .translated(XYZ::new(10.0, 0.0, 0.0))
    .rotated_z(PI / 2.0);
let p2 = cs.transform_point(p);
```

---

## 10. 缺失功能清单

### P0 - 高优先级（CAD 必需）

#### 类型语义问题（最高优先级）
- [ ] **Vec3 / Vec2** - 向量类型（区别于点）
  - 当前 XYZ 混用于点和向量，语义不清晰
  - 需要类型系统区分：Point + Vec = Point，Point + Point = 错误
  - 参考 OCCT 的 gp_Vec / gp_Pnt 设计

#### 基础几何图元
- [ ] **Box** - 长方体（有向包围盒）
  - 当前 AABB 只支持轴对齐
  - rcmg_collision::Box 应该移到 rcmg-geometry
- [ ] **Sphere** - 球面/球体
- [ ] **Cylinder** - 圆柱面/圆柱体
- [ ] **Cone** - 圆锥面/圆锥体
- [ ] **Torus** - 圆环面/圆环体
- [ ] **OBB** - 有向包围盒（Oriented Bounding Box）

#### 圆锥曲线
- [ ] **Hyperbola** - 双曲线（gp_Hypr）
- [ ] **Parabola** - 抛物线（gp_Parab）

### P1 - 中优先级（2D CAD）

- [ ] `Point2` - 二维点（gp_Pnt2d）
- [ ] `Vec2` - 二维向量（gp_Vec2d）
- [ ] `Line2` - 二维直线（gp_Lin2d）
- [ ] `Circle2` - 二维圆（gp_Circ2d）
- [ ] `Ellipse2` - 二维椭圆（gp_Elips2d）
- [ ] `Ax2d` - 二维坐标系（gp_Ax2d）

### P2 - 低优先级（特殊用途）

- [ ] `Hyperbola2` - 二维双曲线（gp_Hypr2d）
- [ ] `Parabola2` - 二维抛物线（gp_Parab2d）

---

## 11. 重复定义问题（需要清理）

### BoundingBox 重复
- `rcmg_geometry::AABB` ✅ 应该是唯一定义
- `rcmg_bim::BoundingBox` 🔴 重复
- `rcmg_autonomous::BoundingBox3D` 🔴 重复

### Box 重复
- `rcmg_collision::Box` 🔴 应该移到 rcmg-geometry
- 需要添加统一的 Box 类型（有向包围盒）

### Point 重复
- `rcmg_geometry::Point3` ✅ 应该是唯一定义
- `rcmg_autonomous::Point3D` 🔴 重复（如果存在）

**建议**: 统一使用 rcmg-geometry 的定义，删除其他模块的重复实现

---

## 12. RCMG 优势

### 相比 OCCT gp 的改进

1. **泛型支持** - 一套代码支持 f32/f64/i32
2. **零依赖** - 核心库无外部依赖
3. **SIMD 优化** - 提供对齐版本（XYA, XYZA, Mat4Simd）
4. **ABI 稳定** - `#[repr(C)]` 保证 FFI 兼容
5. **现代 API** - 链式调用、类型安全
6. **no_std 支持** - 可用于嵌入式系统
7. **更好的错误处理** - Result 而非异常

### 示例对比

**OCCT** (C++):
```cpp
gp_Pnt p1(0, 0, 0);
gp_Pnt p2(1, 1, 1);
Standard_Real dist = p1.Distance(p2);  // 可能抛出异常
```

**RCMG** (Rust):
```rust
let p1 = Point3::new(0.0, 0.0, 0.0);
let p2 = Point3::new(1.0, 1.0, 1.0);
let dist = p1.distance_to(&p2);  // 类型安全，无异常
```

---

## 12. 使用建议

### 从 OCCT 迁移到 RCMG

| 场景 | OCCT | RCMG |
|------|------|------|
| 基础向量运算 | `gp_Vec` | `XYZ<f32>` 或 `XYZ<f64>` |
| CAD 坐标系 | `gp_Ax2` | `CoordinateSystem` |
| 刚体变换 | `gp_Trsf` | `CoordinateSystem` |
| 通用变换 | `gp_GTrsf` | `Mat4<T>` |
| 平面 | `gp_Pln` | `Plane<T>` |
| 包围盒 | `Bnd_Box` | `AABB<T>` |

### 性能优化建议

1. **游戏/实时渲染** - 使用 `f32` + SIMD 版本
   ```rust
   use rcmg_core::{XYZA, Mat4Simd};
   ```

2. **CAD/科学计算** - 使用 `f64` 高精度
   ```rust
   use rcmg_core::XYZ;
   let v = XYZ::<f64>::new(1.0, 2.0, 3.0);
   ```

3. **嵌入式系统** - 使用 `no_std` + 整数类型
   ```rust
   #![no_std]
   use rcmg_core::XYZ;
   let v = XYZ::<i32>::new(1, 2, 3);
   ```

---

## 13. 参考资料

- [OCCT gp 包文档](https://dev.opencascade.org/doc/refman/html/package_gp.html)
- [RCMG Core 文档](../crates/rcmg-core/README.md)
- [RCMG Geometry 文档](../crates/rcmg-geometry/README.md)

---

**总结**: RCMG 已经实现了 OCCT gp 包的大部分核心功能，并在泛型、性能、安全性方面有所改进。主要缺失的是二次曲面（圆柱、圆锥、球、环）和二维几何类型。
