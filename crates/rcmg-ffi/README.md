# rcmg-ffi：C、Python 与有限 JavaScript 绑定

[0.3.0-rc.1 开发候选](../../docs/WEB_AND_RUST_USAGE.md) 的 javascript 特性加入有限弧投影、裁剪、分割、线弧求交和二维草图。14 个函数、13 个类和 5 个枚举按版本核对。局部求解回执仅包含受影响区域。求解和几何分别由 rcmg-cad 与 rcmg-curve 实现。

更新于 2026-12-15。以下是当前源码入口与合同核对，不是全库完成率或本次重新运行测试的声明。

语言绑定仅负责数组/对象合同、调用原 RCMG 内核和传递错误，不是全库自动绑定。C、Python 和 JavaScript 是三个分别验收的调用面。

## 当前实现与使用入口

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| C ABI | `c_api` 暴露 `CVec3`、`CVec4`、`CMat4`、`CQuat` 及对应函数。跨语言布局以该模块的 `repr(C)` 和导出签名为准。 | [源码](src/c_api.rs) |
| Python | `python` feature 启用 PyO3 0.29.0；模块注册 `PyVec3`、`PyMat4`、`PyQuat`、`PyTensor` 和互操作查询函数。 | [源码](src/python/mod.rs) |
| 线段最近点 | `segmentClosestPair(endpoints, tolerance)`：12 个 f64 坐标、4 个容差，返回 11 个数（参数、最近点、平方距离上下界、坐标误差界）。 | [源码](src/javascript.rs) |
| 带孔三角化 | `triangulatePolygon(coordinates, ringEnds, distanceTolerance, maxWork)`：f64 XY、u32 累计环末索引；外环在前，返回原点索引三元组。 | [源码](src/javascript/geometry.rs) |
| 矩阵与曲线 | `transformPoints4(matrix, points, maxWork)` 使用列主序 4×4 与 XYZW，不自动透视除法；`sampleBezier3(controls, parameters, maxWork)` 采样四点三次 Bezier，参数在 [0,1]。 | [源码](src/javascript/matrix.rs) |
| 空间索引 | `queryBvh(bounds, query, maxNodes, maxCandidates)` 构造并查询原 f32 BVH；f64 是传输类型，坐标必须无损往返 f32 且绝对值 ≤ f32::MAX/4。最多 4096 盒。 | [源码](src/javascript/spatial.rs) |
| 多项式 | `isolatePolynomialRoots(coefficients, interval, tolerances, maxDepth)` 和 `samplePolynomial(coefficients, parameters, maxWork)` 使用升幂系数，最多八次。隔离报告保留收敛/深度限制身份。 | [源码](src/javascript/polynomial.rs) |

## 适用边界

- 正式npm `@xort/rcmg@0.2.0`提供10函数、11个拥有型/选项/图类、5枚举，保留原七函数，新增材料布尔、偏移/笔划和同源DT/Voronoi。[数组、来源、所有权与预算合同](../../docs/WEB_AND_RUST_USAGE.md)。这些是出站符号分类，不是26个算法。不包含通用 NURBS 编辑、曲面/CAD/装配/约束全量 JS API。精确数组布局、数量上限和错误入口见 `src/javascript.rs`。
- JS 输入输出经过数组复制；同步计算预算是原核的工作项，不是毫秒或所有内部分配上限。BVH 构造是有输入上限的原子步骤，大任务宜由宿主放入 Web Worker。
- NumPy/PyTorch 互操作并非 RCMG 存储端到端零拷贝：`to_numpy` 使用 `PyArray::from_slice`，`from_numpy` 使用 `to_vec`。`supports_zero_copy()` 保留旧名字但如实返回false，不再把numpy feature冒充共享内存。
- C ABI、Python、NumPy 的编译/运行结果须单列；JavaScript 浏览器通过不能替代这些平台验收。
- Python旧矩阵/张量签名和模块路径已同步原Owner，张量无第二算法。固定公开源的Linux、Windows、macOS CI均已实际加载Python+NumPy，各七项执行通过，PyTorch三项因未安装明确跳过；Linux无NumPy配置另为六项通过、四项跳过。这些平台/配置不交叠加总，也不宣称Torch已实测。Windows本地Python3.13.14、NumPy2.5.5的独立wheel和严格Clippy另有验收；公开运行可查[固定平台CI](https://github.com/yszhao91/rcmg/actions/runs/48936503185)。形状/步幅容量在FFI边界校验，非法输入返回Python异常。

## Rust、FFI 与 Web

Rust：默认 features 为空，C ABI 仍可见。Python/NumPy：依赖宿主 Python，与浏览器分离。JS/Web：`javascript` 使用锁定 wasm-bindgen 0.2.118，正式接口均复用原核；可运行演示和对应证据见统一示例目录。WASM 编译成功不等于其余 Rust API 自动成为 JS API。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[JS 布局与准入](src/javascript.rs)、[NumPy 数据复制](src/python/tensor.rs)、[JS 独立解析测试](src/javascript/labs_tests.rs)、[绑定依赖](Cargo.toml)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。


## Python接入 / Python usage

Python绑定仍是可选Rust feature，**没有发布到PyPI**；不是npm的使用方式。
使用本仓库源码时，在本crate目录执行（需要Python开发环境和maturin）：

```sh
maturin develop --features python
# 需要NumPy互操作时使用：
python -m pip install numpy
maturin develop --features numpy
```

```python
import rcmg
v = rcmg.Vec3(3, 4, 0)
assert v.length() == 5
a = rcmg.Tensor([2, 2], [1, 2, 3, 4])
b = rcmg.Tensor([2, 2], [2, 0, 1, 2])
assert a.matmul(b).to_list() == [4, 4, 10, 8]
# numpy feature：数组转换复制数据，支持非连续/Fortran步幅。
```

*Optional Python bindings reuse the original CPU f32 Tensor and Core types. NumPy
conversion copies data; it is not a shared-memory or GPU backend. Python/NumPy
dependency failures propagate as Python exceptions. PyTorch execution is separately
tested when installed; an unavailable dependency is reported as skipped, not passed.
No PyPI package has been published. Rust and npm/JS installation are separate.*

维护者可直接测试本次构建，防止误导入历史已安装包：

```sh
python tests/run_python_contract.py --library ../../target/debug/librcmg_ffi.so --report python-contract.json
```

Windows传入实际构建的`rcmg_ffi.dll`；`--library`路径以实际Cargo target为准。
原故障、平台边界与原始日志见私有Release验收；公开CI通过后再记录固定SHA。
依赖迁移依据：[PyO3 0.29](https://docs.rs/pyo3/0.29.0/pyo3/)、
[NumPy 0.29](https://docs.rs/numpy/0.29.0/numpy/)。
