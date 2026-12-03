# rcmg-simd

SIMD 抽象层 - 提供跨平台的 SIMD 指令抽象，支持 SSE2/SSE4.1/AVX2/NEON 等指令集。

## 功能特性

- **跨平台抽象** - 统一的 API 支持 x86/x86_64/ARM 架构
- **零成本抽象** - 直接映射到硬件 SIMD 指令
- **自动回退** - 不支持 SIMD 的平台自动使用标量实现
- **类型安全** - 编译时类型检查，避免运行时错误
- **丰富的操作** - 算术、点积、平方根、融合乘加等
- **no_std 支持** - 可在嵌入式环境使用

## 快速开始

```rust
use rcmg_simd::F32x4;

// 创建 SIMD 向量
let a = F32x4::new(1.0, 2.0, 3.0, 4.0);
let b = F32x4::new(5.0, 6.0, 7.0, 8.0);

// 向量加法（4 个浮点数同时计算）
let sum = a + b; // [6.0, 8.0, 10.0, 12.0]

// 点积（高效的 SIMD 实现）
let dot = a.dot(b); // 1*5 + 2*6 + 3*7 + 4*8 = 70.0

// 融合乘加：a * b + c
let c = F32x4::splat(1.0);
let result = a.mul_add(b, c); // [6.0, 13.0, 22.0, 33.0]
```

## 核心 API

### F32x4 - 4 个 f32 的 SIMD 向量

```rust
use rcmg_simd::F32x4;

// 创建向量
let v1 = F32x4::new(1.0, 2.0, 3.0, 4.0);
let v2 = F32x4::splat(2.0); // [2.0, 2.0, 2.0, 2.0]

// 基本算术（逐元素）
let sum = v1 + v2;
let diff = v1 - v2;
let prod = v1 * v2;
let quot = v1 / v2;

// 点积
let dot_scalar = v1.dot(v2); // 返回 f32
let dot_vec = v1.dot_vec(v2); // 返回 F32x4（结果广播）

// 数学函数
let sqrt_v = v1.sqrt();
let rsqrt_v = v1.rsqrt(); // 快速平方根倒数

// 融合乘加
let fma = v1.mul_add(v2, v1); // v1 * v2 + v1

// 提取元素
let x = v1.extract(0); // 1.0
let y = v1.extract(1); // 2.0

// 转换为数组
let arr = v1.to_array(); // [1.0, 2.0, 3.0, 4.0]
```

### 数据重排操作

```rust
use rcmg_simd::F32x4;

let a = F32x4::new(1.0, 2.0, 3.0, 4.0);
let b = F32x4::new(5.0, 6.0, 7.0, 8.0);

// 交错低位：[a0, b0, a1, b1]
let lo = a.unpacklo(b); // [1.0, 5.0, 2.0, 6.0]

// 交错高位：[a2, b2, a3, b3]
let hi = a.unpackhi(b); // [3.0, 7.0, 4.0, 8.0]

// 移动低位到低位：[a0, a1, b0, b1]
let lh = a.movelh(b); // [1.0, 2.0, 5.0, 6.0]

// 移动高位到低位：[b2, b3, a2, a3]
let hl = a.movehl(b); // [7.0, 8.0, 3.0, 4.0]
```

## 使用示例

### 示例 1: 向量归一化（SIMD 加速）

```rust
use rcmg_simd::F32x4;

fn normalize_simd(x: f32, y: f32, z: f32) -> (f32, f32, f32) {
    let v = F32x4::new(x, y, z, 0.0);
    
    // 计算长度：sqrt(x² + y² + z²)
    let length_sq = v.dot(v);
    let length = length_sq.sqrt();
    
    // 归一化：v / length
    let length_vec = F32x4::splat(length);
    let normalized = v / length_vec;
    
    let arr = normalized.to_array();
    (arr[0], arr[1], arr[2])
}

let (nx, ny, nz) = normalize_simd(3.0, 4.0, 0.0);
assert!((nx * nx + ny * ny + nz * nz - 1.0).abs() < 1e-6);
```

### 示例 2: 矩阵-向量乘法

