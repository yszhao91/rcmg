# 示例目录 / Example directory

**[双孔管廊 · 四视图联动对照 / Sweep comparison](https://yszhao91.github.io/rcmg/demos/sweep-comparison/)**　同一条空间折线上的外圆角、相切弯道、混合接头与尖角。

每个算法入口有独立页面；复杂 showcase 的具名输入情形也分别打开，不藏在一个综合例子的下拉菜单中。六个正式 FFI 算法页保留各自的预设选择。先选单项算法，再改参数检查结果；综合流程和Rust源码有独立分类。

Each algorithm entry has its own page. Named showcase inputs have separate pages; the six formal FFI pages keep their own preset pickers. Start with atomic algorithms; integrated workflows and Rust source examples have distinct categories. Each input scenario reuses its original kernel and does not count as another algorithm.

案例页先显示图形、关键数值与常用参数；完整输入、种子重放、操作步骤、原始数据和调用代码仍保留。成功返回不等于通过正确性或性能验证；用残差、目标尺寸、体积与拓扑等本例指标核对，异常输入可以修改后重试。

The demo puts the visual result and common controls first. Complete input, seed replay, operation steps, raw data and runnable code remain available. A returned result is not a correctness or performance certificate: inspect case-specific residuals, dimensions, volume and topology, and retry rejected input after editing it.

[阅读顺序与接入](START_HERE.md) · [综合流程](/workflows) · [查看验证记录](examples/README.md)

<ExampleDirectory />
