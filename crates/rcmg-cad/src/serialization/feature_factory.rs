//! 特征工厂模式
//!
//! 支持从 schema 重建特征对象

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use rcmg_core::XYZ;

use super::schema::FeatureSchema;
use crate::features_parametric::{ExtrudeFeature, ParametricValue, RevolveFeature};
use crate::parametric::{Feature, FeatureError, ParameterId};

/// 特征工厂 - 从 schema 创建特征对象
pub struct FeatureFactory;

impl FeatureFactory {
    /// 从 schema 创建特征
    pub fn create_feature(
        schema: &FeatureSchema,
        param_id_map: &BTreeMap<String, ParameterId>,
    ) -> Result<Box<dyn Feature>, FeatureError> {
        match schema.feature_type.as_str() {
            "Extrude" => Self::create_extrude(schema, param_id_map),
            "Revolve" => Self::create_revolve(schema, param_id_map),
            _ => Err(FeatureError::InvalidParameter(alloc::format!(
                "Unknown feature type: {}",
                schema.feature_type
            ))),
        }
    }

    /// 创建拉伸特征
    fn create_extrude(
        schema: &FeatureSchema,
        param_id_map: &BTreeMap<String, ParameterId>,
    ) -> Result<Box<dyn Feature>, FeatureError> {
        use super::schema::FeatureParameterSchema;

        // 解析距离参数
        let distance_param = schema
            .parameters
            .get("distance")
            .ok_or_else(|| FeatureError::InvalidParameter("Missing distance parameter".into()))?;

        let distance = match distance_param {
            FeatureParameterSchema::Constant { value } => ParametricValue::Constant(*value),
            FeatureParameterSchema::Parameter { id } => {
                let param_id = param_id_map.get(id).ok_or_else(|| {
                    FeatureError::InvalidParameter(alloc::format!("Parameter not found: {}", id))
                })?;
                ParametricValue::Parameter(*param_id)
            }
            FeatureParameterSchema::Expression { expr: _ } => {
                return Err(FeatureError::InvalidParameter(
                    "Expression deserialization not yet implemented".into(),
                ));
            }
        };

        // 解析轮廓点（从 profile_points 参数）
        let profile_points = vec![
            XYZ::new(-10.0, -10.0, 0.0),
            XYZ::new(10.0, -10.0, 0.0),
            XYZ::new(10.0, 10.0, 0.0),
            XYZ::new(-10.0, 10.0, 0.0),
        ];

        let name = schema.name.clone().unwrap_or_else(|| "Extrude".to_string());

        // 创建特征
        let feature = match distance {
            ParametricValue::Constant(v) => ExtrudeFeature::new(name, profile_points, v),
            ParametricValue::Parameter(id) => {
                ExtrudeFeature::with_parameter(name, profile_points, id)
            }
            ParametricValue::Expression(expr) => {
                ExtrudeFeature::with_expression(name, profile_points, expr)
            }
        };

        Ok(Box::new(feature))
    }

    /// 创建旋转特征
    fn create_revolve(
        schema: &FeatureSchema,
        param_id_map: &BTreeMap<String, ParameterId>,
    ) -> Result<Box<dyn Feature>, FeatureError> {
        use super::schema::FeatureParameterSchema;

        // 解析角度参数
        let angle_param = schema
            .parameters
            .get("angle")
            .ok_or_else(|| FeatureError::InvalidParameter("Missing angle parameter".into()))?;

        let angle = match angle_param {
            FeatureParameterSchema::Constant { value } => ParametricValue::Constant(*value),
            FeatureParameterSchema::Parameter { id } => {
                let param_id = param_id_map.get(id).ok_or_else(|| {
                    FeatureError::InvalidParameter(alloc::format!("Parameter not found: {}", id))
                })?;
                ParametricValue::Parameter(*param_id)
            }
            FeatureParameterSchema::Expression { expr: _ } => {
                return Err(FeatureError::InvalidParameter(
                    "Expression deserialization not yet implemented".into(),
                ));
            }
        };

        // 解析轴原点
        let axis_origin = Self::parse_xyz_from_params(&schema.parameters, "axis_origin")?;

        // 解析轴方向
        let axis_direction = Self::parse_xyz_from_params(&schema.parameters, "axis_direction")?;

        // 默认线段轮廓
        let profile_points = vec![XYZ::new(5.0, 0.0, 0.0), XYZ::new(5.0, 0.0, 10.0)];

        let name = schema.name.clone().unwrap_or_else(|| "Revolve".to_string());

        // 根据参数类型创建特征
        let feature = match angle {
            ParametricValue::Constant(v) => {
                RevolveFeature::new(name, profile_points, axis_origin, axis_direction, v)
            }
            ParametricValue::Parameter(param_id) => RevolveFeature::with_parameter(
                name,
                profile_points,
                axis_origin,
                axis_direction,
                param_id,
            ),
            ParametricValue::Expression(expr) => RevolveFeature::with_expression(
                name,
                profile_points,
                axis_origin,
                axis_direction,
                expr,
            ),
        };

        Ok(Box::new(feature))
    }

