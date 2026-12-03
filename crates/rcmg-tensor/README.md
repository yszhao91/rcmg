# rcmg-tensor

张量运算库 - 提供多维数组（张量）的创建、操作和计算功能。

## 功能特性

- **多维张量** - 支持任意维度的张量
- **基本运算** - 加减乘除、点积、矩阵乘法
- **形状操作** - reshape, transpose, squeeze, unsqueeze
- **广播机制** - 自动广播不同形状的张量
- **索引切片** - 灵活的索引和切片操作
- **聚合函数** - sum, mean, max, min, argmax, argmin
- **no_std 支持** - 可在嵌入式环境使用

## 快速开始

```rust
use rcmg_tensor::Tensor;

// 创建张量
let a = Tensor::from_vec(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2]);
let b = Tensor::from_vec(vec![5.0, 6.0, 7.0, 8.0], vec![2, 2]);

// 张量运算
let sum = &a + &b;
let product = &a * &b; // 逐元素乘法
let matmul = a.matmul(&b); // 矩阵乘法

// 聚合操作
let total = a.sum();
let mean = a.mean();
let max = a.max();
```

## 核心 API

### 张量创建

```rust
use rcmg_tensor::Tensor;

// 从向量创建
let t1 = Tensor::from_vec(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2]);

// 创建零张量
let zeros = Tensor::zeros(vec![3, 3]);

// 创建单位张量
let ones = Tensor::ones(vec![2, 3]);

// 创建单位矩阵
let eye = Tensor::eye(3);

// 创建随机张量
let rand = Tensor::randn(vec![2, 3]); // 正态分布
```

### 形状操作

```rust
use rcmg_tensor::Tensor;

let t = Tensor::from_vec(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![2, 3]);

// 重塑形状
let reshaped = t.reshape(vec![3, 2]);

// 转置
let transposed = t.transpose();

// 压缩维度（移除大小为 1 的维度）
let squeezed = t.squeeze();

// 扩展维度
let unsqueezed = t.unsqueeze(0); // 在第 0 维插入大小为 1 的维度
```

### 张量运算

```rust
use rcmg_tensor::Tensor;

let a = Tensor::from_vec(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2]);
let b = Tensor::from_vec(vec![5.0, 6.0, 7.0, 8.0], vec![2, 2]);

// 逐元素运算
let sum = &a + &b;
let diff = &a - &b;
let prod = &a * &b;
let quot = &a / &b;

// 矩阵乘法
let matmul = a.matmul(&b);

// 点积
let dot = a.dot(&b);

// 标量运算
let scaled = &a * 2.0;
let shifted = &a + 1.0;
```

### 聚合函数

```rust
use rcmg_tensor::Tensor;

let t = Tensor::from_vec(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![2, 3]);

// 全局聚合
let sum = t.sum();
let mean = t.mean();
let max = t.max();
let min = t.min();

// 沿轴聚合
let sum_axis0 = t.sum_axis(0); // 沿第 0 轴求和
let mean_axis1 = t.mean_axis(1); // 沿第 1 轴求平均

// 查找索引
let argmax = t.argmax();
let argmin = t.argmin();
```

## 使用示例

### 示例 1: 线性回归

```rust
use rcmg_tensor::Tensor;

// 线性回归：y = Xw + b
fn linear_regression(X: &Tensor, y: &Tensor, learning_rate: f64, epochs: usize) -> (Tensor, f64) {
    let n_features = X.shape()[1];
    let mut w = Tensor::zeros(vec![n_features, 1]);
    let mut b = 0.0;
    
    for _ in 0..epochs {
        // 前向传播：y_pred = Xw + b
        let y_pred = X.matmul(&w) + b;
        
        // 计算损失：MSE = mean((y - y_pred)²)
        let error = y - &y_pred;
        let loss = (&error * &error).mean();
        
        // 反向传播：计算梯度
        let grad_w = X.transpose().matmul(&error) * (-2.0 / X.shape()[0] as f64);
        let grad_b = error.sum() * (-2.0 / X.shape()[0] as f64);
        
        // 更新参数
        w = &w - &(&grad_w * learning_rate);
        b = b - grad_b * learning_rate;
    }
    
    (w, b)
}
```

