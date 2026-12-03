# rcmg-ai

人工智能库 - 提供机器学习和深度学习基础功能。

## 功能特性

- **神经网络** - 全连接层、卷积层、循环层
- **激活函数** - ReLU、Sigmoid、Tanh、Softmax
- **损失函数** - MSE、交叉熵、Hinge
- **优化器** - SGD、Adam、RMSprop
- **自动微分** - 前向模式、反向模式
- **模型保存** - 序列化、反序列化

## 快速开始

```rust
use rcmg_ai::{NeuralNetwork, Layer, Optimizer};

// 创建神经网络
let mut nn = NeuralNetwork::new();
nn.add_layer(Layer::dense(784, 128));
nn.add_layer(Layer::relu());
nn.add_layer(Layer::dense(128, 10));
nn.add_layer(Layer::softmax());

// 训练
let optimizer = Optimizer::adam(0.001);
nn.train(&train_data, &train_labels, optimizer, epochs);
```

## 依赖关系

- `rcmg-core` - 核心数学类型
- `rcmg-tensor` - 张量运算
- `rcmg-optim` - 优化算法

## 参考资料

- [Deep Learning](https://www.deeplearningbook.org/)
- [PyTorch Documentation](https://pytorch.org/docs/)