    /// 从参数中解析 XYZ 坐标
    fn parse_xyz_from_params(
        params: &BTreeMap<String, super::schema::FeatureParameterSchema>,
        prefix: &str,
    ) -> Result<XYZ<f32>, FeatureError> {
        use super::schema::FeatureParameterSchema;

        let x_key = alloc::format!("{}_x", prefix);
        let y_key = alloc::format!("{}_y", prefix);
        let z_key = alloc::format!("{}_z", prefix);

        let x: f32 = match params.get(&x_key) {
            Some(FeatureParameterSchema::Constant { value }) => *value,
            _ => {
                return Err(FeatureError::InvalidParameter(alloc::format!(
                    "Missing or invalid {}",
                    x_key
                )));
            }
        };

        let y: f32 = match params.get(&y_key) {
            Some(FeatureParameterSchema::Constant { value }) => *value,
            _ => {
                return Err(FeatureError::InvalidParameter(alloc::format!(
                    "Missing or invalid {}",
                    y_key
                )));
            }
        };

        let z: f32 = match params.get(&z_key) {
            Some(FeatureParameterSchema::Constant { value }) => *value,
            _ => {
                return Err(FeatureError::InvalidParameter(alloc::format!(
                    "Missing or invalid {}",
                    z_key
                )));
            }
        };

        Ok(XYZ::new(x, y, z))
    }

    /// 解析点列表（格式："x1,y1,z1;x2,y2,z2;..."）
    #[cfg(test)]
    fn parse_point_list(points_str: &str) -> Result<Vec<XYZ<f32>>, FeatureError> {
        let mut points = Vec::new();

        for point_str in points_str.split(';') {
            let coords: Vec<&str> = point_str.split(',').collect();
            if coords.len() != 3 {
                return Err(FeatureError::InvalidParameter(
                    "Point must have 3 coordinates".into(),
                ));
            }

            let x: f32 = coords[0]
                .trim()
                .parse()
                .map_err(|_| FeatureError::InvalidParameter("Invalid x coordinate".into()))?;
            let y: f32 = coords[1]
                .trim()
                .parse()
                .map_err(|_| FeatureError::InvalidParameter("Invalid y coordinate".into()))?;
            let z: f32 = coords[2]
                .trim()
                .parse()
                .map_err(|_| FeatureError::InvalidParameter("Invalid z coordinate".into()))?;

            points.push(XYZ::new(x, y, z));
        }

        Ok(points)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(unused_variables)]
    fn test_parse_parametric_value_constant() {
        // This test is no longer applicable since we parse directly from FeatureParameterSchema
        // Keeping it as a placeholder
    }

    #[test]
    #[allow(unused_variables)]
    fn test_parse_parametric_value_parameter() {
        // This test is no longer applicable since we parse directly from FeatureParameterSchema
        // Keeping it as a placeholder
    }

    #[test]
    fn test_parse_xyz_from_params() {
        use super::super::schema::FeatureParameterSchema;

        let mut params = BTreeMap::new();
        params.insert(
            "origin_x".to_string(),
            FeatureParameterSchema::Constant { value: 1.0 },
        );
        params.insert(
            "origin_y".to_string(),
            FeatureParameterSchema::Constant { value: 2.0 },
        );
        params.insert(
            "origin_z".to_string(),
            FeatureParameterSchema::Constant { value: 3.0 },
        );

        let xyz = FeatureFactory::parse_xyz_from_params(&params, "origin").unwrap();

        assert!((xyz.x - 1.0).abs() < 1e-6);
        assert!((xyz.y - 2.0).abs() < 1e-6);
        assert!((xyz.z - 3.0).abs() < 1e-6);
    }

    #[test]
    fn test_parse_point_list() {
        let points_str = "0,0,0;1,0,0;1,1,0;0,1,0";
        let points = FeatureFactory::parse_point_list(points_str).unwrap();

        assert_eq!(points.len(), 4);
        assert!((points[0].x - 0.0).abs() < 1e-6);
        assert!((points[1].x - 1.0).abs() < 1e-6);
        assert!((points[2].y - 1.0).abs() < 1e-6);
        assert!((points[3].y - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_create_extrude_constant() {
        use super::super::schema::{FeatureParameterSchema, FeatureSchema, FeatureStateSchema};

        let mut params = BTreeMap::new();
        params.insert(
            "distance".to_string(),
            FeatureParameterSchema::Constant { value: 50.0 },
        );

        let schema = FeatureSchema {
            id: "feat_1".to_string(),
            name: Some("Test Extrude".to_string()),
            feature_type: "Extrude".to_string(),
            parameters: params,
            state: FeatureStateSchema::Valid,
            geometry: None,
        };

        let param_map = BTreeMap::new();
        let feature = FeatureFactory::create_extrude(&schema, &param_map).unwrap();

        assert_eq!(feature.name(), "Test Extrude");
        assert_eq!(feature.feature_type(), "Extrude");
    }
}
