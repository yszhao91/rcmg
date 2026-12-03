//! STEP 几何表示上下文中的长度单位解析。

use alloc::{collections::BTreeMap, string::String, vec::Vec};

pub(super) fn embedded_length_unit(
    entities: &BTreeMap<i32, String>,
) -> Option<(String, f64)> {
    for entity in entities.values() {
        let Some(arguments) = assigned_unit_arguments(entity) else {
            continue;
        };
        for reference in references(arguments) {
            if let Some(unit) = parse_length_unit(reference, entities, 0) {
                return Some(unit);
            }
        }
    }
    let units = entities
        .keys()
        .filter_map(|id| parse_length_unit(*id, entities, 0))
        .collect::<Vec<_>>();
    (units.len() == 1).then(|| units[0].clone())
}

pub(super) fn product_name(entities: &BTreeMap<i32, String>) -> Option<String> {
    entities.values().find_map(|entity| {
        let arguments = call_arguments(entity, "PRODUCT")?;
        quoted_values(arguments).get(1).cloned().filter(|name| !name.is_empty())
    })
}

fn assigned_unit_arguments(entity: &str) -> Option<&str> {
    let marker = "GLOBAL_UNIT_ASSIGNED_CONTEXT((";
    let start = entity.find(marker)? + marker.len();
    let tail = &entity[start..];
    let end = tail.find("))")?;
    Some(&tail[..end])
}

fn parse_length_unit(
    id: i32,
    entities: &BTreeMap<i32, String>,
    depth: usize,
) -> Option<(String, f64)> {
    if depth > 8 {
        return None;
    }
    let entity = entities.get(&id)?;
    if !entity.contains("LENGTH_UNIT") {
        return None;
    }
    if entity.contains("SI_UNIT") && entity.contains(".METRE.") {
        return parse_si_metre(entity);
    }
    if entity.contains("CONVERSION_BASED_UNIT") {
        return parse_conversion_unit(entity, entities, depth + 1);
    }
    None
}

fn parse_si_metre(entity: &str) -> Option<(String, f64)> {
    let arguments = call_arguments(entity, "SI_UNIT")?;
    let prefix = arguments.split(',').next()?.trim();
    let (name, factor) = match prefix.trim_matches('.') {
        "$" => ("meter", 1.0),
        "EXA" => ("exameter", 1e18),
        "PETA" => ("petameter", 1e15),
        "TERA" => ("terameter", 1e12),
        "GIGA" => ("gigameter", 1e9),
        "MEGA" => ("megameter", 1e6),
        "KILO" => ("kilometer", 1e3),
        "HECTO" => ("hectometer", 1e2),
        "DECA" => ("decameter", 1e1),
        "DECI" => ("decimeter", 1e-1),
        "CENTI" => ("centimeter", 1e-2),
        "MILLI" => ("millimeter", 1e-3),
        "MICRO" => ("micrometer", 1e-6),
        "NANO" => ("nanometer", 1e-9),
        "PICO" => ("picometer", 1e-12),
        "FEMTO" => ("femtometer", 1e-15),
        "ATTO" => ("attometer", 1e-18),
        _ => return None,
    };
    Some((name.to_string(), factor))
}

fn parse_conversion_unit(
    entity: &str,
    entities: &BTreeMap<i32, String>,
    depth: usize,
) -> Option<(String, f64)> {
    let arguments = call_arguments(entity, "CONVERSION_BASED_UNIT")?;
    let name = quoted_value(arguments)?.to_ascii_lowercase();
    let factor_reference = references(arguments).into_iter().next()?;
    let factor_entity = entities.get(&factor_reference)?;
    let factor = numeric_call_argument(factor_entity, "LENGTH_MEASURE")?;
    let base = references(factor_entity)
        .into_iter()
        .find_map(|id| parse_length_unit(id, entities, depth))
        .map_or(1.0, |(_, meters)| meters);
    Some((name, factor * base))
}

fn call_arguments<'a>(entity: &'a str, name: &str) -> Option<&'a str> {
    let marker = alloc::format!("{name}(");
    let start = entity.find(&marker)? + marker.len();
    let mut depth = 1usize;
    let mut quoted = false;
    for (offset, character) in entity[start..].char_indices() {
        match character {
            '\'' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => {
                depth -= 1;
                if depth == 0 {
                    return Some(&entity[start..start + offset]);
                }
            }
            _ => {}
        }
    }
    None
}

fn quoted_value(arguments: &str) -> Option<String> {
    quoted_values(arguments).into_iter().next()
}

fn quoted_values(arguments: &str) -> Vec<String> {
    let mut output = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for character in arguments.chars() {
        if character == '\'' {
            if quoted {
                output.push(core::mem::take(&mut current));
            }
            quoted = !quoted;
        } else if quoted {
            current.push(character);
        }
    }
    output
}

fn numeric_call_argument(entity: &str, name: &str) -> Option<f64> {
    call_arguments(entity, name)?.trim().parse().ok()
}

fn references(value: &str) -> Vec<i32> {
    let bytes = value.as_bytes();
    let mut output = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] != b'#' {
            index += 1;
            continue;
        }
        index += 1;
        let start = index;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
        }
        if start < index
            && let Ok(id) = value[start..index].parse()
        {
            output.push(id);
        }
    }
    output
}
