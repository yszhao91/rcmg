 RCMG Core - 核心数学类型库

 提供泛型数学值类型、公共归约和通用数据结构；依赖SIMD、traits和libm，支持游戏、物理、CAD等调用域。

 # 核心类型

 ## 语义向量类型（推荐使用）

 - [`Vec2<T>`] - 二维向量（位移、方向、速度）
 - [`Vec3<T>`] - 三维向量（位移、方向、速度）

 ## 公开坐标结构（规范数据）

 - [`XY<T>`] - 二维坐标（紧凑布局，大小依赖标量T）
 - [`XYZ<T>`] - 三维坐标（紧凑布局，大小依赖标量T）
 - [`XYZW<T>`] - 四维坐标（紧凑布局，大小依赖标量T）
 - [`XYA<T>`] - 二维坐标（显式对齐布局；实际大小依赖标量T）
 - [`XYZA<T>`] - 三维坐标（显式对齐布局；实际大小依赖标量T）

 ## 矩阵类型

 - [`Mat2<T>`] - 2×2 矩阵
 - [`Mat3<T>`] - 3×3 矩阵
 - [`Mat4<T>`] - 4×4 矩阵（列主序，与 OpenGL/Vulkan 兼容）

 ## 旋转类型

 - [`Quat<T>`] - 四元数（用于 3D 旋转）

 # 泛型支持

 所有类型都支持泛型标量类型 `T`，通过 trait 约束实现：

 - [`Scalar`] - 基础标量运算（加减乘除、比较、常量）
 - [`FloatScalar`] - 浮点数专用运算（平方根、三角函数）
 - [`SignedScalar`] - 有符号数专用运算（取反、绝对值）

 内置支持：`f32`, `f64`, `i32`, `u32`

 # 设计原则

 1. **泛型设计**：一套代码支持多种标量类型
 2. **依赖明确**：基础数值后端由SIMD/traits/libm组成，serde和bytemuck为可选集成
 3. **高性能**：内联函数、编译期优化、SIMD 友好布局
 4. **布局显式**：FFI/GPU须逐类型匹配T、repr和对齐；不能将f32的大小套到f64，也不凭repr承诺跨版本ABI
 5. **类型安全**：编译期检查，零成本抽象

 # 使用示例

 ## 基础向量运算

 ```
 use rcmg_core::Vec3;

 let v1 = Vec3::new(1.0, 2.0, 3.0);
 let v2 = Vec3::new(4.0, 5.0, 6.0);

 // 向量加法
 let v3 = v1 + v2;
 assert_eq!(v3, Vec3::new(5.0, 7.0, 9.0));

 // 点积
 let dot = v1.dot(v2);
 assert_eq!(dot, 32.0);

 // 叉积
 let cross = v1.cross(v2);
 assert_eq!(cross, Vec3::new(-3.0, 6.0, -3.0));

 // 归一化
 let normalized = v1.normalize();
 assert!((normalized.length() - 1.0_f32).abs() < 1e-6);
 ```

 ## 矩阵变换

 ```
 use rcmg_core::{Mat4, XYZ};

 // 创建平移矩阵
 let translation = Mat4::from_translation(XYZ::new(10.0, 0.0, 0.0));

 // 创建缩放矩阵
 let scale = Mat4::from_scale(XYZ::new(2.0, 2.0, 2.0));

 // 矩阵乘法
 let combined = translation * scale;
 ```

 ## 四元数旋转

 ```
 use rcmg_core::{Quat, XYZ};

 // 绕 Y 轴旋转 90 度
 let quat = Quat::from_axis_angle(XYZ::new(0.0, 1.0, 0.0), std::f32::consts::PI / 2.0);

 // 旋转向量
 let v = XYZ::new(1.0, 0.0, 0.0);
 let rotated = quat * v;
 ```

 ## 泛型类型

 ```
 use rcmg_core::Vec3;

 // f64 高精度
 let v_f64 = Vec3::<f64>::new(1.0, 2.0, 3.0);

 // i32 整数坐标
 let v_i32 = Vec3::<i32>::new(1, 2, 3);
 let sum = v_i32 + Vec3::new(4, 5, 6);
 assert_eq!(sum, Vec3::new(5, 7, 9));
 ```

 # Feature Flags

 - `serde` - 启用 Serde 序列化支持
 - `std` - 启用标准库支持（默认启用）

 # 性能

 - 所有基础运算都是内联的，零运行时开销
 - 对齐类型（XYA, XYZA）针对 SIMD 优化
 - 矩阵采用列主序，与 GPU 着色器兼容
