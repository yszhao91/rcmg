# rcmg-stats：概率分布与采样估计

更新：2026-12-11。以下是当前源码入口与合同核对，不是全库完成率声明。

当前实现包含 f32 正态/均匀/泊松分布与重要性估计、原生f32/f64单位圆采样估计，以及输出 f64 的确定性低差异采样。描述统计全集、回归和假设检验仍不是现有 API。

## 当前实现与使用入口

新增 `Sobol2`：唯一二维32位Gray码数字网，含第0点，f64精确输出[0,1)；
`Sobol2::with_digital_shift([u32;2])`为XOR数字移位，非Owen scrambling。
完整2的幂前缀有数字网平衡；任意片段不承诺。流2^32点后None，随机访问超域None。
原Game中用Halton冒名的`low_discrepancy::SobolSequence`移除；迁移到
`rcmg_stats::Sobol2`，点是原`XY<f64>`，不隐式窄化。
Halton/Hammersley 已一并归集到 Stats 的 `low_discrepancy`，Game 旧路径移除，不保留第二份正文或兼容转发。

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| Sobol 二维数字网 | `Sobol2`，32位来源序号，数字移位与明确耗尽。 | [源码](src/low_discrepancy/sobol.rs) |
| 数字反转 | `RadicalInverse::new(base)` 拒绝基数0/1；`sample(index: u64)` 明确拒绝超过u32的序号。 | [源码](src/low_discrepancy/radical_inverse.rs) |
| Halton 二/三维序列 | `halton2/halton3`，固定互质基数2/3及2/3/5，返回原 `XY<f64>` / `XYZ<f64>`。 | [源码](src/low_discrepancy/sequences.rs) |
| Hammersley 有限点集 | `hammersley2(index,count)`，总数1..=2^32且index<count；改变总数会改变点集，不是可无限延长的前缀序列。 | [源码](src/low_discrepancy/sequences.rs) |
| 半球采样方向 | `hammersley_hemisphere`，+Z单位方向、立体角均匀，非余弦加权。 | [源码](src/low_discrepancy/sequences.rs) |
| 正态分布 | `Normal::new(mean, std_dev)`、`standard`、`pdf` 与 Box–Muller `sample(u1,u2)`。 | [源码](src/lib.rs) |
| 均匀分布 | `Uniform::new(min,max)`、`standard`、`pdf`、`sample(u)`。 | [源码](src/lib.rs) |
| 泊松分布 | `Poisson::new(lambda)`、`pmf(k)`、`sample(uniform_samples)`。 | [源码](src/lib.rs) |
| Monte Carlo | `MonteCarlo::estimate_pi`/`estimate_pi_with`消费原`XY<T>`，明确预算/取消/非法输入；积分已归Calculus。 | [源码](src/lib.rs) |
| 重要性采样 | `ImportanceSampling::estimate(f,pdf,samples,weights)` 对 zip 后的样本/权重累计并归一化。 | [源码](src/lib.rs) |

## 适用边界

- 上述低差异采样含第零点；查询无分配，数值均无量纲。非Sobol接口返回 `Result<_,SamplingError>`，f64坐标属于[0,1)，半球结果属于单位球面。固定低维未扰乱序列不等于独立随机样本，不承诺任意高维质量或Owen scrambling。
- 本库未提供旧说明所列 t 检验、卡方检验、通用协方差/回归和 Exponential 类型；也没有内置随机数发生器。
- 构造器的正值/区间比较不是全面有限性校验；NaN 等输入及样本范围需调用者约束。正态采样 u1 应在 (0,1]，u2 为标准均匀样本。
- 泊松采样消费有限序列，不能把序列耗尽当成任意分布尾部的完备采样；大参数 PMF 的直接幂/阶乘存在数值范围限制。
- 圆周率估计空样本/超预算/取消/非法点使用`EstimationError`；重要性采样长度不等/无有效权重仍没有统一Result协议，保持开放，不用本节点掩盖。

## Rust、FFI 与 Web

Rust 默认 std；低差异采样可直接使用：

```rust
use rcmg_stats::low_discrepancy::{halton2, hammersley2, RadicalInverse};
let inverse = RadicalInverse::new(3).unwrap();
assert!((inverse.sample(2).unwrap() - 2.0 / 3.0).abs() < 1e-15);
let p = halton2(1).unwrap();
assert_eq!(p.x, 0.5);
assert_eq!(hammersley2(2, 8).unwrap().x, 0.25);
```

FFI/Web：正式七个JS数组入口尚未包含统计接口；演示消费者 `runExample` 调用相同Rust实现，不能当作全部Stats类型已经绑定。原生与WASM的编译、运行和网页状态按目录分项记录。

数字反转公式参考 [PBRT第四版8.6](https://pbr-book.org/4ed/Sampling_and_Reconstruction/Halton_Sampler)，源码参考固定到 `pbrt-v4@20e41fd83789f12550e2c31b2047898c9e20e46c`（Apache-2.0）；本库为自有Rust实现，不复制其运行时、置换表或扰乱器。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[全部当前公开实现](src/lib.rs)、[实际依赖和 feature](Cargo.toml)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。


## 采样估计的Owner与边界 / Estimation ownership

旧`MonteCarlo::integrate`的重复积分正文已删除，迁移到`rcmg_calculus::monte_carlo`；
没有保留空转发层，也没有在积分内部创建第二套随机源。原同输入回归随正文迁移。
圆周率估计保留于Stats，数据直接使用原`XY<f32/f64>`，无量纲方形域[-1,1]²；
均匀采样全方形或[0,1]²第一象限时，4倍圆内比例给π估计。返回Result，输入不改写，
预算同时限制处理点数，`estimate_pi_with`每点前可取消。O(n)时间/O(1)工作内存。
按原生浮点平方比较分类，不是精确几何谓词；调用方负责采样分布，不能将确定性数字网
误称为独立随机数据或带置信区间的统计证书。

```rust
use rcmg_core::XY;
let points=[XY::new(0.5_f64,0.5),XY::new(0.9,0.9)];
assert_eq!(rcmg_stats::MonteCarlo::estimate_pi(&points,2).unwrap(),2.);
```

The original tuple input becomes canonical `XY<T>` and an explicit sample budget.
Rejected estimates contain no partial numeric value. Distribution constructors and importance
weighting remain separately audited gaps; this migration does not certify all statistics APIs.
