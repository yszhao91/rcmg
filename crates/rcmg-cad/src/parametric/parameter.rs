//! 参数系统
//!
//! 提供参数定义、参数值和参数表达式。

use alloc::string::String;
use core::fmt;

/// 参数 ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ParameterId(pub u64);

impl ParameterId {
    /// 创建新的参数 ID
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

/// 参数值
#[derive(Debug, Clone, PartialEq)]
pub enum ParameterValue {
    /// 浮点数
    Float(f64),
    /// 整数
    Integer(i64),
    /// 布尔值
    Boolean(bool),
    /// 字符串
    String(String),
}

impl ParameterValue {
    /// 转换为 f64
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Float(v) => Some(*v),
            Self::Integer(v) => Some(*v as f64),
            _ => None,
        }
    }

    /// 转换为 i64
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Integer(v) => Some(*v),
            Self::Float(v) => Some(*v as i64),
            _ => None,
        }
    }

    /// 转换为 bool
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Boolean(v) => Some(*v),
            _ => None,
        }
    }

    /// 转换为字符串
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(v) => Some(v),
            _ => None,
        }
    }
}

impl fmt::Display for ParameterValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Float(v) => write!(f, "{}", v),
            Self::Integer(v) => write!(f, "{}", v),
            Self::Boolean(v) => write!(f, "{}", v),
            Self::String(v) => write!(f, "\"{}\"", v),
        }
    }
}

/// 参数
#[derive(Debug, Clone)]
pub struct Parameter {
    /// 参数 ID
    pub id: ParameterId,
    /// 参数名称
    pub name: String,
    /// 参数值
    pub value: ParameterValue,
    /// 参数描述
    pub description: Option<String>,
    /// 是否可编辑
    pub editable: bool,
}

impl Parameter {
    /// 创建新参数
    pub fn new(id: ParameterId, name: String, value: ParameterValue) -> Self {
        Self {
            id,
            name,
            value,
            description: None,
            editable: true,
        }
    }

    /// 创建浮点参数
    pub fn float(id: ParameterId, name: String, value: f64) -> Self {
        Self::new(id, name, ParameterValue::Float(value))
    }

    /// 创建整数参数
    pub fn integer(id: ParameterId, name: String, value: i64) -> Self {
        Self::new(id, name, ParameterValue::Integer(value))
    }

    /// 创建布尔参数
    pub fn boolean(id: ParameterId, name: String, value: bool) -> Self {
        Self::new(id, name, ParameterValue::Boolean(value))
    }

    /// 创建字符串参数
    pub fn string(id: ParameterId, name: String, value: String) -> Self {
        Self::new(id, name, ParameterValue::String(value))
    }

    /// 设置描述
    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    /// 设置是否可编辑
    pub fn with_editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    /// 更新参数值
    pub fn set_value(&mut self, value: ParameterValue) {
        self.value = value;
    }
}

/// 参数表（管理所有参数）
#[derive(Debug, Clone)]
pub struct ParameterTable {
    /// 参数列表
    parameters: alloc::vec::Vec<Parameter>,
    /// 下一个参数 ID
    next_id: u64,
}

impl ParameterTable {
    /// 创建新的参数表
    pub fn new() -> Self {
        Self {
            parameters: alloc::vec::Vec::new(),
            next_id: 1,
        }
    }

    /// 添加参数
    pub fn add(&mut self, mut parameter: Parameter) -> ParameterId {
        let id = ParameterId::new(self.next_id);
        self.next_id += 1;
        parameter.id = id;
        self.parameters.push(parameter);
        id
    }

    /// 创建并添加浮点参数
    pub fn add_float(&mut self, name: String, value: f64) -> ParameterId {
        let id = ParameterId::new(self.next_id);
        self.next_id += 1;
        self.parameters.push(Parameter::float(id, name, value));
        id
    }

    /// 创建并添加整数参数
    pub fn add_integer(&mut self, name: String, value: i64) -> ParameterId {
        let id = ParameterId::new(self.next_id);
        self.next_id += 1;
        self.parameters.push(Parameter::integer(id, name, value));
        id
    }

    /// 获取参数
    pub fn get(&self, id: ParameterId) -> Option<&Parameter> {
        self.parameters.iter().find(|p| p.id == id)
    }

    /// 获取可变参数
    pub fn get_mut(&mut self, id: ParameterId) -> Option<&mut Parameter> {
        self.parameters.iter_mut().find(|p| p.id == id)
    }

    /// 通过名称查找参数
    pub fn find_by_name(&self, name: &str) -> Option<&Parameter> {
        self.parameters.iter().find(|p| p.name == name)
    }

    /// 更新参数值
    pub fn set_value(&mut self, id: ParameterId, value: ParameterValue) -> bool {
        if let Some(param) = self.get_mut(id) {
            param.set_value(value);
            true
        } else {
            false
        }
    }

    /// 获取所有参数
    pub fn all(&self) -> &[Parameter] {
        &self.parameters
    }

    /// 删除参数
    pub fn remove(&mut self, id: ParameterId) -> bool {
        if let Some(pos) = self.parameters.iter().position(|p| p.id == id) {
            self.parameters.remove(pos);
            true
        } else {
            false
        }
    }

    /// 获取所有参数的迭代器
    pub fn iter(&self) -> impl Iterator<Item = &Parameter> {
        self.parameters.iter()
    }

    /// 获取参数数量
    pub fn len(&self) -> usize {
        self.parameters.len()
    }

    /// 是否为空
    pub fn is_empty(&self) -> bool {
        self.parameters.is_empty()
    }
}

impl Default for ParameterTable {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parameter_value_conversion() {
        let float_val = ParameterValue::Float(core::f64::consts::PI);
        assert_eq!(float_val.as_f64(), Some(core::f64::consts::PI));

        let int_val = ParameterValue::Integer(42);
        assert_eq!(int_val.as_i64(), Some(42));
        assert_eq!(int_val.as_f64(), Some(42.0));

        let bool_val = ParameterValue::Boolean(true);
        assert_eq!(bool_val.as_bool(), Some(true));
    }

    #[test]
    fn test_parameter_creation() {
        let param = Parameter::float(ParameterId(1), "width".into(), 10.0);
        assert_eq!(param.name, "width");
        assert_eq!(param.value.as_f64(), Some(10.0));
        assert!(param.editable);
    }

    #[test]
    fn test_parameter_table() {
        let mut table = ParameterTable::new();

        let id1 = table.add_float("width".into(), 10.0);
        let id2 = table.add_integer("count".into(), 5);

        assert_eq!(table.get(id1).unwrap().value.as_f64(), Some(10.0));
        assert_eq!(table.get(id2).unwrap().value.as_i64(), Some(5));

        table.set_value(id1, ParameterValue::Float(20.0));
        assert_eq!(table.get(id1).unwrap().value.as_f64(), Some(20.0));
    }

    #[test]
    fn test_parameter_table_find_by_name() {
        let mut table = ParameterTable::new();
        table.add_float("width".into(), 10.0);

        let param = table.find_by_name("width");
        assert!(param.is_some());
        assert_eq!(param.unwrap().value.as_f64(), Some(10.0));
    }

    #[test]
    fn test_parameter_table_remove() {
        let mut table = ParameterTable::new();
        let id = table.add_float("width".into(), 10.0);

        assert!(table.remove(id));
        assert!(table.get(id).is_none());
    }
}
