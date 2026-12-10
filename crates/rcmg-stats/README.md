# rcmg-stats：概率分布与采样估计

更新：2026-12-03。以下是当前源码入口与合同核对，不是全库完成率或本次重新运行测试的声明。

当前实际公开实现集中在 f32 正态/均匀/泊松分布、Monte Carlo 和重要性采样。旧文档列出的描述统计全集、回归和假设检验不能当作现有 API。

## 当前实现与使用入口

新增 `Sobol2`：唯一二维32位Gray码数字网，含第0点，f64精确输出[0,1)；
`Sobol2::with_digital_shift([u32;2])`为XOR数字移位，非Owen scrambling。
完整2的幂前缀有数字网平衡；任意片段不承诺。流2^32点后None，随机访问超域None。
原Game中用Halton冒名的`low_discrepancy::SobolSequence`移除；迁移到
`rcmg_stats::Sobol2`，点是原`XY<f64>`，不隐式窄化；原Halton API保持。
该变更尚在首个Release验收中，不代表整个Stats已成熟。

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| 正态分布 | `Normal::new(mean, std_dev)`、`standard`、`pdf` 与 Box–Muller `sample(u1,u2)`。 | [源码](src/lib.rs) |
| 均匀分布 | `Uniform::new(min,max)`、`standard`、`pdf`、`sample(u)`。 | [源码](src/lib.rs) |
| 泊松分布 | `Poisson::new(lambda)`、`pmf(k)`、`sample(uniform_samples)`。 | [源码](src/lib.rs) |
| Monte Carlo | `MonteCarlo::integrate`、`estimate_pi` 消费调用方提供的样本。 | [源码](src/lib.rs) |
| 重要性采样 | `ImportanceSampling::estimate(f,pdf,samples,weights)` 对 zip 后的样本/权重累计并归一化。 | [源码](src/lib.rs) |

## 适用边界

- 本库未提供旧说明所列 t 检验、卡方检验、通用协方差/回归和 Exponential 类型；也没有内置随机数发生器。
- 构造器的正值/区间比较不是全面有限性校验；NaN 等输入及样本范围需调用者约束。正态采样 u1 应在 (0,1]，u2 为标准均匀样本。
- 泊松采样消费有限序列，不能把序列耗尽当成任意分布尾部的完备采样；大参数 PMF 的直接幂/阶乘存在数值范围限制。
- 空 Monte Carlo 样本、重要性采样长度不等/无有效权重目前没有统一 Result 错误协议；不要把旧接口默认返回值当统计质量证明。

## Rust、FFI 与 Web

Rust：以上五类类型有真实正文，默认 std。其 no_std 条件声明和 f32 数学/依赖闭包需针对目标验证。FFI/Web：当前七个 JS 导出没有统计接口；没有 Web 演示不否定已有 Rust 分布实现。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[全部当前公开实现](src/lib.rs)、[实际依赖和 feature](Cargo.toml)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。