### 示例 2: 卷积操作

```rust
use rcmg_tensor::Tensor;

// 2D 卷积（简化版）
fn conv2d(input: &Tensor, kernel: &Tensor) -> Tensor {
    let (h, w) = (input.shape()[0], input.shape()[1]);
    let (kh, kw) = (kernel.shape()[0], kernel.shape()[1]);
    
    let out_h = h - kh + 1;
    let out_w = w - kw + 1;
    
    let mut output = Tensor::zeros(vec![out_h, out_w]);
    
    for i in 0..out_h {
        for j in 0..out_w {
            let mut sum = 0.0;
            for ki in 0..kh {
                for kj in 0..kw {
                    sum += input.get(&[i + ki, j + kj]) * kernel.get(&[ki, kj]);
                }
            }
            output.set(&[i, j], sum);
        }
    }
    
    output
}
```

### 示例 3: 批量归一化

```rust
use rcmg_tensor::Tensor;

// 批量归一化：(x - mean) / sqrt(var + eps)
fn batch_norm(x: &Tensor, eps: f64) -> Tensor {
    let mean = x.mean();
    let var = (&(x - mean) * &(x - mean)).mean();
    
    (x - mean) / (var + eps).sqrt()
}

// 沿特定轴归一化
fn batch_norm_axis(x: &Tensor, axis: usize, eps: f64) -> Tensor {
    let mean = x.mean_axis(axis);
    let centered = x - &mean;
    let var = (&centered * &centered).mean_axis(axis);
    
    &centered / &((var + eps).sqrt())
}
```

### 示例 4: Softmax 激活函数

```rust
use rcmg_tensor::Tensor;

// Softmax: exp(x) / sum(exp(x))
fn softmax(x: &Tensor) -> Tensor {
    // 数值稳定版本：减去最大值
    let max = x.max();
    let exp_x = (x - max).exp();
    let sum_exp = exp_x.sum();
    
    &exp_x / sum_exp
}

// 沿轴 Softmax
fn softmax_axis(x: &Tensor, axis: usize) -> Tensor {
    let max = x.max_axis(axis);
    let exp_x = (x - &max).exp();
    let sum_exp = exp_x.sum_axis(axis);
    
    &exp_x / &sum_exp
}
```

## 广播机制

张量运算支持自动广播，类似 NumPy：

```rust
use rcmg_tensor::Tensor;

// 标量广播
let a = Tensor::from_vec(vec![1.0, 2.0, 3.0], vec![3]);
let b = &a + 10.0; // [11.0, 12.0, 13.0]

// 向量广播
let a = Tensor::from_vec(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2]);
let b = Tensor::from_vec(vec![10.0, 20.0], vec![2]);
let c = &a + &b; // 自动广播 b 到 [2, 2]
```

## 性能特性

- **时间复杂度** - 大多数操作 O(n)，矩阵乘法 O(n³)
- **空间复杂度** - O(n)，n 为张量元素总数
- **内存布局** - 行主序（C-contiguous）
- **并行化潜力** - 大部分操作可并行化

## 依赖关系

### 直接依赖
- `rcmg-core` - 核心数学类型
- `rcmg-traits` - Trait 定义

### 被依赖模块
- `rcmg-ai` - 深度学习使用张量运算
- `rcmg-stats` - 统计计算使用张量

## 设计原则

1. **易用性** - 类似 NumPy 的 API
2. **类型安全** - 编译时形状检查（部分）
3. **零拷贝** - 尽可能避免数据复制
4. **可扩展性** - 易于添加新操作

## 已知限制

- 形状检查主要在运行时进行
- 不支持自动微分（需要单独的 autograd 模块）
- 大规模张量可能需要外存算法
- GPU 加速需要额外的后端支持

## 参考资料

- [NumPy Documentation](https://numpy.org/doc/) - NumPy 张量操作参考
- [PyTorch Tensor](https://pytorch.org/docs/stable/tensors.html) - PyTorch 张量 API
- [Broadcasting Semantics](https://numpy.org/doc/stable/user/basics.broadcasting.html) - 广播机制
- [ndarray](https://docs.rs/ndarray/) - Rust 多维数组库
