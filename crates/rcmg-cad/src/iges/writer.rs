//! IGES Start、Global、Directory、Parameter 与 Terminate Section 编排。

use alloc::{format, string::String, vec::Vec};

use super::{IgesEntity, IgesFile};

impl IgesFile {
    /// 导出为 IGES 格式字符串
    pub fn export(&self) -> String {
        let mut output = String::new();

        // 参数记录必须先完成分块，目录项中的参数指针和行数才能按真实布局写入。
        // 不能假设一个实体只占一条 P 记录，Type 126/128 等实体通常会跨行。
        let exported_entities = self
            .entities
            .values()
            .map(|entity| {
                let (entity_type, form_number) = directory_signature(entity);
                let parameter_lines = self.split_data(&self.export_entity(entity), 64);
                (entity_type, form_number, parameter_lines)
            })
            .collect::<Vec<_>>();

        // Start Section
        output.push_str(&format!("{:72}S{:7}\n", self.header, 1));

        // Global Section
        let global = self.export_global_section();
        let global_lines = self.split_data(&global, 72);
        for (index, line) in global_lines.iter().enumerate() {
            output.push_str(&format!("{line:<72}G{:>7}\n", index + 1));
        }

        // Directory Entry Section
        let mut dir_line_num = 1_i32;
        let mut parameter_pointer = 1_i32;

        for (entity_type, form_number, parameter_lines) in &exported_entities {
            let parameter_line_count = parameter_lines.len() as i32;

            // Directory Entry Line 1
            let line1 = format!(
                "{:8}{:8}{:8}{:8}{:8}{:8}{:8}{:8}{:8}D{:7}",
                entity_type, parameter_pointer, 0, 0, 0, 0, 0, 0, 0, dir_line_num
            );
            output.push_str(&line1);
            output.push('\n');
            dir_line_num += 1;

            // Directory Entry Line 2
            let line2 = format!(
                "{:8}{:8}{:8}{:8}{:8}{:8}{:8}{:8}{:8}D{:7}",
                entity_type, 0, 0, parameter_line_count, form_number, 0, 0, 0, 0,
                dir_line_num
            );
            output.push_str(&line2);
            output.push('\n');
            dir_line_num += 1;
            parameter_pointer += parameter_line_count;
        }

        // Parameter Data Section
        let mut param_line_num = 1_i32;
        for (index, (_, _, parameter_lines)) in exported_entities.iter().enumerate() {
            let directory_sequence = index as i32 * 2 + 1;
            for line in parameter_lines {
                output.push_str(&format!(
                    "{:<64}{:>8}P{:>7}\n",
                    line, directory_sequence, param_line_num
                ));
                param_line_num += 1;
            }
        }

        // Terminate Section
        let num_start = 1;
        let num_global = global_lines.len();
        let num_directory = exported_entities.len() * 2;
        let num_param = param_line_num - 1;

        output.push_str(&format!(
            "S{:7}G{:7}D{:7}P{:7}{:40}T{:7}\n",
            num_start, num_global, num_directory, num_param, "", 1
        ));

        output
    }
    /// 生成符合 IGES 5.3 字段顺序的 Global Section。
    fn export_global_section(&self) -> String {
        let mut product = self
            .header
            .chars()
            .filter(|character| character.is_ascii())
            .take(32)
            .collect::<String>();
        if product.is_empty() {
            product = String::from("RCMG CAD");
        }
        let date = String::from("15H19700101.000000");
        let fields = [
            String::from("1H,"),
            String::from("1H;"),
            hollerith(&product),
            String::from("0H"),
            String::from("4HRCMG"),
            String::from("8Hrcmg-cad"),
            String::from("32"),
            String::from("38"),
            String::from("7"),
            String::from("308"),
            String::from("15"),
            hollerith(&product),
            String::from("1.0"),
            String::from("2"),
            String::from("2HMM"),
            String::from("8"),
            String::from("1.0"),
            date.clone(),
            String::from("1.0E-6"),
            String::from("1.0E6"),
            String::from("0H"),
            String::from("0H"),
            String::from("11"),
            String::from("0"),
            date,
            String::from("0H"),
        ];
        format!("{};", fields.join(","))
    }

    /// 将 ASCII 段数据按固定数据区宽度分割为多条记录。
    fn split_data(&self, data: &str, width: usize) -> Vec<String> {
        let mut lines = Vec::new();
        let mut current = String::new();

        for ch in data.chars() {
            current.push(ch);
            if current.len() >= width {
                lines.push(current.clone());
                current.clear();
            }
        }

        if !current.is_empty() {
            lines.push(current);
        }

        lines
    }
}

fn hollerith(value: &str) -> String {
    format!("{}H{value}", value.len())
}

fn directory_signature(entity: &IgesEntity) -> (i32, i32) {
    match entity {
        IgesEntity::Point { .. } => (116, 0),
        IgesEntity::Line { .. } => (110, 0),
        IgesEntity::CircularArc { .. } => (100, 0),
        IgesEntity::ConicArc(_) => (104, 0),
        IgesEntity::NurbsCurve { .. } => (126, 0),
        IgesEntity::NurbsSurface { .. } => (128, 0),
        IgesEntity::Plane { .. } => (108, 0),
        IgesEntity::CylindricalSurface { .. } => (192, 0),
        IgesEntity::SphericalSurface { .. } => (196, 0),
        IgesEntity::ConicalSurface { .. } => (194, 0),
        IgesEntity::ToroidalSurface { .. } => (198, 0),
        IgesEntity::TrimmedParametricSurface { .. } => (144, 0),
        IgesEntity::CompositeCurve { .. } => (102, 0),
        IgesEntity::Boundary { .. } => (141, 0),
        IgesEntity::VertexList { .. } => (502, 1),
        IgesEntity::EdgeList { .. } => (504, 1),
        IgesEntity::Loop { .. } => (508, 1),
        IgesEntity::Face { .. } => (510, 1),
        IgesEntity::Shell { closed, .. } => (514, if *closed { 1 } else { 2 }),
        IgesEntity::ManifoldSolidBrep { .. } => (186, 0),
    }
}
