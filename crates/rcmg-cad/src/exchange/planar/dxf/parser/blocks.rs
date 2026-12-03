//! DXF BLOCKS 段解析。

use alloc::{format, string::ToString, vec::Vec};

use super::{EntityParse, Pair, parse_entity, source_id};
use crate::exchange::planar::dxf::{DxfError, DxfReadOptions, error};
use crate::exchange::planar::model::{
    PlanarBlockDefinition, PlanarExchangeDiagnostic, PlanarExchangeDocument, PlanarExchangeSeverity,
};

pub(super) fn parse_blocks(
    pairs: &[Pair],
    options: DxfReadOptions,
    sequence: &mut usize,
    document: &mut PlanarExchangeDocument,
) -> Result<(), DxfError> {
    let mut index = 0;
    while index < pairs.len() {
        if pairs[index].code != 0 || !pairs[index].value.eq_ignore_ascii_case("BLOCK") {
            index += 1;
            continue;
        }
        let header_end = next_record(pairs, index + 1);
        let header = &pairs[index + 1..header_end];
        let name = text(header, 2)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| error("dxf.block_name_missing", "BLOCK 缺少组码 2 名称"))?
            .to_string();
        let base_point = [
            optional_number(header, 10).unwrap_or(0.0),
            optional_number(header, 20).unwrap_or(0.0),
        ];
        let mut entities = Vec::new();
        let mut cursor = header_end;
        while cursor < pairs.len() {
            if pairs[cursor].code != 0 {
                cursor += 1;
                continue;
            }
            if pairs[cursor].value.eq_ignore_ascii_case("ENDBLK") {
                break;
            }
            let kind = pairs[cursor].value.to_ascii_uppercase();
            let end = next_record(pairs, cursor + 1);
            *sequence += 1;
            let record = &pairs[cursor + 1..end];
            match parse_entity(&kind, record, *sequence)? {
                EntityParse::Supported(entity) => entities.push(*entity),
                EntityParse::Unsupported { code, message }
                    if options.fail_on_unsupported_entity =>
                {
                    return Err(error(code, format!("块 {name}: {message}")));
                }
                EntityParse::Unsupported { code, message } => {
                    document.diagnostics.push(PlanarExchangeDiagnostic {
                        severity: PlanarExchangeSeverity::Warning,
                        code,
                        message: format!("块 {name}: {message}"),
                        source_id: Some(source_id(record, *sequence)),
                    })
                }
            }
            cursor = end;
        }
        if document
            .blocks
            .iter()
            .any(|block| block.name.eq_ignore_ascii_case(&name))
        {
            return Err(error(
                "dxf.block_name_conflict",
                format!("DXF 块名称重复: {name}"),
            ));
        }
        document.blocks.push(PlanarBlockDefinition {
            name,
            base_point,
            entities,
        });
        index = cursor.saturating_add(1);
    }
    Ok(())
}

fn next_record(pairs: &[Pair], start: usize) -> usize {
    pairs[start..]
        .iter()
        .position(|pair| pair.code == 0)
        .map(|offset| start + offset)
        .unwrap_or(pairs.len())
}
fn text(record: &[Pair], code: i16) -> Option<&str> {
    record
        .iter()
        .find(|pair| pair.code == code)
        .map(|pair| pair.value.as_str())
}
fn optional_number(record: &[Pair], code: i16) -> Option<f64> {
    record
        .iter()
        .find(|pair| pair.code == code)?
        .value
        .parse()
        .ok()
}
