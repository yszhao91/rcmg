# rcmg-bim

提供简化建筑构件、工程量、空间关系与有限 IFC STEP 文本读写。适合组织领域元数据和规则尺寸，不是完整 IFC 几何/属性关系图导入器。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L6-extensions/rcmg-bim.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 最小调用

```rust
use rcmg_bim::{QuantityItem, QuantitySummary};
let mut quantities = QuantitySummary::new();
quantities.add_item(QuantityItem::volume("wall-1".into(), "墙".into(), 2.5));
assert_eq!(quantities.items().len(), 1);
```

`volume` 的值按 m³；调用前须完成统一单位换算。

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| 构件数据 | `IfcEntity`、`IfcEntityType`、`IfcWall/Column/Beam/Slab/Door/Window` | 身份、位姿、规则尺寸与面积/体积公式 | [源码](src/ifc.rs) |
| 有限文本交换 | `IfcParser`、`IfcExporter`、`IfcParseError` | 逐行 STEP 实体读取及简化实体导出 | [源码](src/ifc_io.rs) |
| 工程量 | `QuantityItem/Type/Summary`、`MaterialCalculator` | 长度/面积/体积/数量汇总与材料计算 | [源码](src/quantity.rs) |
| 空间关系 | `SpatialRelationManager`、`SpatialRelationType`、`BoundingBox` | 有向构件关系、关系检索和轴对齐包围盒计算 | [源码](src/spatial.rs) |

## 输入、结果与能力边界

- `IfcParser::parse_str` 当前只转换 IFCWALL、IFCCOLUMN、IFCBEAM、IFCSLAB；解析所得实体位置为零、旋转为单位值，未追踪 placement、representation、几何或属性引用。其他实体类型被忽略。
- 解析按行识别以 `#` 开头的实体；字段布局是当前实现的简化合同，不能宣称支持任意标准 IFC 文件、完整 IFC2x3/IFC4、全部多行字符串与关系图。
- `IfcWall` 等结构是规则构件尺寸模型；面积/体积公式不自动扣除任意布尔孔洞、裁剪或复杂曲面。工程几何应由 CAD/Topo/Geometry 对应 Owner 计算。
- `QuantityItem::length/area/volume` 使用 m、m²、m³；数量汇总按类型累加，不自动解析自定义单位字符串并换算。不同单位必须在输入边界统一。
- 空间关系表和 AABB 相交是元数据/宽相工具，不是 BIM 碰撞合规检查、法规审核或完整几何语义推理。

## 示例与平台

当前统一目录没有 BIM 独立 example、IFC 真实工程模型演示或 JS 入口。已有构件和工程量 API 可用；要展示真实建筑模型，需要额外准备受支持交换数据及几何适配。

默认 `std`；文件 I/O 方法在 `std` 下启用，字符串解析与数据结构是独立入口。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。
