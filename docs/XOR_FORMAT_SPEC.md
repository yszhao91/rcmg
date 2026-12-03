# XOR 文件格式规范

**版本**: 1.0.0  
**日期**: 2026-01  
**状态**: Draft

## 概述

XOR 是 rcmg-cad 的原生文件格式，用于保存参数化 CAD 模型的完整信息，包括几何数据、特征历史树、参数表和依赖关系。

### 格式变体

XOR 格式提供三种编码方式：

| 格式 | 扩展名 | 编码 | 特点 | 适用场景 |
|------|--------|------|------|----------|
| **XOR Binary** | `.xor` | Bincode | 紧凑、快速 | 生产环境、大型模型 |
| **XOR YAML** | `.xory` | YAML | 人类可读、版本控制友好 | 协作开发、配置管理 |
| **XOR JSON** | `.xorj` | JSON | Web 友好、工具链丰富 | Web 应用、API 交互 |

## 文件结构

### 顶层结构

```yaml
version: "1.0.0"           # 格式版本（必需）
metadata:                  # 文档元数据（必需）
  name: "MyPart"
  created_at: "2026-01-15T10:30:00Z"
  modified_at: "2026-01-15T14:20:00Z"
  author: "John Doe"
  description: "Mechanical part for assembly X"
  units: "mm"              # 单位系统：mm, cm, m, inch, ft
  custom_properties:       # 自定义属性（可选）
    project: "ProjectX"
    revision: "A"
    material: "Steel"

parameters: []             # 参数表（数组）
features: []               # 特征列表（数组）
dependencies: []           # 依赖关系（数组）
```

### 元数据 (Metadata)

文档的基本信息和属性。

**字段说明**:

- `name` (string, 必需): 文档名称
- `created_at` (string, 必需): 创建时间，ISO 8601 格式
- `modified_at` (string, 必需): 最后修改时间，ISO 8601 格式
- `author` (string, 可选): 作者名称
- `description` (string, 可选): 文档描述
- `units` (string, 必需): 单位系统
  - 支持的单位: `mm`, `cm`, `m`, `km`, `inch`, `ft`, `yard`, `mile`
- `custom_properties` (object, 可选): 自定义键值对

**示例**:

```yaml
metadata:
  name: "Gear Housing"
  created_at: "2026-01-15T10:30:00Z"
  modified_at: "2026-01-15T14:20:00Z"
  author: "Engineering Team"
  description: "Housing for planetary gear assembly"
  units: "mm"
  custom_properties:
    part_number: "GH-2024-001"
    material: "Aluminum 6061-T6"
    finish: "Anodized"
    weight_kg: "0.245"
```

### 参数表 (Parameters)

参数是可以在特征中引用的命名值，支持参数化建模。

**字段说明**:

- `id` (string, 必需): 参数唯一标识符
- `name` (string, 必需): 参数名称（用户可读）
- `value` (object, 必需): 参数值（类型化）
- `description` (string, 可选): 参数描述

**参数值类型**:

```yaml
# 浮点数
value:
  type: Float
  value: 3.14159

# 整数
value:
  type: Integer
  value: 42

# 布尔值
value:
  type: Boolean
  value: true

# 字符串
value:
  type: String
  value: "M8x1.25"
```

**完整示例**:

```yaml
parameters:
  - id: "param_001"
    name: "base_diameter"
    value:
      type: Float
      value: 50.0
    description: "Base cylinder diameter in mm"
  
  - id: "param_002"
    name: "height"
    value:
      type: Float
      value: 100.0
    description: "Total height of the part"
  
  - id: "param_003"
    name: "hole_count"
    value:
      type: Integer
      value: 6
    description: "Number of mounting holes"
  
  - id: "param_004"
    name: "threaded"
    value:
      type: Boolean
      value: true
    description: "Whether holes are threaded"
```

### 特征 (Features)

特征是参数化建模的基本单元，代表一个建模操作（如拉伸、旋转、倒角等）。

