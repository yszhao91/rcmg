# rcmg-spatial

空间数据结构与算法模块，按查询语义、数据分布、更新模式和生命周期选择后端。

## 功能模块

- 包围体层次、度量邻域、正交范围和动态宽相
- 空间分割、点定位、参数域、空间排序和时空加速
- 超大模型的分页、分块与流式层次路线图

## 示例

```
use rcmg_geometry::AABB;
use rcmg_core::XYZ;

let aabb = AABB::from_min_max(
    XYZ::new(-1.0, -1.0, -1.0),
    XYZ::new(1.0, 1.0, 1.0),
);

let point = XYZ::new(0.5, 0.5, 0.5);
assert!(aabb.contains_point(point));
```
