# RCMG 架构门禁

该工具检查所有内部 crate 是否满足 RCMG 的模块边界、能力所有权和单向依赖规则。

规则只定义在 `rcmg::architecture`。检查器不保存第二份层级表，避免源码、文档和 CI
规则漂移。

从独立RCMG仓库根运行。工具有自己的workspace和锁，首次先生成锁；完整Xor宿主
按其统一target与构建前空间核对策略运行`rcmg/scripts/check_deps/Cargo.toml`，不另建target。

```bash
cargo generate-lockfile --manifest-path scripts/check_deps/Cargo.toml
CARGO_INCREMENTAL=0 cargo run --locked --manifest-path scripts/check_deps/Cargo.toml --target-dir target
```

失败条件：

- crate 没有登记边界，或登记的 crate 不存在。
- 某个能力没有唯一 owner，或 owner 不存在。
- 非 owner crate 重新声明受保护的具体基础结构。
- 非 owner crate 通过公共重导出泄漏具体基础结构后端。
- 依赖方向违反分层规则。
- 内部依赖图存在环。

新增通用算法时，先在 `rcmg::architecture::CAPABILITY_BOUNDARIES` 登记唯一 owner，
具体基础结构同时登记到 `IMPLEMENTATION_SURFACE_BOUNDARIES`，再在 owner crate 实现并从
根门面导出。领域 crate 只能提供语义适配、能力接口和参数装配。