**字段说明**:

- `id` (string, 必需): 特征唯一标识符
- `feature_type` (string, 必需): 特征类型
- `name` (string, 可选): 特征名称（用户可读）
- `state` (enum, 必需): 特征状态
- `parameters` (object, 必需): 特征参数
- `geometry` (object, 可选): 几何缓存数据

**特征类型**:

- `extrude`: 拉伸
- `revolve`: 旋转
- `sweep`: 扫掠
- `loft`: 放样
- `fillet`: 圆角
- `chamfer`: 倒角
- `hole`: 孔
- `shell`: 抽壳
- `draft`: 拔模
- `pattern`: 阵列

**特征状态**:

```yaml
# 有效状态
state: Valid

# 无效状态（需要重新计算）
state: Invalid

# 抑制状态（暂时禁用）
state: Suppressed

# 错误状态
state:
  Error:
    message: "Invalid parameter: distance must be positive"
```

**特征参数类型**:

```yaml
# 常量值
parameters:
  distance:
    type: Constant
    value: 50.0

# 参数引用
parameters:
  distance:
    type: Parameter
    id: "param_002"

# 表达式
parameters:
  distance:
    type: Expression
    expr:
      op: Multiply
      left:
        op: Parameter
        id: "param_002"
      right:
        op: Constant
        value: 2.0
```

**完整示例**:

```yaml
features:
  - id: "feat_001"
    feature_type: "extrude"
    name: "Base Cylinder"
    state: Valid
    parameters:
      sketch_id:
        type: Constant
        value: "sketch_001"
      distance:
        type: Parameter
        id: "param_002"
      direction:
        type: Constant
        value: [0.0, 0.0, 1.0]
    geometry:
      geometry_type: "solid"
      vertices: [[0.0, 0.0, 0.0], ...]
      faces: [[0, 1, 2], ...]
      bounding_box:
        min: [-25.0, -25.0, 0.0]
        max: [25.0, 25.0, 100.0]

  - id: "feat_002"
    feature_type: "fillet"
    name: "Edge Fillet"
    state: Valid
    parameters:
      radius:
        type: Expression
        expr:
          op: Divide
          left:
            op: Parameter
            id: "param_001"
          right:
            op: Constant
            value: 10.0
      edges:
        type: Constant
        value: ["edge_001", "edge_002"]
```

### 表达式 (Expressions)

表达式用于定义参数之间的数学关系。

**支持的操作**:

| 操作 | 说明 | 示例 |
|------|------|------|
| `Constant` | 常量 | `{ op: Constant, value: 3.14 }` |
| `Parameter` | 参数引用 | `{ op: Parameter, id: "param_001" }` |
| `Add` | 加法 | `{ op: Add, left: {...}, right: {...} }` |
| `Subtract` | 减法 | `{ op: Subtract, left: {...}, right: {...} }` |
| `Multiply` | 乘法 | `{ op: Multiply, left: {...}, right: {...} }` |
| `Divide` | 除法 | `{ op: Divide, left: {...}, right: {...} }` |
| `Power` | 幂运算 | `{ op: Power, base: {...}, exponent: {...} }` |
| `Negate` | 取负 | `{ op: Negate, expr: {...} }` |
| `Sin` | 正弦 | `{ op: Sin, expr: {...} }` |
| `Cos` | 余弦 | `{ op: Cos, expr: {...} }` |
| `Tan` | 正切 | `{ op: Tan, expr: {...} }` |
| `Sqrt` | 平方根 | `{ op: Sqrt, expr: {...} }` |
| `Abs` | 绝对值 | `{ op: Abs, expr: {...} }` |

**复杂表达式示例**:

