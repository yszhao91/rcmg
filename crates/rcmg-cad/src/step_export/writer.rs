//! STEP 实体编号、字符串转义和文件段落写入。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::StepExportOptions;

pub(super) struct StepWriter {
    entities: Vec<String>,
}

impl StepWriter {
    pub(super) fn new() -> Self {
        Self {
            entities: Vec::new(),
        }
    }

    pub(super) fn add(&mut self, body: impl Into<String>) -> i32 {
        self.entities.push(body.into());
        self.entities.len() as i32
    }

    pub(super) fn finish(self, options: &StepExportOptions) -> String {
        let mut output = String::new();
        output.push_str("ISO-10303-21;\nHEADER;\n");
        output.push_str("FILE_DESCRIPTION(('Xor exact B-Rep'),'2;1');\n");
        output.push_str(&format!(
            "FILE_NAME('{}','',(''),(''),'Xor Engine','xor-modeler','');\n",
            escape(&options.file_name),
        ));
        output.push_str(
            "FILE_SCHEMA(('AP242_MANAGED_MODEL_BASED_3D_ENGINEERING_MIM_LF'));\nENDSEC;\nDATA;\n",
        );
        for (index, entity) in self.entities.into_iter().enumerate() {
            output.push_str(&format!("#{}={entity};\n", index + 1));
        }
        output.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
        output
    }
}

/// 按 ISO 10303-21 编码字符串内容，不包含外围单引号。
///
/// 可打印 ASCII 直接保留；单引号和反斜杠使用 Part 21 转义；Unicode
/// 分别使用 BMP `X2` 和完整码点 `X4` 序列，避免依赖读取器的源文件编码。
pub(super) fn escape(value: &str) -> String {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Encoding {
        X2,
        X4,
    }

    fn close(output: &mut String, active: &mut Option<Encoding>) {
        if active.take().is_some() {
            output.push_str("\\X0\\")
        }
    }

    let mut output = String::with_capacity(value.len());
    let mut active = None;
    for character in value.chars() {
        let code = character as u32;
        let encoding = if character.is_ascii() && !character.is_ascii_control() {
            None
        } else if code <= 0xffff {
            Some(Encoding::X2)
        } else {
            Some(Encoding::X4)
        };
        if encoding != active {
            close(&mut output, &mut active);
            active = encoding;
            match active {
                Some(Encoding::X2) => output.push_str("\\X2\\"),
                Some(Encoding::X4) => output.push_str("\\X4\\"),
                None => {}
            }
        }
        match active {
            Some(Encoding::X2) => output.push_str(&format!("{code:04X}")),
            Some(Encoding::X4) => output.push_str(&format!("{code:08X}")),
            None => match character {
                '\'' => output.push_str("''"),
                '\\' => output.push_str("\\\\"),
                _ => output.push(character),
            },
        }
    }
    close(&mut output, &mut active);
    output
}

pub(super) fn bool_value(value: bool) -> &'static str {
    if value { ".T." } else { ".F." }
}

pub(super) fn refs(values: &[i32]) -> String {
    format!(
        "({})",
        values
            .iter()
            .map(|id| format!("#{id}"))
            .collect::<Vec<_>>()
            .join(",")
    )
}

pub(super) fn numbers(values: &[f32]) -> String {
    format!(
        "({})",
        values
            .iter()
            .map(|value| step_number(*value))
            .collect::<Vec<_>>()
            .join(",")
    )
}

pub(super) fn integers(values: &[usize]) -> String {
    format!(
        "({})",
        values
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(",")
    )
}

pub(super) fn step_number(value: f32) -> String {
    if value == 0.0 {
        "0.".to_string()
    } else {
        format!("{value:.9e}").replace('e', "E")
    }
}

pub(super) fn step_number_f64(value: f64) -> String {
    if value == 0.0 {
        "0.".to_string()
    } else {
        format!("{value:.15e}").replace('e', "E")
    }
}

#[cfg(test)]
mod tests {
    use super::escape;

    #[test]
    fn escapes_part21_ascii_delimiters() {
        assert_eq!(escape("A'B\\C"), "A''B\\\\C");
    }

    #[test]
    fn encodes_bmp_and_supplementary_unicode() {
        assert_eq!(escape("⌀10😀"), "\\X2\\2300\\X0\\10\\X4\\0001F600\\X0\\",);
    }

    #[test]
    fn groups_adjacent_unicode_code_points() {
        assert_eq!(escape("中文"), "\\X2\\4E2D6587\\X0\\");
    }
}
