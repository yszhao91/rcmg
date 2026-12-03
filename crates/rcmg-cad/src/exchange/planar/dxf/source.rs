//! 二进制来源只在交换边界规范化；实体语义继续由原严格解析器负责。

use std::fmt::Write;

use cadcraft_dxf::{Tag, Value};

use super::{DxfError, DxfReadOptions, error};

/// 将 UTF-8 文本或 R13+ 二进制 DXF 转为原解析器可读取的 UTF-8 文本。
///
/// 接管来源缓冲，UTF-8 文本原样转为 String，不复制正文，也不经过上游宽松数值解析器。
/// 二进制复用固定版本 CADCraft 组码库，拒绝非有限数、解码替换字符及换行注入。
/// 输入字节数、组码数与转换后字节数分别受限；限制不是进程 RSS 上限。
/// 返回文本用于原导入来源记录及其摘要，不能据此重建原二进制文件。
pub fn normalize_dxf_source(bytes: Vec<u8>, options: DxfReadOptions) -> Result<String, DxfError> {
    if bytes.len() > options.maximum_input_bytes {
        return Err(error("dxf.resource_limit", "DXF 来源超过最大字节数"));
    }
    if !cadcraft_dxf::is_binary(&bytes) {
        return String::from_utf8(bytes)
            .map_err(|e| error("dxf.source_encoding", format!("DXF 文本必须是 UTF-8: {e}")));
    }
    let tags =
        cadcraft_dxf::parse_with_limit(&bytes, options.maximum_group_pairs).map_err(|e| {
            let code = if matches!(e, cadcraft_dxf::DxfError::TooLarge { .. }) {
                "dxf.resource_limit"
            } else {
                "dxf.binary_invalid"
            };
            error(code, format!("二进制 DXF 组码读取失败: {e}"))
        })?;
    // 组码拥有字符串后及时释放压缩/二进制原源，不与规范正文和后续实体解析同活。
    drop(bytes);
    for pair in tags.windows(2) {
        if pair[0].code == 9
            && matches!(&pair[0].value,
            Value::Str(value) if value.trim() == "$DWGCODEPAGE")
            && let Value::Str(name) = &pair[1].value
            && cadcraft_dxf::decode_code_page(&[], name).is_none()
        {
            return Err(error(
                "dxf.source_encoding",
                format!("不支持 DXF 代码页: {name}"),
            ));
        }
    }
    let mut output = BoundedText {
        text: String::new(),
        maximum: options.maximum_input_bytes,
    };
    for Tag { code, value } in tags {
        // 在序列化之前拒绝上游 writer 会替换为 0 的非有限数。
        if matches!(&value, Value::Real(v) if !v.is_finite()) {
            return Err(error(
                "dxf.number_invalid",
                format!("组码 {code} 包含非有限数"),
            ));
        }
        if let Value::Str(text) | Value::Hex(text) = &value {
            if text.contains('\u{fffd}') {
                return Err(error(
                    "dxf.source_encoding",
                    "二进制 DXF 文本解码含替换字符",
                ));
            }
            if text.contains(['\r', '\n', '\0']) {
                return Err(error(
                    "dxf.binary_invalid",
                    "二进制 DXF 字符串含非法组码分隔符",
                ));
            }
        }
        let result = writeln!(output, "{code}")
            .and_then(|_| match value {
                Value::Str(text) | Value::Hex(text) => output.write_str(&text),
                Value::Real(v) => write!(output, "{v}"),
                Value::Int(v) => write!(output, "{v}"),
                Value::Bool(v) => write!(output, "{}", u8::from(v)),
            })
            .and_then(|_| output.write_char('\n'));
        result.map_err(|_| error("dxf.resource_limit", "DXF 规范文本超过额度或内存分配失败"))?;
    }
    Ok(output.text)
}

/// 在写入前收费，避免先创建一个超过用户额度的完整中间文本。
struct BoundedText {
    text: String,
    maximum: usize,
}

impl Write for BoundedText {
    fn write_str(&mut self, value: &str) -> std::fmt::Result {
        if self
            .text
            .len()
            .checked_add(value.len())
            .is_none_or(|n| n > self.maximum)
        {
            return Err(std::fmt::Error);
        }
        self.text
            .try_reserve(value.len())
            .map_err(|_| std::fmt::Error)?;
        self.text.push_str(value);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