```yaml
# 表达式: sqrt(param_001^2 + param_002^2)
expr:
  op: Sqrt
  expr:
    op: Add
    left:
      op: Power
      base:
        op: Parameter
        id: "param_001"
      exponent:
        op: Constant
        value: 2.0
    right:
      op: Power
      base:
        op: Parameter
        id: "param_002"
      exponent:
        op: Constant
        value: 2.0

# 表达式: 2 * pi * radius
expr:
  op: Multiply
  left:
    op: Multiply
    left:
      op: Constant
      value: 2.0
    right:
      op: Constant
      value: 3.14159265359
  right:
    op: Parameter
    id: "radius"
```

### 依赖关系 (Dependencies)

依赖关系定义特征之间的计算顺序。

**字段说明**:

- `from` (string, 必需): 依赖源特征 ID
- `to` (string, 必需): 依赖目标特征 ID

**语义**: 特征 `from` 依赖于特征 `to`，因此 `to` 必须在 `from` 之前计算。

**示例**:

```yaml
dependencies:
  - from: "feat_002"  # Fillet 依赖于 Extrude
    to: "feat_001"
  
  - from: "feat_003"  # Hole 依赖于 Fillet
    to: "feat_002"
  
  - from: "feat_004"  # Pattern 依赖于 Hole
    to: "feat_003"
```

**依赖图可视化**:

```
feat_001 (Extrude)
    ↓
feat_002 (Fillet)
    ↓
feat_003 (Hole)
    ↓
feat_004 (Pattern)
```

### 几何缓存 (Geometry Cache)

可选的几何数据缓存，用于加速加载。

**字段说明**:

- `geometry_type` (string, 必需): 几何类型（`solid`, `surface`, `wireframe`）
- `vertices` (array, 必需): 顶点坐标数组 `[[x, y, z], ...]`
- `faces` (array, 必需): 三角形面索引 `[[i0, i1, i2], ...]`
- `bounding_box` (object, 可选): 边界框

**示例**:

```yaml
geometry:
  geometry_type: "solid"
  vertices:
    - [0.0, 0.0, 0.0]
    - [10.0, 0.0, 0.0]
    - [10.0, 10.0, 0.0]
    - [0.0, 10.0, 0.0]
    - [0.0, 0.0, 5.0]
    - [10.0, 0.0, 5.0]
    - [10.0, 10.0, 5.0]
    - [0.0, 10.0, 5.0]
  faces:
    - [0, 1, 2]
    - [0, 2, 3]
    - [4, 5, 6]
    - [4, 6, 7]
    # ... 更多面
  bounding_box:
    min: [0.0, 0.0, 0.0]
    max: [10.0, 10.0, 5.0]
```

## 完整示例

### 简单圆柱体

```yaml
version: "1.0.0"
metadata:
  name: "Simple Cylinder"
  created_at: "2026-01-15T10:00:00Z"
  modified_at: "2026-01-15T10:00:00Z"
  author: "CAD User"
  description: "A simple parametric cylinder"
  units: "mm"
  custom_properties: {}

parameters:
  - id: "p1"
    name: "diameter"
    value:
      type: Float
      value: 50.0
    description: "Cylinder diameter"
  
  - id: "p2"
    name: "height"
    value:
      type: Float
      value: 100.0
    description: "Cylinder height"

features:
  - id: "f1"
    feature_type: "extrude"
    name: "Cylinder Body"
    state: Valid
    parameters:
      distance:
        type: Parameter
        id: "p2"

dependencies: []
```

### 复杂零件（带表达式和依赖）

