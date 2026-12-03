# UE5 级别的 PCG 框架设计

> **对标**：Unreal Engine 5 PCG Framework  
> **参考**：Houdini、Unity Procedural Worlds  
> **目标**：完整的程序化内容生成系统

---

## 🎯 核心认知修正

### UE5 PCG 不是什么
❌ 不是简单的噪声生成器  
❌ 不是几个独立的算法  
❌ 不是 Wave Function Collapse  
❌ 不是迷宫/地形/洞穴生成器  

### UE5 PCG 是什么
✅ **图形化节点系统**（类似 Houdini）  
✅ **数据流处理框架**（Points/Splines/Volumes）  
✅ **规则和约束系统**（Biomes/Density/Filters）  
✅ **分层生成管线**（Terrain → Biomes → Objects → Details）  
✅ **实时预览和迭代**（非破坏性编辑）  

---

## 🏗️ 完整架构

```
UE5 PCG Framework
│
├── 1. 数据类型系统
│   ├── PCGPointData        // 点云（核心）
│   ├── PCGSurfaceData      // 表面
│   ├── PCGVolumeData       // 体积
│   ├── PCGSplineData       // 样条
│   └── PCGLandscapeData    // 地形
│
├── 2. 图系统
│   ├── PCGGraph            // 节点图
│   ├── PCGNode (100+)      // 节点库
│   ├── PCGEdge             // 连接
│   └── PCGSubgraph         // 子图
│
├── 3. 节点分类（100+ 节点）
│   ├── Input               // 输入（地形/样条/体积）
│   ├── Generator           // 生成器（网格/泊松/噪声）
│   ├── Sampler             // 采样器（表面/纹理/体积）
│   ├── Filter              // 过滤器（密度/坡度/高度/距离）
│   ├── Transform           // 变换（移动/旋转/投影/对齐）
│   ├── Spawner             // 生成器（网格/实例/蓝图）
│   ├── Combiner            // 组合器（合并/差集/交集）
│   └── Output              // 输出
│
├── 4. 生物群系系统
│   ├── BiomeDefinition     // 生物群系定义
│   ├── BiomeRules          // 规则（高度/坡度/温度/湿度）
│   ├── BiomeLayers         // 分层（树/灌木/草）
│   └── BiomeBlending       // 混合
│
├── 5. 规则和约束
│   ├── PlacementRules      // 放置规则
│   ├── DensityRules        // 密度规则
│   ├── DistanceRules       // 距离约束
│   └── ConstraintSolver    // 约束求解器
│
├── 6. 执行系统
│   ├── PCGContext          // 执行上下文
│   ├── PCGExecutor         // 执行器
│   ├── PCGCache            // 缓存系统
│   └── PCGScheduler        // 调度器
│
└── 7. 高级功能
    ├── StreamingPCG        // 流式生成
    ├── LODSystem           // LOD 系统
    ├── LayeredGeneration   // 分层生成
    └── RealTimePreview     // 实时预览
```

---

## 📦 核心组件设计

### 1. 数据类型系统

#### PCGPointData（核心数据类型）
```rust
pub struct PCGPointData {
    pub points: Vec<PCGPoint>,
    pub metadata: PCGMetadata,
}

pub struct PCGPoint {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
    pub color: Vec4,
    pub density: f32,
    pub steepness: f32,
    pub curvature: f32,
    pub attributes: HashMap<String, f32>,
}
```

### 2. 图系统

#### PCGGraph（节点图）
```rust
pub struct PCGGraph {
    pub nodes: Vec<Box<dyn PCGNode>>,
    pub edges: Vec<PCGEdge>,
}

pub trait PCGNode {
    fn execute(&self, inputs: &PCGNodeInputs) -> PCGNodeOutputs;
}
```

### 3. 节点库（100+ 节点）

#### 生成器节点
- GridGenerator（网格生成）
- PoissonSampler（泊松采样）
- NoiseGenerator（噪声生成）
- SurfaceSampler（表面采样）

#### 过滤器节点
- DensityFilter（密度过滤）
- SlopeFilter（坡度过滤）
- HeightFilter（高度过滤）
- TextureFilter（纹理过滤）
- DistanceFilter（距离过滤）
- AttributeFilter（属性过滤）

#### 变换节点
- TransformPoints（变换点）
- ProjectToSurface（投影到表面）
- AlignToNormal（对齐到法线）
- Randomize（随机化）