```rust
use rcmg_simd::F32x4;

// 4x4 矩阵乘以 4D 向量（SIMD 优化）
fn mat4_mul_vec4(mat: &[[f32; 4]; 4], vec: &[f32; 4]) -> [f32; 4] {
    let v = F32x4::new(vec[0], vec[1], vec[2], vec[3]);
    
    let row0 = F32x4::new(mat[0][0], mat[0][1], mat[0][2], mat[0][3]);
    let row1 = F32x4::new(mat[1][0], mat[1][1], mat[1][2], mat[1][3]);
    let row2 = F32x4::new(mat[2][0], mat[2][1], mat[2][2], mat[2][3]);
    let row3 = F32x4::new(mat[3][0], mat[3][1], mat[3][2], mat[3][3]);
    
    let result = F32x4::new(
        row0.dot(v),
        row1.dot(v),
        row2.dot(v),
        row3.dot(v),
    );
    
    result.to_array()
}
```

### 示例 3: 批量距离计算

```rust
use rcmg_simd::F32x4;

// 同时计算 4 个点到原点的距离
fn batch_distance_from_origin(points: &[[f32; 3]; 4]) -> [f32; 4] {
    // 加载 x 坐标
    let x = F32x4::new(points[0][0], points[1][0], points[2][0], points[3][0]);
    // 加载 y 坐标
    let y = F32x4::new(points[0][1], points[1][1], points[2][1], points[3][1]);
    // 加载 z 坐标
    let z = F32x4::new(points[0][2], points[1][2], points[2][2], points[3][2]);
    
    // 计算 x² + y² + z²
    let dist_sq = x * x + y * y + z * z;
    
    // 开方得到距离
    let dist = dist_sq.sqrt();
    
    dist.to_array()
}
```

### 示例 4: 融合乘加优化

```rust
use rcmg_simd::F32x4;

// 计算多项式：a*x² + b*x + c（使用融合乘加）
fn polynomial_simd(x: F32x4, a: f32, b: f32, c: f32) -> F32x4 {
    let a_vec = F32x4::splat(a);
    let b_vec = F32x4::splat(b);
    let c_vec = F32x4::splat(c);
    
    // x² * a + b*x + c
    let x_sq = x * x;
    let ax_sq = x_sq * a_vec;
    let bx = x * b_vec;
    
    ax_sq + bx + c_vec
}
```

## 性能特性

### 指令集支持

| 平台 | 指令集 | 状态 |
|------|--------|------|
| x86/x86_64 | SSE2 | ✅ 基础支持 |
| x86/x86_64 | SSE4.1 | ✅ 优化点积 |
| x86/x86_64 | AVX2 | 🔄 计划支持 |
| ARM | NEON | 🔄 计划支持 |
| 其他 | 标量回退 | ✅ 自动回退 |

### 性能提升

相比标量实现的理论加速比：

- **向量加法/减法/乘法/除法**: 4x
- **点积**: 4-8x（取决于指令集）
- **矩阵运算**: 3-4x
- **批量处理**: 接近线性加速

### 时间复杂度

所有操作均为 O(1)，单指令完成。

## 架构支持

### x86/x86_64

- **SSE2** (默认) - 基础 SIMD 操作
- **SSE4.1** (可选) - 优化的点积指令 `_mm_dp_ps`
- **AVX2** (计划) - 256-bit 向量

### ARM

- **NEON** (计划) - ARM SIMD 指令集

### 回退实现

不支持 SIMD 的平台自动使用数组实现，保证代码可移植性。

## 依赖关系

### 直接依赖
- 无外部依赖（仅使用 `core::arch`）

### 被依赖模块
- `rcmg-core` - 向量和矩阵类型使用 SIMD 加速
- `rcmg-geometry` - 几何计算使用 SIMD
- `rcmg-linalg` - 线性代数使用 SIMD
- `rcmg-collision` - 碰撞检测使用 SIMD

## 设计原则

1. **零成本抽象** - 直接映射到硬件指令，无运行时开销
2. **类型安全** - 编译时检查，避免 unsafe 泄漏
3. **可移植性** - 统一 API，自动适配不同平台
4. **渐进增强** - 基础功能在所有平台可用，高级功能按需启用

## 安全性

- 所有 `unsafe` 代码封装在安全接口内
- 平台特定代码通过 `cfg` 条件编译隔离
- 提供标量回退保证正确性

## 参考资料

- [Intel Intrinsics Guide](https://www.intel.com/content/www/us/en/docs/intrinsics-guide/) - x86 SIMD 指令参考
- [ARM NEON Intrinsics](https://developer.arm.com/architectures/instruction-sets/intrinsics/) - ARM SIMD 指令参考
- [Rust SIMD Performance Guide](https://rust-lang.github.io/packed_simd/) - Rust SIMD 性能指南
- [SIMD for C++ Developers](https://www.intel.com/content/www/us/en/developer/articles/technical/simd-for-c-developers.html) - SIMD 编程最佳实践
