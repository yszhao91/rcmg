# rcmg-ai 模块规格

> 层级：L5 - 领域适配层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供AI和机器学习功能，包括神经网络、优化算法、数据处理，支持几何深度学习。

## 类型系统

rcmg-ai 直接使用 rcmg-core 的基础数学类型：

```rust
// src/lib.rs
pub use rcmg_core::{Vec2, Vec3, Vec4, Mat3, Mat4, Quat, Transform};
```

**设计原则**：
- ✅ 直接使用 rcmg-core 的类型
- ✅ 使用 rcmg-tensor 的张量类型
- ✅ 提供领域专用的高层抽象（NeuralNetwork, PointNet, MeshCNN）
- ❌ 不重复定义基础数学类型
- ❌ 不包装基础类型

详见：[类型系统分析](../../TYPE_SYSTEM_ANALYSIS.md)

### 要实现的功能

#### 神经网络
```rust
use rcmg_tensor::{Tensor, Matrix, Vector};

pub struct NeuralNetwork {
    pub layers: Vec<Layer>,
}

pub enum Layer {
    Dense { weights: Matrix, bias: Vector, activation: Activation },
    Conv2D { filters: Tensor, bias: Vector, stride: usize },
    MaxPool2D { kernel_size: usize, stride: usize },
    Dropout { rate: f64 },
}

impl NeuralNetwork {
    pub fn forward(&self, input: &Tensor) -> Tensor;
    pub fn backward(&mut self, loss: &Tensor);
    pub fn train(&mut self, data: &[(Tensor, Tensor)], epochs: usize);
}
```

#### 优化器
```rust
pub enum Optimizer {
    SGD { learning_rate: f64 },
    Adam { learning_rate: f64, beta1: f64, beta2: f64 },
    RMSprop { learning_rate: f64, decay: f64 },
}

impl Optimizer {
    pub fn step(&mut self, params: &mut [Tensor], grads: &[Tensor]);
}
```

#### 几何深度学习
```rust
use rcmg_core::Vec3;
use rcmg_mesh::TriMesh;

pub struct PointNet {
    pub mlp: Vec<Layer>,
    pub transform: TransformNet,
}

impl PointNet {
    pub fn forward(&self, points: &Tensor) -> Tensor;
    pub fn classify(&self, points: &Tensor) -> usize;
}

pub struct MeshCNN {
    pub conv_layers: Vec<MeshConvLayer>,
}

impl MeshCNN {
    pub fn forward(&self, mesh: &TriMesh) -> Tensor;
}
```

**使用示例**：

```rust
use rcmg_ai::{PointNet, Vec3};
use rcmg_tensor::Tensor;

// 创建点云数据
let points: Vec<Vec3<f32>> = vec![
    Vec3::new(0.0, 0.0, 0.0),
    Vec3::new(1.0, 0.0, 0.0),
    Vec3::new(0.0, 1.0, 0.0),
];

// 转换为张量
let tensor = Tensor::from_points(&points);

// 使用 PointNet 分类
let pointnet = PointNet::new();
let class = pointnet.classify(&tensor);
```

#### 数据处理
```rust
use rcmg_core::Vec3;
use rcmg_mesh::TriMesh;

pub fn normalize(data: &mut Tensor);
pub fn standardize(data: &mut Tensor);
pub fn augment_points(points: &Tensor) -> Tensor;
pub fn sample_points(mesh: &TriMesh, num_points: usize) -> Vec<Vec3<f64>>;
```

### 拥有的能力
- 神经网络：全连接层、卷积层、池化层、Dropout
- 优化器：SGD、Adam、RMSprop
- 几何深度学习：PointNet、MeshCNN、图神经网络
- 数据处理：归一化、标准化、数据增强
- 损失函数：MSE、交叉熵、Chamfer距离

### 边界

**做什么**：
- 实现基础神经网络
- 提供几何深度学习模型
- 支持数据处理和优化

**不做什么**：
- 不实现完整的深度学习框架（仅基础功能）
- 不处理大规模训练（单机为主）
- 不实现预训练模型（由用户提供）

**依赖**：
- rcmg-core、rcmg-tensor、rcmg-optim、rcmg-geometry、rcmg-mesh

**被依赖**：
- AI应用、几何处理应用

### 文件结构

```
rcmg-ai/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── nn/
│   │   ├── mod.rs
│   │   ├── layer.rs
│   │   ├── activation.rs
│   │   └── loss.rs
│   ├── optimizer/
│   │   ├── mod.rs
│   │   ├── sgd.rs
│   │   └── adam.rs
│   ├── geometric/
│   │   ├── mod.rs
│   │   ├── pointnet.rs
│   │   └── meshcnn.rs
│   └── data/
│       ├── mod.rs
│       ├── normalize.rs
│       └── augment.rs
└── tests/
    └── ai_test.rs
```


# L6: 领域扩展层