```yaml
version: "1.0.0"
metadata:
  name: "Gear Housing"
  created_at: "2026-01-15T10:00:00Z"
  modified_at: "2026-01-15T15:30:00Z"
  author: "Engineering Team"
  description: "Parametric gear housing with mounting holes"
  units: "mm"
  custom_properties:
    part_number: "GH-001"
    material: "Aluminum"

parameters:
  - id: "p1"
    name: "outer_diameter"
    value:
      type: Float
      value: 80.0
  
  - id: "p2"
    name: "wall_thickness"
    value:
      type: Float
      value: 5.0
  
  - id: "p3"
    name: "height"
    value:
      type: Float
      value: 60.0
  
  - id: "p4"
    name: "fillet_radius"
    value:
      type: Float
      value: 3.0

features:
  - id: "f1"
    feature_type: "extrude"
    name: "Main Body"
    state: Valid
    parameters:
      distance:
        type: Parameter
        id: "p3"
  
  - id: "f2"
    feature_type: "shell"
    name: "Hollow Interior"
    state: Valid
    parameters:
      thickness:
        type: Parameter
        id: "p2"
  
  - id: "f3"
    feature_type: "fillet"
    name: "Edge Fillets"
    state: Valid
    parameters:
      radius:
        type: Parameter
        id: "p4"
  
  - id: "f4"
    feature_type: "hole"
    name: "Mounting Holes"
    state: Valid
    parameters:
      diameter:
        type: Expression
        expr:
          op: Divide
          left:
            op: Parameter
            id: "p1"
          right:
            op: Constant
            value: 10.0
      depth:
        type: Parameter
        id: "p2"

dependencies:
  - from: "f2"
    to: "f1"
  - from: "f3"
    to: "f2"
  - from: "f4"
    to: "f3"
```

## 版本兼容性

### 版本号格式

遵循语义化版本 (Semantic Versioning): `MAJOR.MINOR.PATCH`

- **MAJOR**: 不兼容的格式变更
- **MINOR**: 向后兼容的功能添加
- **PATCH**: 向后兼容的问题修复

### 兼容性规则

1. **向后兼容**: 新版本软件必须能读取旧版本文件
2. **向前兼容**: 旧版本软件应能读取新版本文件（忽略未知字段）
3. **版本检查**: 读取文件时检查 `version` 字段
4. **降级保存**: 可选择保存为旧版本格式

### 版本历史

| 版本 | 日期 | 变更说明 |
|------|------|----------|
| 1.0.0 | 2026-01 | 初始版本 |

## 最佳实践

### 文件命名

```
<part_name>.<format>
```

示例:
- `gear_housing.xor` - 二进制格式
- `gear_housing.xory` - YAML 格式
- `gear_housing.xorj` - JSON 格式

### 格式选择指南

**使用 .xor (二进制)**:
- ✅ 生产环境
- ✅ 大型模型（>10MB）
- ✅ 性能关键场景
- ❌ 版本控制
- ❌ 人工编辑

**使用 .xory (YAML)**:
- ✅ 版本控制（Git）
- ✅ 代码审查
- ✅ 配置文件
- ✅ 人工编辑
- ❌ 大型文件
- ❌ 性能关键

**使用 .xorj (JSON)**:
- ✅ Web 应用
- ✅ API 交互
- ✅ JavaScript 生态
- ✅ 调试和测试
- ❌ 大型文件
- ❌ 人工编辑（相比 YAML）

### 参数命名约定

```yaml
# 推荐：使用 snake_case
parameters:
  - name: "outer_diameter"
  - name: "wall_thickness"
  - name: "mounting_hole_count"

# 避免：使用空格或特殊字符
parameters:
  - name: "Outer Diameter"  # 不推荐
  - name: "wall-thickness"  # 不推荐
```

### 特征命名约定

```yaml
# 推荐：描述性名称
features:
  - name: "Main Body Extrusion"
  - name: "Top Face Fillet"
  - name: "Mounting Holes Pattern"

# 避免：通用名称
features:
  - name: "Extrude1"  # 不推荐
  - name: "Feature2"  # 不推荐
```

### 单位一致性

```yaml
# 推荐：在元数据中明确声明单位
metadata:
  units: "mm"

# 所有参数值使用相同单位
parameters:
  - name: "diameter"
    value:
      type: Float
      value: 50.0  # mm
  - name: "height"
    value:
      type: Float
      value: 100.0  # mm
```

## 错误处理

### 常见错误

**1. 版本不匹配**

```yaml
# 错误示例
version: "2.0.0"  # 软件只支持 1.x

# 错误信息
Error: Version mismatch
  Expected: 1.x.x
  Found: 2.0.0
```

