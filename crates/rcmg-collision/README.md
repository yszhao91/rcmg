# rcmg-collision

高性能碰撞检测算法库，提供 GJK、EPA、SAT、CCD 等经典算法。

## 功能特性

- **GJK 算法**: Gilbert-Johnson-Keerthi 算法，检测凸形状相交
- **EPA 算法**: Expanding Polytope Algorithm，计算穿透深度和方向
- **SAT 算法**: Separating Axis Theorem，2D/3D 多边形碰撞检测
- **CCD 算法**: Continuous Collision Detection，连续碰撞检测，防止穿透
- **接触流形**: 生成接触点和接触法线
- **no_std 支持**: 可在嵌入式环境使用

## 快速开始

```rust
use rcmg_collision::{GJK, Sphere, Box};
use rcmg_core::XYZ;

// 创建两个形状
let sphere = Sphere {
    center: XYZ::new(0.0, 0.0, 0.0),
    radius: 1.0,
};

let box_shape = Box {
    center: XYZ::new(2.0, 0.0, 0.0),
    half_extents: XYZ::new(1.0, 1.0, 1.0),
};

// 检测碰撞
if GJK::intersects(&sphere, &box_shape) {
    println!("碰撞！");
}
```

## 核心 API

### GJK 算法

GJK（Gilbert-Johnson-Keerthi）算法用于检测两个凸形状是否相交。

```rust
use rcmg_collision::{GJK, SupportFunction, Sphere};
use rcmg_core::XYZ;

let sphere_a = Sphere {
    center: XYZ::new(0.0, 0.0, 0.0),
    radius: 1.0,
};

let sphere_b = Sphere {
    center: XYZ::new(1.5, 0.0, 0.0),
    radius: 1.0,
};

// 检测相交
let intersects = GJK::intersects(&sphere_a, &sphere_b);
assert!(intersects);
```

### EPA 算法

EPA（Expanding Polytope Algorithm）算法用于计算穿透深度和方向。

```rust
use rcmg_collision::{GJK, EPA, Sphere};
use rcmg_core::XYZ;

let sphere_a = Sphere {
    center: XYZ::new(0.0, 0.0, 0.0),
    radius: 1.0,
};

let sphere_b = Sphere {
    center: XYZ::new(0.5, 0.0, 0.0),
    radius: 1.0,
};

// 先用 GJK 检测碰撞
if GJK::intersects(&sphere_a, &sphere_b) {
    // 使用 EPA 计算穿透信息
    let penetration = EPA::penetration(&sphere_a, &sphere_b);
    println!("穿透深度: {}", penetration.depth);
    println!("穿透方向: {:?}", penetration.normal);
}
```

### SAT 算法

SAT（Separating Axis Theorem）算法用于多边形碰撞检测。

```rust
use rcmg_collision::{SAT, Rectangle};
use rcmg_core::XY;

let rect_a = Rectangle {
    center: XY::new(0.0, 0.0),
    half_extents: XY::new(1.0, 1.0),
};

let rect_b = Rectangle {
    center: XY::new(1.5, 0.0),
    half_extents: XY::new(1.0, 1.0),
};

// 检测碰撞
let result = SAT::test_rectangles(&rect_a, &rect_b);
if result.intersects {
    println!("碰撞！分离轴: {:?}", result.separation_axis);
}
```

### CCD 算法

CCD（Continuous Collision Detection）算法用于检测快速移动物体的碰撞。

```rust
use rcmg_collision::sphere_sphere_ccd;
use rcmg_core::XYZ;

// 球体 A 从 (0, 0, 0) 以速度 (10, 0, 0) 移动
let center_a = XYZ::new(0.0, 0.0, 0.0);
let velocity_a = XYZ::new(10.0, 0.0, 0.0);
let radius_a = 1.0;

// 球体 B 静止在 (5, 0, 0)
let center_b = XYZ::new(5.0, 0.0, 0.0);
let velocity_b = XYZ::new(0.0, 0.0, 0.0);
let radius_b = 1.0;

// 计算碰撞时间
let toi = sphere_sphere_ccd(
    center_a, velocity_a, radius_a,
    center_b, velocity_b, radius_b,
);

if toi.has_collision {
    println!("碰撞时间: {}", toi.toi); // 0.3 (30% 的时间步)
    println!("碰撞点: {:?}", toi.contact_point);
    println!("碰撞法线: {:?}", toi.contact_normal);
}
```

