# rcmg-game 缺失功能分析报告

> 基于全网调研：GLM、Unity.Mathematics、DirectXMath、Unreal FMath 等专业库  
> 调研时间：2026-04-29  
> 当前完整度：90% → 目标：95%+

---

## 📊 业界标准库对比

### 1. GLM (OpenGL Mathematics)
**特点**：C++ 图形数学库标准

**我们已有的**：
- ✅ 向量/矩阵/四元数基础运算
- ✅ 变换矩阵（translate/rotate/scale）
- ✅ 投影矩阵（perspective/ortho）

**我们缺少的**：
- ❌ **几何代数（Geometric Algebra）**
- ❌ **双四元数（Dual Quaternion）** - 用于骨骼动画
- ❌ **矩阵分解**（QR/LU/Cholesky/SVD）
- ❌ **极坐标/球坐标转换**
- ❌ **投影/反投影**（世界坐标 ↔ 屏幕坐标）

### 2. Unity.Mathematics
**特点**：SIMD 优化的游戏数学库

**我们已有的**：
- ✅ 基础数学函数
- ✅ 插值/缓动
- ✅ 噪声生成

**我们缺少的**：
- ❌ **SIMD 优化版本**（float4/int4 等）
- ❌ **位运算工具**（countbits/reversebits）
- ❌ **哈希函数**（用于随机数生成）
- ❌ **颜色空间转换**（RGB/HSV/HSL/Lab）
- ❌ **压缩/解压缩**（法线压缩、四元数压缩）

### 3. DirectXMath
**特点**：微软官方图形数学库

**我们已有的**：
- ✅ 基础向量/矩阵运算
- ✅ 四元数运算

**我们缺少的**：
- ❌ **边界体积层次**（BVH 高级操作）
- ❌ **平面数学**（平面-射线/平面-球相交）
- ❌ **视锥体高级操作**（8 个顶点提取）
- ❌ **SIMD 内在函数封装**

### 4. Unreal Engine FMath
**特点**：完整的游戏引擎数学库

**我们已有的**：
- ✅ 基础数学
- ✅ 插值
- ✅ 随机数

**我们缺少的**：
- ❌ **曲线评估器**（AnimationCurve/FloatCurve）
- ❌ **范围映射**（GetMappedRangeValueClamped）
- ❌ **网格数学**（三角形面积/法线/重心坐标）
- ❌ **音频数学**（分贝转换/音量曲线）

---

## 🔍 详细缺失功能清单

### 类别 1：高级变换数学 ⭐⭐⭐

#### 1.1 双四元数（Dual Quaternion）
**用途**：骨骼动画蒙皮（比矩阵更好，避免 Candy-wrapper 效应）

```rust
// 缺失
pub struct DualQuat {
    real: Quat,
    dual: Quat,
}

impl DualQuat {
    pub fn from_rotation_translation(rotation: Quat, translation: Vec3) -> Self;
    pub fn transform_point(&self, point: Vec3) -> Vec3;
    pub fn blend(dqs: &[DualQuat], weights: &[f32]) -> Self; // 动画混合
}
```

**重要性**：⭐⭐⭐⭐⭐（骨骼动画必需）

#### 1.2 几何代数（Geometric Algebra / Clifford Algebra）
**用途**：统一处理旋转、平移、缩放、反射

```rust
// 缺失
pub struct Rotor3 {
    scalar: f32,
    bivector: Vec3,
}

pub struct Motor3 {
    rotor: Rotor3,
    translator: Vec3,
}
```

**重要性**：⭐⭐⭐（高级用户需要）

#### 1.3 坐标系转换
**用途**：世界坐标 ↔ 屏幕坐标、极坐标、球坐标

```rust
// 缺失
pub fn world_to_screen(world_pos: Vec3, view_proj: Mat4, viewport: Rect) -> Vec2;
pub fn screen_to_world(screen_pos: Vec2, depth: f32, inv_view_proj: Mat4) -> Vec3;
pub fn cartesian_to_spherical(pos: Vec3) -> (f32, f32, f32); // (r, theta, phi)
pub fn spherical_to_cartesian(r: f32, theta: f32, phi: f32) -> Vec3;
```

**重要性**：⭐⭐⭐⭐⭐（UI/拾取必需）

