# rcmg-simd 模块规格

> 层级：L0 - 平台抽象层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
跨平台 SIMD 指令抽象层，为上层提供统一的向量化计算接口。

### 要实现的功能

#### 1. SIMD 类型定义
```rust
// src/types.rs
pub struct f32x4([f32; 4]);
pub struct f32x8([f32; 8]);
pub struct i32x4([i32; 4]);
pub struct u32x4([u32; 4]);
```

#### 2. 基础运算
```rust
// src/ops.rs
impl f32x4 {
    pub fn add(self, rhs: Self) -> Self;
    pub fn sub(self, rhs: Self) -> Self;
    pub fn mul(self, rhs: Self) -> Self;
    pub fn div(self, rhs: Self) -> Self;
    pub fn sqrt(self) -> Self;
    pub fn min(self, rhs: Self) -> Self;
    pub fn max(self, rhs: Self) -> Self;
    pub fn abs(self) -> Self;
}
```

#### 3. 向量运算
```rust
// src/vector.rs
impl f32x4 {
    pub fn dot(self, rhs: Self) -> f32;
    pub fn length(self) -> f32;
    pub fn normalize(self) -> Self;
    pub fn cross(self, rhs: Self) -> Self; // 仅 3D
}
```

#### 4. 加载/存储
```rust
// src/load_store.rs
impl f32x4 {
    pub fn load(ptr: *const f32) -> Self;
    pub fn store(self, ptr: *mut f32);
    pub fn load_unaligned(ptr: *const f32) -> Self;
    pub fn store_unaligned(self, ptr: *mut f32);
}
```

#### 5. 平台特化
```rust
// src/x86.rs (SSE/AVX)
#[cfg(target_arch = "x86_64")]
mod x86 {
    use core::arch::x86_64::*;
    // SSE2/SSE3/SSE4/AVX/AVX2 实现
}

// src/arm.rs (NEON)
#[cfg(target_arch = "aarch64")]
mod arm {
    use core::arch::aarch64::*;
    // NEON 实现
}

// src/wasm.rs (WASM SIMD)
#[cfg(target_arch = "wasm32")]
mod wasm {
    use core::arch::wasm32::*;
    // WASM SIMD 实现
}

// src/scalar.rs (标量回退)
mod scalar {
    // 纯 Rust 实现，无 SIMD
}
```

### 拥有的能力

1. **跨平台统一接口**：一套 API 适配所有平台
2. **零成本抽象**：编译时选择最优实现
3. **自动回退**：不支持 SIMD 时自动使用标量实现
4. **类型安全**：编译期检查对齐和长度

### 边界

**做什么**：
- 提供 SIMD 类型和基础运算
- 平台检测和特性选择
- 内存对齐保证

**不做什么**：
- 不实现高级数学函数（由 rcmg-scalar 提供）
- 不实现矩阵运算（由 rcmg-core 提供）
- 不处理并行调度（由 rayon 提供）

**依赖**：
- 无外部依赖（仅 \`core\`）

**被依赖**：
- rcmg-core（向量/矩阵运算）
- rcmg-linalg（矩阵分解）

### 文件结构

```
rcmg-simd/
├── Cargo.toml
├── src/
│   ├── lib.rs              # 模块入口，平台选择
│   ├── types.rs            # SIMD 类型定义
│   ├── ops.rs              # 基础运算
│   ├── vector.rs           # 向量运算
│   ├── load_store.rs       # 加载/存储
│   ├── x86.rs              # x86/x64 实现
│   ├── arm.rs              # ARM/NEON 实现
│   ├── wasm.rs             # WASM SIMD 实现
│   └── scalar.rs           # 标量回退实现
├── tests/
│   ├── ops_test.rs         # 运算测试
│   └── cross_platform.rs   # 跨平台一致性测试
└── benches/
    └── simd_bench.rs       # 性能基准测试
```


