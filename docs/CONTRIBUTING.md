# RCMG 贡献指南

感谢您对 RCMG 项目的关注！本文档将帮助您了解如何为项目做出贡献。

---

## 📋 目录

1. [行为准则](#行为准则)
2. [如何贡献](#如何贡献)
3. [开发环境设置](#开发环境设置)
4. [代码规范](#代码规范)
5. [测试要求](#测试要求)
6. [提交规范](#提交规范)
7. [Pull Request 流程](#pull-request-流程)

---

## 行为准则

我们致力于为所有人提供友好、安全和包容的环境。参与本项目即表示您同意遵守以下准则：

- 尊重不同的观点和经验
- 接受建设性的批评
- 关注对社区最有利的事情
- 对其他社区成员表示同理心

---

## 如何贡献

### 报告 Bug

发现 Bug？请创建 Issue 并包含以下信息：

- **Bug 描述**：清晰简洁的描述
- **复现步骤**：详细的复现步骤
- **预期行为**：您期望发生什么
- **实际行为**：实际发生了什么
- **环境信息**：
  - Rust 版本（`rustc --version`）
  - 操作系统
  - RCMG 版本

**示例**：

```markdown
## Bug 描述
Mat4::inverse() 在矩阵行列式接近 0 时返回错误结果

## 复现步骤
1. 创建接近奇异的矩阵
2. 调用 inverse() 方法
3. 验证结果

## 预期行为
应返回 None 或正确的逆矩阵

## 实际行为
返回包含 NaN 的矩阵

## 环境
- Rust 1.94.0
- Windows 11
- RCMG 0.1.0
```

---

### 提出新功能

想要新功能？请先创建 Issue 讨论：

- **功能描述**：清晰描述功能
- **使用场景**：为什么需要这个功能
- **API 设计**：建议的 API 接口
- **替代方案**：是否考虑过其他方案

---

### 改进文档

文档改进同样重要！您可以：

- 修正拼写错误
- 改进示例代码
- 添加缺失的文档
- 翻译文档

---

## 开发环境设置

### 1. 克隆仓库

```bash
git clone https://github.com/your-org/rcmg.git
cd rcmg
```

### 2. 安装 Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup update stable
```

### 3. 构建项目

```bash
cd rcmg
cargo build --all-features
```

### 4. 运行测试

```bash
cargo test --all-features
```

### 5. 运行基准测试

```bash
cargo bench
```

---

## 代码规范

### Rust 风格

遵循 [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)：

```rust
// ✅ 好的命名
pub fn normalize(&self) -> Self
pub fn dot(&self, other: Self) -> T

// ❌ 不好的命名
pub fn norm(&self) -> Self
pub fn dotProduct(&self, other: Self) -> T
```

### 格式化

使用 `rustfmt` 格式化代码：

```bash
cargo fmt --all
```

### Lint 检查

使用 `clippy` 检查代码质量：

```bash
cargo clippy --all-features -- -D warnings
```

### 文档注释

所有公开 API 必须有文档注释：

```rust
/// 计算向量的长度（模）。
///
/// # 示例
///
/// ```
/// use rcmg_core::XYZ;
///
/// let v = XYZ::new(3.0, 4.0, 0.0);
/// assert_eq!(v.length(), 5.0);
/// ```
pub fn length(&self) -> T where T: Float {
    self.length_squared().sqrt()
}
```

### 错误处理

- 使用 `Option` 表示可能失败的操作
- 使用 `Result` 表示可恢复的错误
- 避免 `unwrap()` 和 `expect()`（除非在测试中）

```rust
// ✅ 好的错误处理
pub fn inverse(&self) -> Option<Mat4<T>> {
    let det = self.determinant();
    if det.abs() < T::epsilon() {
        return None;
    }
    // ...
}

// ❌ 不好的错误处理
pub fn inverse(&self) -> Mat4<T> {
    let det = self.determinant();
    assert!(det.abs() > T::epsilon());
    // ...
}
```

---

## 测试要求

### 单元测试

每个公开函数都应有单元测试：

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vector_length() {
        let v = XYZ::new(3.0, 4.0, 0.0);
        assert_eq!(v.length(), 5.0);
    }

    #[test]
    fn test_vector_normalize() {
        let v = XYZ::new(3.0, 4.0, 0.0);
        let n = v.normalize();
        assert!((n.length() - 1.0).abs() < 1e-6);
    }
}
```

### 文档测试

文档示例会自动作为测试运行：

```rust
/// 计算两个向量的点积。
///
/// # 示例
///
/// ```
/// use rcmg_core::XYZ;
///
/// let v1 = XYZ::new(1.0, 0.0, 0.0);
/// let v2 = XYZ::new(0.0, 1.0, 0.0);
/// assert_eq!(v1.dot(v2), 0.0);
/// ```
pub fn dot(&self, other: Self) -> T {
    // ...
}
```

### 集成测试

在 `tests/` 目录下添加集成测试：

```rust
// tests/integration_test.rs
use rcmg_core::{XYZ, Mat4};

#[test]
fn test_transform_pipeline() {
    let translation = Mat4::from_translation(XYZ::new(1.0, 2.0, 3.0));
    let rotation = Mat4::from_rotation_z(std::f32::consts::PI / 2.0);
    let transform = translation.mul(&rotation);
    
    // 验证变换结果
    // ...
}
```

### 基准测试

性能关键代码需要基准测试：

```rust
// benches/mat4_bench.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use rcmg_core::Mat4;

fn bench_mat4_mul(c: &mut Criterion) {
    let m1 = Mat4::<f32>::identity();
    let m2 = Mat4::<f32>::identity();
    
    c.bench_function("mat4_mul", |b| {
        b.iter(|| black_box(&m1).mul(black_box(&m2)))
    });
}

criterion_group!(benches, bench_mat4_mul);
criterion_main!(benches);
```

---

## 提交规范

使用 [Conventional Commits](https://www.conventionalcommits.org/) 规范：

### 提交类型

- `feat`: 新功能
- `fix`: Bug 修复
- `docs`: 文档更新
- `style`: 代码格式（不影响功能）
- `refactor`: 重构（不改变功能）
- `perf`: 性能优化
- `test`: 测试相关
- `chore`: 构建/工具相关

### 提交格式

```
<type>(<scope>): <subject>

<body>

<footer>
```

### 示例

```bash
# 新功能
git commit -m "feat(linalg): 添加 SVD 分解算法"

# Bug 修复
git commit -m "fix(core): 修复 Mat4::inverse 在奇异矩阵时的 NaN 问题"

# 文档更新
git commit -m "docs(readme): 更新快速开始示例"

# 性能优化
git commit -m "perf(core): 优化 Mat4 乘法 SIMD 实现

- 使用 _mm_loadu_ps 直接加载内存
- 减少数据转换开销
- 性能提升 30%"
```

---

## Pull Request 流程

### 1. Fork 仓库

点击 GitHub 页面右上角的 "Fork" 按钮。

### 2. 创建分支

```bash
git checkout -b feature/my-new-feature
```

分支命名规范：
- `feature/xxx` - 新功能
- `fix/xxx` - Bug 修复
- `docs/xxx` - 文档更新
- `perf/xxx` - 性能优化

### 3. 开发与测试

```bash
# 编写代码
vim crates/rcmg-core/src/mat4.rs

# 运行测试
cargo test --all-features

# 运行 lint
cargo clippy --all-features -- -D warnings

# 格式化代码
cargo fmt --all
```

### 4. 提交代码

```bash
git add .
git commit -m "feat(core): 添加 Mat4::from_look_at 方法"
```

### 5. 推送分支

```bash
git push origin feature/my-new-feature
```

### 6. 创建 Pull Request

在 GitHub 上创建 PR，并填写以下信息：

**PR 标题**：
```
feat(core): 添加 Mat4::from_look_at 方法
```

**PR 描述**：
```markdown
## 变更说明
添加 Mat4::from_look_at 方法，用于创建视图矩阵。

## 动机
游戏引擎和 3D 应用需要相机视图矩阵。

## 测试
- [x] 单元测试通过
- [x] 文档测试通过
- [x] 基准测试通过

## 相关 Issue
Closes #123
```

### 7. 代码审查

维护者会审查您的代码并提供反馈。请及时响应评论并进行必要的修改。

### 8. 合并

审查通过后，维护者会合并您的 PR。恭喜您成为贡献者！

---

## 开发技巧

### 快速测试单个模块

```bash
cargo test -p rcmg-core
```

### 查看测试覆盖率

```bash
cargo install cargo-tarpaulin
cargo tarpaulin --all-features
```

### 生成文档

```bash
cargo doc --all-features --open
```

### 性能分析

```bash
cargo install flamegraph
cargo flamegraph --bench mat4_bench
```

---

## 常见问题

### Q: 我应该从哪里开始？

**A**: 查看标记为 `good first issue` 的 Issue，这些通常适合新贡献者。

### Q: 我的 PR 需要多久才能被审查？

**A**: 通常在 1-3 个工作日内。如果超过一周没有响应，请在 PR 中留言提醒。

### Q: 我可以同时提交多个 PR 吗？

**A**: 可以，但建议每个 PR 只关注一个功能或修复，这样更容易审查。

### Q: 测试失败了怎么办？

**A**: 检查错误信息，修复问题后重新提交。如果需要帮助，请在 PR 中说明。

---

## 联系方式

- **GitHub Issues**: 报告 Bug 和功能请求
- **GitHub Discussions**: 一般性讨论和问题
- **Email**: rcmg-dev@example.com

---

**感谢您的贡献！** 🎉