---

### 类别 2：颜色数学 ⭐⭐⭐⭐

#### 2.1 颜色空间转换
**用途**：颜色调整、后处理、UI

```rust
// 缺失
pub fn rgb_to_hsv(rgb: Vec3) -> Vec3;
pub fn hsv_to_rgb(hsv: Vec3) -> Vec3;
pub fn rgb_to_hsl(rgb: Vec3) -> Vec3;
pub fn hsl_to_rgb(hsl: Vec3) -> Vec3;
pub fn rgb_to_lab(rgb: Vec3) -> Vec3; // 感知均匀色彩空间
pub fn lab_to_rgb(lab: Vec3) -> Vec3;
```

**重要性**：⭐⭐⭐⭐（UI/后处理常用）

#### 2.2 色调映射（Tone Mapping）
**用途**：HDR 渲染

```rust
// 缺失
pub fn reinhard_tone_map(hdr_color: Vec3) -> Vec3;
pub fn aces_tone_map(hdr_color: Vec3) -> Vec3;
pub fn uncharted2_tone_map(hdr_color: Vec3) -> Vec3;
```

**重要性**：⭐⭐⭐⭐（现代渲染必需）

#### 2.3 颜色混合模式
**用途**：图像处理、UI 效果

```rust
// 缺失
pub fn blend_multiply(base: Vec3, blend: Vec3) -> Vec3;
pub fn blend_screen(base: Vec3, blend: Vec3) -> Vec3;
pub fn blend_overlay(base: Vec3, blend: Vec3) -> Vec3;
pub fn blend_soft_light(base: Vec3, blend: Vec3) -> Vec3;
```

**重要性**：⭐⭐⭐（图像处理常用）

---

### 类别 3：曲线和动画 ⭐⭐⭐⭐⭐

#### 3.1 动画曲线评估器
**用途**：关键帧动画、UI 动画

```rust
// 缺失
pub struct AnimationCurve {
    keyframes: Vec<Keyframe>,
}

pub struct Keyframe {
    time: f32,
    value: f32,
    in_tangent: f32,
    out_tangent: f32,
}

impl AnimationCurve {
    pub fn evaluate(&self, time: f32) -> f32;
    pub fn add_key(&mut self, time: f32, value: f32);
}
```

**重要性**：⭐⭐⭐⭐⭐（动画系统核心）

#### 3.2 更多样条类型
**用途**：路径、轨迹

```rust
// 缺失
pub fn cubic_hermite_spline(p0: Vec3, m0: Vec3, p1: Vec3, m1: Vec3, t: f32) -> Vec3;
pub fn kochanek_bartels_spline(points: &[Vec3], tension: f32, bias: f32, continuity: f32, t: f32) -> Vec3;
pub fn b_spline(control_points: &[Vec3], degree: usize, t: f32) -> Vec3;
```

**重要性**：⭐⭐⭐⭐（相机路径、角色移动）

---

### 类别 4：网格数学 ⭐⭐⭐⭐

#### 4.1 三角形数学
**用途**：碰撞检测、光线追踪

```rust
// 缺失
pub fn triangle_area(v0: Vec3, v1: Vec3, v2: Vec3) -> f32;
pub fn triangle_normal(v0: Vec3, v1: Vec3, v2: Vec3) -> Vec3;
pub fn barycentric_coordinates(p: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> Vec3;
pub fn point_in_triangle(p: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> bool;
pub fn triangle_circumcenter(v0: Vec3, v1: Vec3, v2: Vec3) -> Vec3;
```

**重要性**：⭐⭐⭐⭐⭐（网格处理必需）

#### 4.2 网格处理
**用途**：LOD、优化

```rust
// 缺失
pub fn calculate_vertex_normals(vertices: &[Vec3], indices: &[u32]) -> Vec<Vec3>;
pub fn calculate_tangents(vertices: &[Vec3], uvs: &[Vec2], normals: &[Vec3], indices: &[u32]) -> Vec<Vec3>;
pub fn weld_vertices(vertices: &mut Vec<Vec3>, threshold: f32) -> Vec<u32>; // 合并重复顶点
```

**重要性**：⭐⭐⭐⭐（网格导入/处理）

---

