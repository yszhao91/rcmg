# rcmg-bim

建筑信息模型库 - 提供 BIM 数据处理和分析功能。

## 功能特性

- **IFC 解析** - 读取和写入 IFC 文件
- **几何提取** - 从 BIM 模型提取几何信息
- **空间分析** - 房间识别、连通性分析
- **碰撞检测** - 构件碰撞检测
- **数量统计** - 材料数量、面积、体积
- **可视化** - 3D 模型渲染

## 快速开始

```rust
use rcmg_bim::{IFCParser, Building};

// 解析 IFC 文件
let parser = IFCParser::new();
let building = parser.parse("model.ifc")?;

// 提取几何
let geometries = building.extract_geometries();

// 空间分析
let rooms = building.find_rooms();
```

## 依赖关系

- `rcmg-core` - 核心数学类型
- `rcmg-geometry` - 几何类型
- `rcmg-mesh` - 网格处理

## 参考资料

- [IFC Specification](https://www.buildingsmart.org/standards/bsi-standards/industry-foundation-classes/)
- [BIM Handbook](https://www.wiley.com/en-us/BIM+Handbook)
