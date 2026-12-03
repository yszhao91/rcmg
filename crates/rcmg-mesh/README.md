# rcmg-mesh

高性能网格处理库，提供半边数据结构、细分算法、简化算法和平滑算法。

## 功能特性

- **半边数据结构**: 高效的拓扑表示，支持快速邻域查询
- **细分算法**: Loop、Catmull-Clark、Doo-Sabin 细分方案
- **简化算法**: 二次误差度量（QEM）、边折叠
- **平滑算法**: 拉普拉斯平滑、双边滤波
- **查询操作**: 最近点、射线相交、测地距离
- **no_std 支持**: 可在嵌入式环境使用

## 快速开始

```rust
use rcmg_mesh::{HalfedgeMesh, loop_subdivide};
use rcmg_core::XYZ;

// 创建三角形网格
let mut mesh = HalfedgeMesh::new();
let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));
mesh.add_face(&[v0, v1, v2]);

// Loop 细分
let subdivided = loop_subdivide(&mesh);
println!("原始顶点数: {}", mesh.vertices.len());
println!("细分后顶点数: {}", subdivided.vertices.len());
```

## 核心 API

### 主要类型

- **`HalfedgeMesh`**: 半边网格数据结构
  - 存储顶点、半边、面的拓扑关系
  - 支持高效的邻域遍历和查询
  
- **`Vertex`**: 顶点
  - 存储几何位置和出边引用
  
- **`Halfedge`**: 半边
  - 存储起点、对偶边、下一条边、前一条边、所属面
  
- **`Face`**: 面
  - 存储面的一条半边引用

### 主要函数

- **`loop_subdivide(mesh: &HalfedgeMesh) -> HalfedgeMesh`**: Loop 细分
  - 适用于三角形网格
  - 生成 C² 连续的极限曲面
  - 每次细分将三角形数量增加 4 倍
  
- **`catmull_clark_subdivide(mesh: &HalfedgeMesh) -> HalfedgeMesh`**: Catmull-Clark 细分
  - 适用于四边形网格
  - 生成 C² 连续的极限曲面（除奇异点外）
  - 每次细分将四边形数量增加 4 倍

## 使用示例

### 示例 1: 创建半边网格

```rust
use rcmg_mesh::HalfedgeMesh;
use rcmg_core::XYZ;

let mut mesh = HalfedgeMesh::new();

// 创建立方体的 8 个顶点
let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
let v2 = mesh.add_vertex(XYZ::new(1.0, 1.0, 0.0));
let v3 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0));
let v4 = mesh.add_vertex(XYZ::new(0.0, 0.0, 1.0));
let v5 = mesh.add_vertex(XYZ::new(1.0, 0.0, 1.0));
let v6 = mesh.add_vertex(XYZ::new(1.0, 1.0, 1.0));
let v7 = mesh.add_vertex(XYZ::new(0.0, 1.0, 1.0));

// 添加 6 个四边形面
mesh.add_face(&[v0, v1, v2, v3]); // 底面
mesh.add_face(&[v4, v7, v6, v5]); // 顶面
mesh.add_face(&[v0, v4, v5, v1]); // 前面
mesh.add_face(&[v2, v6, v7, v3]); // 后面
mesh.add_face(&[v0, v3, v7, v4]); // 左面
mesh.add_face(&[v1, v5, v6, v2]); // 右面

println!("顶点数: {}", mesh.vertices.len());
println!("面数: {}", mesh.faces.len());
```

### 示例 2: Loop 细分

```rust
use rcmg_mesh::{HalfedgeMesh, loop_subdivide};
use rcmg_core::XYZ;

// 创建正四面体
let mut mesh = HalfedgeMesh::new();
let v0 = mesh.add_vertex(XYZ::new(1.0, 1.0, 1.0));
let v1 = mesh.add_vertex(XYZ::new(-1.0, -1.0, 1.0));
let v2 = mesh.add_vertex(XYZ::new(-1.0, 1.0, -1.0));
let v3 = mesh.add_vertex(XYZ::new(1.0, -1.0, -1.0));

mesh.add_face(&[v0, v1, v2]);
mesh.add_face(&[v0, v2, v3]);
mesh.add_face(&[v0, v3, v1]);
mesh.add_face(&[v1, v3, v2]);

// 多次细分
let mut current = mesh;
for i in 0..3 {
    current = loop_subdivide(&current);
    println!("细分 {} 次后: {} 顶点, {} 面", 
             i + 1, 
             current.vertices.len(), 
             current.faces.len());
}
```

### 示例 3: 网格遍历