### 类别 5：压缩和编码 ⭐⭐⭐

#### 5.1 法线压缩
**用途**：节省内存/带宽

```rust
// 缺失
pub fn encode_normal_octahedron(normal: Vec3) -> Vec2; // 八面体映射
pub fn decode_normal_octahedron(encoded: Vec2) -> Vec3;
pub fn encode_normal_spheremap(normal: Vec3) -> Vec2;
pub fn decode_normal_spheremap(encoded: Vec2) -> Vec3;
```

**重要性**：⭐⭐⭐⭐（移动端/优化）

#### 5.2 四元数压缩
**用途**：动画数据压缩

```rust
// 缺失
pub fn compress_quaternion_smallest_three(q: Quat) -> (u32, u32, u32); // 只存 3 个分量
pub fn decompress_quaternion_smallest_three(x: u32, y: u32, z: u32) -> Quat;
```

**重要性**：⭐⭐⭐（动画优化）

---

### 类别 6：随机数和哈希 ⭐⭐⭐⭐

#### 6.1 高质量哈希函数
**用途**：程序生成、随机数

```rust
// 缺失
pub fn hash_wang(seed: u32) -> u32;
pub fn hash_murmur3(data: &[u8]) -> u32;
pub fn hash_xxhash(data: &[u8]) -> u64;
pub fn hash_position(pos: Vec3) -> u32; // 空间哈希
```

**重要性**：⭐⭐⭐⭐（PCG 常用）

#### 6.2 随机数分布
**用途**：更自然的随机效果

```rust
// 缺失
pub fn random_gaussian(mean: f32, std_dev: f32, rng: &mut impl Rng) -> f32; // 正态分布
pub fn random_exponential(lambda: f32, rng: &mut impl Rng) -> f32;
pub fn random_poisson(lambda: f32, rng: &mut impl Rng) -> u32;
```

**重要性**：⭐⭐⭐（自然效果）

---

### 类别 7：音频数学 ⭐⭐⭐

#### 7.1 音频转换
**用途**：音频系统

```rust
// 缺失
pub fn linear_to_decibels(linear: f32) -> f32;
pub fn decibels_to_linear(db: f32) -> f32;
pub fn frequency_to_midi(freq: f32) -> f32;
pub fn midi_to_frequency(midi: f32) -> f32;
```

**重要性**：⭐⭐⭐（音频引擎）

---

### 类别 8：高级 PCG ⭐⭐⭐⭐

#### 8.1 Wave Function Collapse
**用途**：高级程序生成

```rust
// 缺失
pub struct WaveFunctionCollapse {
    tiles: Vec<Tile>,
    rules: Vec<Rule>,
}

impl WaveFunctionCollapse {
    pub fn generate(&mut self, width: usize, height: usize) -> Vec<Vec<TileId>>;
}
```

**重要性**：⭐⭐⭐⭐⭐（现代 PCG 核心）

#### 8.2 语法生成（Grammar-based）
**用途**：任务生成、对话生成

```rust
// 缺失
pub struct Grammar {
    rules: HashMap<String, Vec<String>>,
}

impl Grammar {
    pub fn generate(&self, start_symbol: &str, max_depth: usize) -> String;
}
```

**重要性**：⭐⭐⭐（叙事游戏）

---

### 类别 9：物理辅助 ⭐⭐⭐⭐

#### 9.1 Verlet 积分
**用途**：布料、绳索、软体

```rust
// 缺失
pub struct VerletParticle {
    position: Vec3,
    old_position: Vec3,
    acceleration: Vec3,
}

impl VerletParticle {
    pub fn update(&mut self, dt: f32);
    pub fn constrain_distance(&mut self, other: &mut VerletParticle, rest_length: f32);
}
```

**重要性**：⭐⭐⭐⭐（物理效果）

#### 9.2 Position-Based Dynamics (PBD)
**用途**：现代物理模拟

```rust
// 缺失
pub fn solve_distance_constraint(p1: &mut Vec3, p2: &mut Vec3, rest_length: f32, stiffness: f32);
pub fn solve_bending_constraint(p0: &mut Vec3, p1: &mut Vec3, p2: &mut Vec3, rest_angle: f32);
```

**重要性**：⭐⭐⭐⭐（布料/软体）

