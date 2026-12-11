# rcmg-surface：参数曲面、解析微分与有限求交

更新：2026-12-03。以下是当前源码入口与合同核对，不是全库完成率或本次重新运行测试的声明。

本库提供实际参数曲面、NURBS 作者数据、解析微分、曲率、边界构造、裁剪和有限求交。不能继续写成“未实现”，也不能把网格细分、SDF 或全局求交完备性归给本库。

## 当前实现与使用入口

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| 参数曲面 | `NurbsSurface`（当前 f32 作者类型）、平面/圆锥/圆柱/球/环面、旋转/挤出/直纹/放样和三角 Bezier 面。 | [源码](src/lib.rs) |
| 解析微分 | `evaluate_nurbs_surface_jet` 与 `NurbsSurfaceJet` 返回原生 UV 域的一二阶微分；`nurbs_differential::evaluate_nurbs_surface_point` 是 checked 点求值入口。 | [源码](src/nurbs_differential.rs) |
| 主曲率与质量 | `SurfaceAnalysis` 使用共享解析 jet 和 Eigen2；返回成对有向主曲率/三维方向、第一/第二基本形式。`evaluate_surface_quality` 给出采样半径统计。 | [源码](src/analysis.rs) |
| 边界构造/连续性 | `build_boundary_surface` 按四边约束生成 NURBS 控制网并报告实际 G0/G1/G2 验证结果；`analyze_surface_continuity` 保留采样和容差。 | [源码](src/boundary_surface.rs) |
| 三角有理曲面 | `RationalTriangularBezierSurface`、边界 jet、子三角、平坦度/Jacobian 证书和投影选项。 | [源码](src/triangular_bezier.rs) |
| 裁剪 | `TrimmedSurface`、`TrimLoop`、`TrimCurve`、`TrimError` 管理参数域裁剪数据；不等价于任意实体布尔。 | [源码](src/trimmed.rs) |
| 有限求交 | `intersection` 有曲线/射线局部精化、曲面分支追踪和 `discover_surface_intersections`；终止/未决由报告表达。 | [源码](src/intersection.rs) |

## 适用边界

- 曲率法向为 U×V；曲率单位为长度倒数。脐点或谱间隙不足时 `PrincipalDirectionStatus::Indeterminate` 明确表示方向不唯一。奇异度量、谱失败和范围错误返回 Result。
- 解析计算保留内部 f64 jet；公开 f32 微分结果窄化不可表示时拒绝。`SurfaceQuality` 是离散采样统计，最紧半径按 1/max(|k1|,|k2|)，不是连续全域曲率界。
- `offset_surface` 是控制网沿采样法向的近似偏移，仅平面等特例精确等距；不是通用精确偏置曲面或自交修复器。
- `SurfaceOperations` 旧面积/包围盒/最近点入口仍是采样或局部搜索，部分在 [0,1] 采样；不能把 checked jet 的原生 UV 合同自动扩展给全部旧入口。
- 有限交线发现/追踪保留未决与参数分辨率边界，不保证任意曲面的所有分支。网格细分属于 rcmg-mesh；本库无旧文档所列通用 SDF/等值面模块。

## Rust、FFI 与 Web

Rust：上述接口有真实实现与定向回归；默认 std，可关闭自身 std 声明但全依赖 no_std 须另核。FFI/Web：当前七个 JS 导出没有通用曲面接口；Rust WASM 编译不能替代曲面浏览器编辑/求交演示验收。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[曲率解析合同](tests/curvature_contract.rs)、[极端参数域精度](tests/curvature_parameter_precision_contract.rs)、[求交真实残差](tests/surface_published_residual.rs)、[原生偏移边界](tests/native_offset_contract.rs)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。

## 采样行位移 / Sample-row displacement

`displace_sample_rows(&positions, &displacements, max_records, control)` 直接借用原 `XYZ<f32/f64>` 行。
位移自带长度（Xor为m）；法向位移由调用方显式准备 `normal * distance`，倍率无量纲。
行可不等长或为空，但两侧每行点数必须相同；数量不匹配、非有限值、范围溢出、非零位移完全丢失、
累计记录预算和取消均明确返回错误，不产生部分成功。预算包含空行记录与所有点记录，不是字节上限。
输出保持原顺序、不改作者；零位移保持原坐标位模式。本操作不构造拓扑，不代表连续曲面的等距偏移。
旧 `rcmg_algo::OffsetSurface/offset_surface` 已删除；没有转发层。原数量截断反例迁入
[八项合同](tests/sample_displacement_contract.rs)。参数曲面近似 `operations::offset_surface` 是另一输入语义，保留原边界。

Borrowed native-scalar rows and displacement vectors share a frame and length unit. Exact shapes,
finite values, representability, cumulative row/point records and cancellation are checked.
Failures never return a truncated successful grid. This operation neither reconstructs topology nor certifies an offset surface.