**2. 重复 ID**

```yaml
# 错误示例
parameters:
  - id: "p1"
    name: "diameter"
  - id: "p1"  # 重复 ID
    name: "height"

# 错误信息
Error: Duplicate parameter ID: p1
```

**3. 无效依赖**

```yaml
# 错误示例
dependencies:
  - from: "f2"
    to: "f999"  # 不存在的特征

# 错误信息
Error: Invalid dependency: feature f999 not found
```

**4. 循环依赖**

```yaml
# 错误示例
dependencies:
  - from: "f1"
    to: "f2"
  - from: "f2"
    to: "f1"  # 循环依赖

# 错误信息
Error: Circular dependency detected: f1 -> f2 -> f1
```

### 验证清单

加载文件时应执行以下验证：

- [ ] 版本号有效且兼容
- [ ] 所有必需字段存在
- [ ] 参数 ID 唯一
- [ ] 特征 ID 唯一
- [ ] 依赖关系引用有效特征
- [ ] 无循环依赖
- [ ] 参数值类型正确
- [ ] 表达式语法正确

## 扩展性

### 自定义特征类型

可以通过 `feature_type` 字段添加自定义特征：

```yaml
features:
  - id: "f_custom"
    feature_type: "custom:my_feature"  # 使用命名空间
    name: "My Custom Feature"
    state: Valid
    parameters:
      custom_param:
        type: Constant
        value: 42.0
```

### 自定义属性

使用 `custom_properties` 添加元数据：

```yaml
metadata:
  custom_properties:
    # 制造信息
    manufacturing_process: "CNC Milling"
    tolerance_class: "IT7"
    surface_finish: "Ra 1.6"
    
    # 项目管理
    project_code: "PRJ-2026-001"
    cost_center: "ENG-MECH"
    approval_status: "Pending"
    
    # 技术规范
    standard: "ISO 2768-m"
    material_spec: "EN AW-6061 T6"
    heat_treatment: "T6"
```

## 工具支持

### 命令行工具

```bash
# 格式转换
xor-convert input.xor output.xory

# 格式验证
xor-validate model.xory

# 信息查看
xor-info model.xor

# 压缩优化
xor-optimize --remove-geometry input.xory output.xory
```

### 编程接口

```rust
use rcmg_cad::serialization::{XorWriter, XorReader, XorFormat};

// 保存文档
let writer = XorWriter::new(XorFormat::Yaml);
let bytes = writer.write_to_bytes(&document)?;
std::fs::write("model.xory", bytes)?;

// 加载文档
let reader = XorReader::new(XorFormat::Yaml);
let bytes = std::fs::read("model.xory")?;
let document = reader.read_from_bytes(&bytes)?;
```

## 参考资料

- [STEP ISO 10303](https://www.iso.org/standard/63141.html) - 工业标准参考
- [IGES 5.3 Specification](https://www.nist.gov/publications/iges-53) - 传统格式参考
- [Semantic Versioning](https://semver.org/) - 版本号规范
- [YAML 1.2 Specification](https://yaml.org/spec/1.2/) - YAML 语法
- [JSON Schema](https://json-schema.org/) - JSON 验证

## 附录

### A. 完整 JSON Schema

参见 `xor-schema.json` 文件。

### B. 示例文件集

参见 `examples/` 目录：
- `simple_cylinder.xory` - 简单圆柱体
- `gear_housing.xory` - 复杂零件
- `parametric_bracket.xory` - 参数化支架
- `assembly.xory` - 装配体示例

### C. 迁移指南

从其他格式迁移到 XOR：
- STEP → XOR: 参见 `docs/migration/step_to_xor.md`
- IGES → XOR: 参见 `docs/migration/iges_to_xor.md`
- FreeCAD → XOR: 参见 `docs/migration/freecad_to_xor.md`

---

**文档维护**: 本文档随 rcmg-cad 版本更新而更新。  
**反馈**: 请在 GitHub Issues 提交问题和建议。
