# 安全问题 / Security

安全维护范围为当前主分支和最新实际发布版本；源码中的版本字段不证明注册包已经发布。
不承诺固定响应时限，也不把依赖扫描等同代码安全证明。

普通错误请在[Issues](https://github.com/yszhao91/rcmg/issues)附版本/提交、目标、features、
最小输入、单位、容差、预算和原始结果。安全敏感问题请先使用仓库启用的私密漏洞报告；
若入口不可用，先提交不含利用细节或敏感数据的联络请求，不公开凭据。

## 输入与执行边界

- 各Owner的合法域、精度、容量/工作预算和未解决状态分别适用；预算不自动保证毫秒
  时间、进程总内存或可中断性。不要把未解决报告当作无交、成功或安全证书。
- 宿主应限制外部文件、数组和请求规模；文件/FFI适配不等于通用不可信内容沙箱。
  GPU、脚本与原生扩展仍遵守各自平台合同。未实现的CUDA/CANN后端明确拒绝操作；
  真实WGPU接口的存在也不能替代设备计算和浏览器验收。
- Python/NumPy转换目前包含复制；可选依赖编译与实际运行分别验证。完整库的WASM
  编译不意味着全部算法已有正式JS绑定，亦不证明所有浏览器/设备性能。

## 依赖审查

发行记录保存实际锁文件、RustSec数据库提交、工具身份和原始结果；不隐藏失败或
批量忽略公告。已修复版本下限写入实际依赖合同，固定制品再检查。
当前仍有需跟踪的维护状态提示：CAD序列化的bincode1.3、serde_yaml所用unsafe-libyaml，
及可选GPU依赖中的paste。这些是维护提示，不能写成“没有风险”；也不能未经格式/
消费者回归就改写已有二进制身份。后续替换须由原Owner保留或显式迁移格式合同。

*Report reproducible non-sensitive issues with the exact revision, platform, features,
input, units and budgets. Use private vulnerability reporting when available; otherwise
request a private contact without publishing exploitation details or credentials.
The current main branch and latest actual release are the maintenance scope, without a
guaranteed response time. Dependency scans are not a security proof. Input and resource
limits remain the host's responsibility. Known maintenance notices are tracked rather
than silently suppressed; wire-format migrations require their own compatibility tests.*