### 接触流形

接触流形用于生成碰撞的详细信息（接触点、法线、深度）。

```rust
use rcmg_collision::sphere_sphere_manifold;
use rcmg_core::XYZ;

let center_a = XYZ::new(0.0, 0.0, 0.0);
let radius_a = 1.0;

let center_b = XYZ::new(1.5, 0.0, 0.0);
let radius_b = 1.0;

let manifold = sphere_sphere_manifold(center_a, radius_a, center_b, radius_b);

if let Some(contact) = manifold.contacts.first() {
    println!("接触点: {:?}", contact.point);
    println!("接触法线: {:?}", contact.normal);
    println!("穿透深度: {}", contact.penetration);
}
```

## 支撑函数

所有凸形状都需要实现 `SupportFunction` trait：

```rust
use rcmg_collision::SupportFunction;
use rcmg_core::XYZ;

struct Capsule {
    start: XYZ<f32>,
    end: XYZ<f32>,
    radius: f32,
}

impl SupportFunction for Capsule {
    fn support(&self, direction: XYZ<f32>) -> XYZ<f32> {
        let normalized = direction.normalize();
        
        // 选择端点
        let point = if self.start.dot(direction) > self.end.dot(direction) {
            self.start
        } else {
            self.end
        };
        
        // 加上半径
        point + normalized * self.radius
    }
}
```

## 算法原理

### GJK 算法

GJK 算法通过构建 Minkowski 差集的单纯形来检测碰撞：

1. 初始化单纯形（1 个点）
2. 迭代添加支撑点
3. 检查单纯形是否包含原点
4. 如果包含原点，则碰撞；否则继续迭代

时间复杂度：O(k)，k 为迭代次数（通常 < 32）

### EPA 算法

EPA 算法扩展 GJK 的单纯形来计算穿透深度：

1. 从 GJK 的单纯形开始
2. 找到最近的面
3. 在该面的法线方向添加新支撑点
4. 重复直到收敛

时间复杂度：O(k)，k 为迭代次数（通常 < 64）

### SAT 算法

SAT 算法通过投影到分离轴来检测碰撞：

1. 枚举所有可能的分离轴
2. 将两个形状投影到每个轴上
3. 如果在任何轴上投影不重叠，则不碰撞
4. 如果所有轴上投影都重叠，则碰撞

时间复杂度：O(n + m)，n 和 m 为顶点数

### CCD 算法

CCD 算法通过求解运动方程来计算碰撞时间：

1. 构建相对运动方程
2. 求解碰撞时间 t ∈ [0, 1]
3. 计算碰撞点和法线

时间复杂度：O(1) 对于球体，O(k) 对于一般凸形状

## 性能特性

### 时间复杂度

- GJK 碰撞检测: O(k)，k ≈ 10-32 次迭代
- EPA 穿透计算: O(k)，k ≈ 20-64 次迭代
- SAT 2D 多边形: O(n + m)，n、m 为顶点数
- CCD 球体-球体: O(1)
- CCD 凸形状: O(k)，k ≈ 10-32 次迭代

### 空间复杂度

- GJK 单纯形: O(1)，最多 4 个点
- EPA 多面体: O(n)，n 为面数（通常 < 100）
- SAT 投影: O(1)
- CCD: O(1)

### 并行化支持

- 宽相碰撞检测可并行化（需配合空间索引）
- 窄相碰撞检测（GJK/EPA）可并行处理不同物体对
- 适合 GPU 加速（需转换为 SIMD 友好格式）

## 依赖关系

### 必需依赖

- `rcmg-core`: 核心数学类型（XYZ、Vec3、Mat3）

### 可选依赖

- `rcmg-spatial`: 空间索引（用于宽相碰撞检测）
- `rcmg-geometry`: 几何图元（用于形状表示）

### 被依赖模块

