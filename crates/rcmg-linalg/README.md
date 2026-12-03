# rcmg-linalg

**RCMG 线性代数库** - 矩阵分解、特征值求解、数值优化

[![Crates.io](https://img.shields.io/crates/v/rcmg-linalg.svg)](https://crates.io/crates/rcmg-linalg)
[![Documentation](https://docs.rs/rcmg-linalg/badge.svg)](https://docs.rs/rcmg-linalg)
[![License](https://img.shields.io/crates/l/rcmg-linalg.svg)](../LICENSE)

## 概述

`rcmg-linalg` 提供高级线性代数功能，包括矩阵分解、特征值求解、雅可比矩阵计算等，适用于物理仿真、机器人学、优化算法等领域。

### 核心特性

- **矩阵分解** - LU、QR、SVD 分解
- **特征值求解** - 实对称矩阵特征值与特征向量
- **线性方程组** - 高效求解 Ax = b
- **数值稳定** - 主元选择、条件数检查
- **雅可比矩阵** - 自动微分与数值微分

## 快速开始

### 安装

```toml
[dependencies]
rcmg-linalg = "0.1.0"
```

### 基础示例

```rust
use rcmg_linalg::{LUDecomposition3, QRDecomposition3, SVD3};
use rcmg_core::{Mat3, XYZ};

// LU 分解求解线性方程组
let a = Mat3::from_cols(
    XYZ::new(2.0, 4.0, 8.0),
    XYZ::new(1.0, 3.0, 7.0),
    XYZ::new(1.0, 3.0, 9.0),
);
let b = XYZ::new(1.0, 2.0, 3.0);
let lu = LUDecomposition3::decompose(a).unwrap();
let x = lu.solve(b);

// QR 分解
let qr = QRDecomposition3::decompose(a);
let (q, r) = (qr.q(), qr.r());

// SVD 分解
let svd = SVD3::decompose(a, 100, 1e-6);
let (u, s, vt) = (svd.u(), svd.singular_values(), svd.vt());
```

## 核心功能

### LU 分解

LU 分解将矩阵 A 分解为下三角矩阵 L 和上三角矩阵 U 的乘积：A = PLU（P 为置换矩阵）。

```rust
use rcmg_linalg::LUDecomposition3;
use rcmg_core::{Mat3, XYZ};

let a = Mat3::from_cols(
    XYZ::new(2.0, 1.0, 1.0),
    XYZ::new(4.0, 3.0, 3.0),
    XYZ::new(8.0, 7.0, 9.0),
);

// 分解
let lu = LUDecomposition3::decompose(a).unwrap();

// 求解 Ax = b
let b = XYZ::new(1.0, 2.0, 3.0);
let x = lu.solve(b);

// 计算行列式
let det = lu.determinant();

// 计算逆矩阵
let inv = lu.inverse();
```

**支持的矩阵大小**:
- `LUDecomposition3` - 3×3 矩阵
- `LUDecomposition4` - 4×4 矩阵

### QR 分解

QR 分解将矩阵 A 分解为正交矩阵 Q 和上三角矩阵 R 的乘积：A = QR。

```rust
use rcmg_linalg::QRDecomposition3;
use rcmg_core::{Mat3, XYZ};

let a = Mat3::from_cols(
    XYZ::new(12.0, 6.0, -4.0),
    XYZ::new(-51.0, 167.0, 24.0),
    XYZ::new(4.0, -68.0, -41.0),
);

// 分解
let qr = QRDecomposition3::decompose(a);

// 获取 Q 和 R
let q = qr.q();
let r = qr.r();

// 求解最小二乘问题 min ||Ax - b||
let b = XYZ::new(1.0, 2.0, 3.0);
let x = qr.solve(b);
```

**支持的矩阵大小**:
- `QRDecomposition3` - 3×3 矩阵
- `QRDecomposition4` - 4×4 矩阵

### SVD 分解

奇异值分解将矩阵 A 分解为：A = UΣV^T，其中 U 和 V 是正交矩阵，Σ 是对角矩阵。

```rust
use rcmg_linalg::SVD3;
use rcmg_core::Mat3;

let a = Mat3::from_cols(
    XYZ::new(1.0, 0.0, 0.0),
    XYZ::new(0.0, 2.0, 0.0),
    XYZ::new(0.0, 0.0, 3.0),
);

// 分解（最大迭代 100 次，精度 1e-6）
let svd = SVD3::decompose(a, 100, 1e-6);

// 获取分解结果
let u = svd.u();
let s = svd.singular_values();
let vt = svd.vt();

// 计算伪逆
let pinv = svd.pseudo_inverse(1e-6);

// 计算秩
let rank = svd.rank(1e-6);

// 计算条件数
let cond = svd.condition_number();
```

### 特征值求解

求解实对称矩阵的特征值和特征向量。

```rust
use rcmg_linalg::Eigen3;
use rcmg_core::Mat3;

let a = Mat3::from_cols(
    XYZ::new(4.0, 1.0, 1.0),
    XYZ::new(1.0, 4.0, 1.0),
    XYZ::new(1.0, 1.0, 4.0),
);

// 求解特征值和特征向量
let eigen = Eigen3::solve_symmetric(a, 100, 1e-6);

// 获取特征值（降序排列）
let eigenvalues = eigen.eigenvalues();

// 获取特征向量（列向量）
let eigenvectors = eigen.eigenvectors();
```

### 雅可比矩阵

计算函数的雅可比矩阵（一阶导数矩阵）。

```rust
use rcmg_linalg::{NumericalJacobian, Jacobian3};
use rcmg_core::XYZ;

// 定义函数 f: R^3 -> R^3
fn f(x: XYZ) -> XYZ {
    XYZ::new(
        x.x * x.x + x.y,
        x.y * x.y + x.z,
        x.z * x.z + x.x,
    )
}

// 计算雅可比矩阵
let x0 = XYZ::new(1.0, 2.0, 3.0);
let jacobian = NumericalJacobian::compute_3x3(f, x0, 1e-6);

// 使用雅可比矩阵
let dx = XYZ::new(0.1, 0.1, 0.1);
let df_approx = jacobian * dx;
```

## 使用示例

### 示例 1: 求解线性方程组

```rust
use rcmg_linalg::LUDecomposition3;
use rcmg_core::{Mat3, XYZ};

// 求解 Ax = b
// 2x + y + z = 5
// 4x + 3y + 3z = 13
// 8x + 7y + 9z = 31

let a = Mat3::from_cols(
    XYZ::new(2.0, 4.0, 8.0),
    XYZ::new(1.0, 3.0, 7.0),
    XYZ::new(1.0, 3.0, 9.0),
);
let b = XYZ::new(5.0, 13.0, 31.0);

let lu = LUDecomposition3::decompose(a).unwrap();
let x = lu.solve(b);

println!("Solution: x = {}, y = {}, z = {}", x.x, x.y, x.z);
```

### 示例 2: 最小二乘拟合

```rust
use rcmg_linalg::QRDecomposition3;
use rcmg_core::{Mat3, XYZ};

// 拟合数据点到平面 z = ax + by + c
// 构造超定方程组 A^T A x = A^T b

let a = Mat3::from_cols(
    XYZ::new(1.0, 2.0, 3.0),
    XYZ::new(1.0, 1.0, 1.0),
    XYZ::new(1.0, 1.0, 1.0),
);
let b = XYZ::new(2.0, 3.0, 5.0);

let qr = QRDecomposition3::decompose(a);
let x = qr.solve(b);

println!("Plane: z = {}x + {}y + {}", x.x, x.y, x.z);
```

### 示例 3: 主成分分析（PCA）

```rust
use rcmg_linalg::SVD3;
use rcmg_core::Mat3;

// 数据矩阵（每列是一个样本）
let data = Mat3::from_cols(
    XYZ::new(2.5, 2.4, 0.5),
    XYZ::new(0.5, 0.7, 2.2),
    XYZ::new(2.2, 2.9, 1.9),
);

// SVD 分解
let svd = SVD3::decompose(data, 100, 1e-6);

// 主成分（V 的列向量）
let principal_components = svd.vt().transpose();

// 方差贡献率
let s = svd.singular_values();
let total_variance = s.x * s.x + s.y * s.y + s.z * s.z;
let variance_ratio_1 = (s.x * s.x) / total_variance;

println!("First PC explains {:.1}% variance", variance_ratio_1 * 100.0);
```

### 示例 4: 牛顿法优化

```rust
use rcmg_linalg::{NumericalJacobian, LUDecomposition3};
use rcmg_core::XYZ;

// 求解非线性方程组 f(x) = 0
fn f(x: XYZ) -> XYZ {
    XYZ::new(
        x.x * x.x + x.y * x.y - 4.0,
        x.x * x.y - 1.0,
        x.z - 1.0,
    )
}

let mut x = XYZ::new(1.0, 1.0, 1.0);

for _ in 0..10 {
    let fx = f(x);
    if fx.length() < 1e-6 {
        break;
    }
    
    let j = NumericalJacobian::compute_3x3(f, x, 1e-6);
    let lu = LUDecomposition3::decompose(j).unwrap();
    let dx = lu.solve(-fx);
    
    x = x + dx;
}

println!("Solution: {:?}", x);
```

## 性能特性

### 算法复杂度

| 算法 | 时间复杂度 | 空间复杂度 |
|------|-----------|-----------|
| LU 分解 | O(n³) | O(n²) |
| QR 分解 | O(n³) | O(n²) |
| SVD 分解 | O(n³ × iter) | O(n²) |
| 特征值求解 | O(n³ × iter) | O(n²) |

### 数值稳定性

- LU 分解使用部分主元选择
- QR 分解使用 Householder 变换
- SVD 使用 Jacobi 迭代
- 所有算法包含条件数检查

## 测试覆盖

- 单元测试: 45+ 个
- 边界条件测试: 零矩阵、单位矩阵、奇异矩阵
- 数值稳定性测试: 病态矩阵、近奇异矩阵

运行测试：

```bash
cargo test -p rcmg-linalg
```

## 依赖关系

```
rcmg-linalg
├── rcmg-core (核心数学类型)
└── rcmg-traits (通用 trait)
```

## 与其他库对比

| 特性 | rcmg-linalg | nalgebra | ndarray-linalg |
|------|-------------|----------|----------------|
| 矩阵分解 | ✓ | ✓ | ✓ |
| 特征值求解 | ✓ | ✓ | ✓ |
| 泛型支持 | ✓ | ✓ | ✗ |
| no_std | ✓ | ✓ | ✗ |
| LAPACK 后端 | ✗ | ✓ | ✓ |

## 参考资料

- [Numerical Recipes](http://numerical.recipes/) - 数值算法经典教材
- [LAPACK](https://www.netlib.org/lapack/) - 线性代数标准库
- [Eigen](https://eigen.tuxfamily.org/) - C++ 线性代数库

## 许可证

MIT OR Apache-2.0