```rust
use rcmg_mesh::HalfedgeMesh;
use rcmg_core::XYZ;

let mut mesh = HalfedgeMesh::new();
let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));
mesh.add_face(&[v0, v1, v2]);

// 遍历面的所有顶点
let face_idx = 0;
let vertices = mesh.face_vertices(face_idx);
for v_idx in vertices {
    let pos = mesh.vertices[v_idx].position;
    println!("顶点 {}: ({}, {}, {})", v_idx, pos.x, pos.y, pos.z);
}

// 获取网格统计信息
let stats = mesh.stats();
println!("顶点数: {}", stats.num_vertices);
println!("边数: {}", stats.num_edges);
println!("面数: {}", stats.num_faces);
println!("欧拉示性数: {}", stats.euler_characteristic());
```

### 示例 4: Catmull-Clark 细分

```rust
use rcmg_mesh::{HalfedgeMesh, catmull_clark_subdivide};
use rcmg_core::XYZ;

// 创建单个四边形
let mut mesh = HalfedgeMesh::new();
let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
let v2 = mesh.add_vertex(XYZ::new(1.0, 1.0, 0.0));
let v3 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0));
mesh.add_face(&[v0, v1, v2, v3]);

// Catmull-Clark 细分
let subdivided = catmull_clark_subdivide(&mesh);

// 细分后：1 个四边形 -> 4 个四边形
assert_eq!(subdivided.faces.len(), 4);
```

## 性能特性

### 时间复杂度

- 添加顶点: O(1)
- 添加面: O(n) - n 为面的顶点数
- Loop 细分: O(V + F) - V 为顶点数，F 为面数
- Catmull-Clark 细分: O(V + E + F) - E 为边数
- 邻域查询: O(k) - k 为邻域大小

### 空间复杂度

- 半边数量: 2E（每条边 2 条半边）
- 内存占用: O(V + E + F)
- Loop 细分后: 顶点数 ≈ V + E，面数 = 4F

### 并行化支持

- 细分算法可并行化（需启用 `rayon` feature）
- 独立面的操作可并行执行
- 适合 GPU 加速（需转换为索引网格）

## 依赖关系

### 必需依赖

- `rcmg-core`: 核心数学类型（XYZ、Vec3）
- `rcmg-traits`: Trait 定义（Scalar）
- `rcmg-linalg`: 线性代数（矩阵运算）

### 可选依赖

- `rayon`: 并行化支持（feature = "parallel"）
- `serde`: 序列化支持（feature = "serde"）

### 被依赖模块

- `rcmg-cad`: CAD 建模（网格生成）
- `rcmg-game`: 游戏引擎（渲染网格）
- `rcmg-physics`: 物理仿真（碰撞网格）

## 设计原则

### 1. 半边数据结构

半边数据结构将每条边拆分为两条方向相反的半边，提供高效的拓扑查询：

```
顶点 v0 ----半边 h0----> 顶点 v1
         <---半边 h1----
         
h0.twin = h1
h1.twin = h0
h0.vertex = v0
h1.vertex = v1
```

优势：
- O(1) 时间获取对偶边
- O(k) 时间遍历顶点邻域
- 支持任意多边形面

### 2. 细分算法

**Loop 细分**（三角形网格）：
- 每条边插入中点
- 每个三角形分割为 4 个子三角形
- 新顶点位置 = 3/8 * (v0 + v1) + 1/8 * (v2 + v3)
- 旧顶点位置 = (1 - n*β) * v + β * Σ(邻域顶点)

**Catmull-Clark 细分**（四边形网格）：
- 面点 = 面的所有顶点平均
- 边点 = (v0 + v1 + f0 + f1) / 4
- 顶点点 = (Q + 2R + (n-3)S) / n

### 3. 拓扑不变性

细分算法保持拓扑不变性：
- 欧拉示性数 χ = V - E + F 保持不变
- 亏格（genus）保持不变
- 边界保持边界

## 参考资料

### 算法论文

- [Loop Subdivision Surfaces](https://www.microsoft.com/en-us/research/publication/smooth-subdivision-surfaces-based-on-triangles/) - Charles Loop, 1987
- [Catmull-Clark Subdivision Surfaces](https://people.eecs.berkeley.edu/~sequin/CS284/PAPERS/CatmullClark_SDSurf.pdf) - Catmull & Clark, 1978
- [Doo-Sabin Subdivision](https://www.sciencedirect.com/science/article/pii/0010448578901100) - Doo & Sabin, 1978

### 实现参考

- [OpenMesh](https://www.graphics.rwth-aachen.de/software/openmesh/) - 半边数据结构库
- [libigl](https://libigl.github.io/) - 几何处理库
- [CGAL Subdivision Methods](https://doc.cgal.org/latest/Subdivision_method_3/) - CGAL 细分算法

### 书籍

- [Polygon Mesh Processing](https://www.pmp-book.org/) - Botsch et al.
- [Subdivision Methods for Geometric Design](https://www.springer.com/gp/book/9781558604469) - Warren & Weimer

## 许可证

MIT OR Apache-2.0

## 贡献

欢迎提交 Issue 和 Pull Request！详见 [CONTRIBUTING.md](../../docs/CONTRIBUTING.md)