#### 生成器节点
- StaticMeshSpawner（静态网格）
- InstanceSpawner（实例化）
- BlueprintSpawner（蓝图）

### 4. 生物群系系统

```rust
pub struct Biome {
    pub name: String,
    pub rules: Vec<BiomeRule>,
    pub layers: Vec<BiomeLayer>,
}

pub enum BiomeRule {
    HeightRange(f32, f32),
    SlopeRange(f32, f32),
    TemperatureRange(f32, f32),
    HumidityRange(f32, f32),
}

pub struct BiomeLayer {
    pub name: String,
    pub density: f32,
    pub objects: Vec<BiomeObject>,
}
```

---

## 🎯 完整示例：森林生成

```rust
// 创建 PCG 图
let mut graph = PCGGraph::new();

// 1. 地形输入
let landscape = graph.add_node(LandscapeInputNode);

// 2. 表面采样
let sampler = graph.add_node(SurfaceSamplerNode {
    points_per_sqm: 0.1,
});
graph.connect(landscape, "surface", sampler, "input");

// 3. 坡度过滤
let slope_filter = graph.add_node(SlopeFilterNode {
    min: 0.0,
    max: 30.0,
});
graph.connect(sampler, "points", slope_filter, "input");

// 4. 高度过滤
let height_filter = graph.add_node(HeightFilterNode {
    min: 10.0,
    max: 80.0,
});
graph.connect(slope_filter, "output", height_filter, "input");

// 5. 噪声密度
let noise = graph.add_node(NoiseGeneratorNode {
    type: Perlin,
    frequency: 0.05,
});

// 6. 密度过滤
let density = graph.add_node(DensityFilterNode {
    threshold: 0.3,
});
graph.connect(height_filter, "output", density, "points");
graph.connect(noise, "output", density, "density");

// 7. 泊松采样
let poisson = graph.add_node(PoissonSamplerNode {
    min_distance: 5.0,
});
graph.connect(density, "output", poisson, "input");

// 8. 随机化
let randomize = graph.add_node(RandomizeNode {
    scale_range: (0.8, 1.2),
});
graph.connect(poisson, "output", randomize, "input");

// 9. 生成树木
let spawner = graph.add_node(StaticMeshSpawnerNode {
    meshes: vec!["Oak", "Pine", "Birch"],
    weights: vec![0.5, 0.3, 0.2],
});
graph.connect(randomize, "output", spawner, "points");

// 执行
let result = graph.execute(&context);
```

---

## 📊 与当前 rcmg-game 对比

| 功能 | UE5 PCG | rcmg-game 当前 | 差距 |
|------|---------|----------------|------|
| **图系统** | ✅ 完整 | ❌ 无 | 巨大 |
| **节点库** | 100+ | ❌ 无 | 巨大 |
| **数据类型** | 5 种 | ❌ 无 | 巨大 |
| **生物群系** | ✅ 完整 | ❌ 无 | 巨大 |
| **规则系统** | ✅ 完整 | ❌ 无 | 巨大 |
| **流式生成** | ✅ | ❌ | 巨大 |
| **LOD** | ✅ | ❌ | 巨大 |
| **缓存** | ✅ | ❌ | 巨大 |

### 当前 rcmg-game PCG
- ✅ 迷宫生成（递归回溯）
- ✅ 地形生成（高度图+侵蚀）
- ✅ 洞穴生成（细胞自动机）
- ✅ 房间生成（BSP）

**这些只是基础算法，不是框架！**

---

## 🎯 总结

### UE5 PCG 的本质
**不是算法集合，而是一个完整的程序化内容生成框架**

核心特点：
1. **图形化编程**：节点+连线，可视化编辑
2. **数据流驱动**：Points → Filter → Transform → Spawn
3. **规则系统**：Biomes + Density + Placement
4. **分层生成**：Terrain → Biomes → Objects → Details
5. **实时迭代**：非破坏性编辑，即时预览

### 需要补充的工作量
- **图系统**：2-3 周
- **节点库（100+）**：4-6 周
- **生物群系系统**：2-3 周
- **规则系统**：2-3 周
- **流式生成**：2-3 周
- **总计**：**3-4 个月**

这是一个**完整的子系统**，不是简单的功能补充！

需要我开始实现这个完整的 PCG 框架吗？