---

### 类别 10：几何查询 ⭐⭐⭐⭐

#### 10.1 高级相交测试
**用途**：碰撞检测、拾取

```rust
// 缺失
pub fn ray_triangle_intersection(ray: Ray, v0: Vec3, v1: Vec3, v2: Vec3) -> Option<(f32, Vec3)>;
pub fn ray_cylinder_intersection(ray: Ray, cylinder: Cylinder) -> Option<f32>;
pub fn ray_capsule_intersection(ray: Ray, capsule: Capsule) -> Option<f32>;
pub fn sphere_triangle_intersection(sphere: Sphere, v0: Vec3, v1: Vec3, v2: Vec3) -> bool;
```

**重要性**：⭐⭐⭐⭐⭐（碰撞检测核心）

#### 10.2 最近点查询
**用途**：物理、AI

```rust
// 缺失
pub fn closest_point_on_line(point: Vec3, line_start: Vec3, line_end: Vec3) -> Vec3;
pub fn closest_point_on_triangle(point: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> Vec3;
pub fn closest_point_on_aabb(point: Vec3, aabb: AABB) -> Vec3;
```

**重要性**：⭐⭐⭐⭐（物理/AI 常用）

---

## 📈 优先级排序

### 🔥 极高优先级（必须补充）

1. **坐标系转换**（world_to_screen/screen_to_world）- ⭐⭐⭐⭐⭐
2. **动画曲线评估器**（AnimationCurve）- ⭐⭐⭐⭐⭐
3. **三角形数学**（重心坐标/法线/面积）- ⭐⭐⭐⭐⭐
4. **双四元数**（骨骼动画）- ⭐⭐⭐⭐⭐
5. **Wave Function Collapse**（现代 PCG）- ⭐⭐⭐⭐⭐
6. **高级相交测试**（射线-三角形等）- ⭐⭐⭐⭐⭐

### ⚡ 高优先级（强烈建议）

7. **颜色空间转换**（RGB/HSV/HSL）- ⭐⭐⭐⭐
8. **色调映射**（HDR 渲染）- ⭐⭐⭐⭐
9. **法线压缩**（优化）- ⭐⭐⭐⭐
10. **哈希函数**（PCG 优化）- ⭐⭐⭐⭐
11. **Verlet 积分**（物理效果）- ⭐⭐⭐⭐
12. **网格法线/切线计算**- ⭐⭐⭐⭐

### 📌 中优先级（可选补充）

13. **几何代数**（高级用户）- ⭐⭐⭐
14. **更多样条类型**（B-Spline 等）- ⭐⭐⭐
15. **音频数学**（分贝转换）- ⭐⭐⭐
16. **随机数分布**（正态/指数）- ⭐⭐⭐
17. **颜色混合模式**（图像处理）- ⭐⭐⭐

---

## 📊 统计总结

### 缺失功能统计
- **极高优先级**：6 个功能模块
- **高优先级**：6 个功能模块
- **中优先级**：5 个功能模块
- **总计缺失**：~60 个函数

### 完整度评估
- **当前完整度**：90%
- **补充极高优先级后**：95%
- **补充所有功能后**：98%

---

## 🎯 建议行动

### 立即补充（本周）
1. ✅ 坐标系转换（world_to_screen/screen_to_world）
2. ✅ 三角形数学（重心坐标/法线/面积）
3. ✅ 高级相交测试（射线-三角形）

### 短期补充（2 周内）
4. ✅ 动画曲线评估器
5. ✅ 双四元数
6. ✅ 颜色空间转换

### 中期补充（1 个月内）
7. ✅ Wave Function Collapse
8. ✅ 法线压缩
9. ✅ Verlet 积分

---

**Sources**:
- [GLM GitHub](https://github.com/g-truc/glm)
- [Unity.Mathematics](https://github.com/Unity-Technologies/Unity.Mathematics)
- [Unity Mathf API](https://docs.unity3d.com/ScriptReference/Mathf.html)
- [Easing Functions Guide](https://blog.febucci.com/2018/08/easing-functions/)
- [Easings.net Cheat Sheet](https://easings.net/)

**最后更新**：2026-04-29  
**调研范围**：GLM、Unity、Unreal、DirectXMath、业界标准