- `rcmg-physics`: 物理仿真（刚体碰撞）
- `rcmg-game`: 游戏引擎（碰撞检测）
- `rcmg-robot`: 机器人学（碰撞避免）

## 使用示例

### 示例 1: 自定义凸形状

```rust
use rcmg_collision::{GJK, SupportFunction};
use rcmg_core::XYZ;

// 定义三角形
struct Triangle {
    vertices: [XYZ<f32>; 3],
}

impl SupportFunction for Triangle {
    fn support(&self, direction: XYZ<f32>) -> XYZ<f32> {
        // 返回在给定方向上投影最远的顶点
        self.vertices
            .iter()
            .max_by(|a, b| {
                a.dot(direction)
                    .partial_cmp(&b.dot(direction))
                    .unwrap()
            })
            .copied()
            .unwrap()
    }
}

// 使用 GJK 检测碰撞
let tri_a = Triangle {
    vertices: [
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.5, 1.0, 0.0),
    ],
};

let tri_b = Triangle {
    vertices: [
        XYZ::new(0.5, 0.5, 0.0),
        XYZ::new(1.5, 0.5, 0.0),
        XYZ::new(1.0, 1.5, 0.0),
    ],
};

let intersects = GJK::intersects(&tri_a, &tri_b);
```

### 示例 2: 物理仿真中的碰撞响应

```rust
use rcmg_collision::{GJK, EPA, Sphere};
use rcmg_core::XYZ;

fn resolve_collision(
    pos_a: &mut XYZ<f32>,
    vel_a: &mut XYZ<f32>,
    sphere_a: &Sphere,
    pos_b: &XYZ<f32>,
    sphere_b: &Sphere,
) {
    if GJK::intersects(sphere_a, sphere_b) {
        // 计算穿透信息
        let penetration = EPA::penetration(sphere_a, sphere_b);
        
        // 分离物体
        *pos_a = *pos_a - penetration.normal * penetration.depth;
        
        // 计算碰撞响应（简化版）
        let relative_vel = *vel_a;
        let vel_along_normal = relative_vel.dot(penetration.normal);
        
        if vel_along_normal < 0.0 {
            let restitution = 0.8; // 弹性系数
            let impulse = -(1.0 + restitution) * vel_along_normal;
            *vel_a = *vel_a + penetration.normal * impulse;
        }
    }
}
```

### 示例 3: 射线投射

```rust
use rcmg_collision::ray_sphere_ccd;
use rcmg_core::XYZ;

// 射线从 (0, 0, 0) 沿 (1, 0, 0) 方向发射
let ray_origin = XYZ::new(0.0, 0.0, 0.0);
let ray_direction = XYZ::new(1.0, 0.0, 0.0);

// 球体在 (5, 0, 0)，半径 1
let sphere_center = XYZ::new(5.0, 0.0, 0.0);
let sphere_radius = 1.0;

let toi = ray_sphere_ccd(
    ray_origin,
    ray_direction,
    sphere_center,
    XYZ::new(0.0, 0.0, 0.0), // 球体静止
    sphere_radius,
);

if toi.has_collision {
    let hit_point = ray_origin + ray_direction * toi.toi;
    println!("射线击中点: {:?}", hit_point);
}
```

## 参考资料

### 算法论文

- [GJK Algorithm](https://graphics.stanford.edu/courses/cs448b-00-winter/papers/gilbert.pdf) - Gilbert, Johnson, Keerthi, 1988
- [EPA Algorithm](https://www.gdcvault.com/play/1017646/Physics-for-Game-Programmers-The) - van den Bergen, 2001
- [Real-Time Collision Detection](https://realtimecollisiondetection.net/) - Christer Ericson, 2004

### 实现参考

- [Bullet Physics](https://github.com/bulletphysics/bullet3) - GJK/EPA 实现
- [Box2D](https://box2d.org/) - SAT 实现
- [Rapier](https://rapier.rs/) - Rust 物理引擎

## 许可证

MIT OR Apache-2.0

## 贡献

欢迎提交 Issue 和 Pull Request！详见 [CONTRIBUTING.md](../../docs/CONTRIBUTING.md)
