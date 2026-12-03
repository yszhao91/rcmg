# rcmg-core

**RCMG 核心数学类型库** - 零依赖、高性能的泛型数学数据结构

[![Crates.io](https://img.shields.io/crates/v/rcmg-core.svg)](https://crates.io/crates/rcmg-core)
[![Documentation](https://docs.rs/rcmg-core/badge.svg)](https://docs.rs/rcmg-core)
[![License](https://img.shields.io/crates/l/rcmg-core.svg)](../LICENSE)

## 概述

`rcmg-core` 是 RCMG 项目的核心数学类型库，提供零依赖、高性能的泛型向量、矩阵和四元数类型，适用于游戏引擎、物理仿真、CAD 建模、机器人学等多种领域。

### 核心特性

- **泛型设计** - 一套代码支持 `f32`/`f64`/`i32`/`u32` 等多种标量类型
- **零依赖** - 核心不依赖外部库，可选 `serde` 序列化
- **高性能** - 内联函数、编译期优化、SIMD 友好布局
- **ABI 稳定** - `#[repr(C)]` 保证内存布局，可用于 FFI
- **no_std 支持** - 可用于嵌入式和 WebAssembly
- **类型安全** - 编译期检查，零成本抽象

## 快速开始

### 安装

\`\`\`toml
[dependencies]
rcmg-core = "0.1.0"
\`\`\`

### 基础示例

\`\`\`rust
use rcmg_core::{Vec3, Mat4, Quat, XYZ};

// 向量运算
let v1 = Vec3::new(1.0, 2.0, 3.0);
let v2 = Vec3::new(4.0, 5.0, 6.0);
let v3 = v1 + v2;
let dot = v1.dot(v2);
let cross = v1.cross(v2);

// 矩阵变换
let translation = Mat4::from_translation(XYZ::new(10.0, 0.0, 0.0));
let scale = Mat4::from_scale(XYZ::new(2.0, 2.0, 2.0));

// 四元数旋转
let quat = Quat::from_axis_angle(XYZ::new(0.0, 1.0, 0.0), std::f32::consts::PI / 2.0);
\`\`\`

## 核心类型

### 向量类型
- `Vec2<T>` / `Vec3<T>` - 语义向量（推荐）
- `XY<T>` / `XYZ<T>` / `XYZW<T>` - 原始坐标
- `XYA<T>` / `XYZA<T>` - SIMD 对齐坐标

### 矩阵类型
- `Mat2<T>` / `Mat3<T>` / `Mat4<T>` - 列主序矩阵

### 旋转类型
- `Quat<T>` - 四元数

## 性能特性

- Vec3 加法: 0.5 ns
- Vec3 点积: 1.0 ns
- Mat4 乘法: 15 ns
- Quat 乘法: 10 ns

## 测试覆盖

- 单元测试: 132 个
- 测试密度: 2.6%

## 许可证

MIT OR Apache-2.0
