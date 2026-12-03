//! 装配文档的稳定二进制信封。

use super::schema::{AssemblySchema, SerializationError};
use super::version::{migrate_assembly_schema, validate_assembly_schema_version};
use alloc::format;
use alloc::vec::Vec;

const MAGIC: [u8; 8] = *b"XORASM1\0";
const ENVELOPE_VERSION: u16 = 1;
const FIXED_HEADER_SIZE: usize = 24;
const MAX_VERSION_BYTES: usize = 32;
const MAX_PAYLOAD_BYTES: usize = 512 * 1024 * 1024;

pub(crate) fn normalize_assembly_schema(
    schema: AssemblySchema,
) -> Result<AssemblySchema, SerializationError> {
    let schema = migrate_assembly_schema(schema)
        .map_err(|error| SerializationError::FormatError(error.to_string()))?;
    schema.validate()?;
    Ok(schema)
}

pub(crate) fn encode_assembly_schema(
    schema: &AssemblySchema,
) -> Result<Vec<u8>, SerializationError> {
    #[cfg(feature = "std")]
    {
        let schema = normalize_assembly_schema(schema.clone())?;
        let version = schema.version.as_bytes();
        if version.len() > MAX_VERSION_BYTES {
            return Err(format_error("装配 schema 版本字符串过长"));
        }
        let payload = bincode::serialize(&schema).map_err(|error| {
            format_error(format!("装配二进制负载序列化失败: {error}"))
        })?;
        if payload.len() > MAX_PAYLOAD_BYTES {
            return Err(format_error("装配二进制负载超过安全上限"));
        }

        let mut output = Vec::with_capacity(FIXED_HEADER_SIZE + version.len() + payload.len());
        output.extend_from_slice(&MAGIC);
        output.extend_from_slice(&ENVELOPE_VERSION.to_le_bytes());
        output.extend_from_slice(&(version.len() as u16).to_le_bytes());
        output.extend_from_slice(&(payload.len() as u64).to_le_bytes());
        output.extend_from_slice(&crc32(&payload).to_le_bytes());
        output.extend_from_slice(version);
        output.extend_from_slice(&payload);
        Ok(output)
    }
    #[cfg(not(feature = "std"))]
    {
        let _ = schema;
        Err(format_error("装配二进制格式需要 std feature"))
    }
}

pub(crate) fn decode_assembly_schema(
    bytes: &[u8],
) -> Result<AssemblySchema, SerializationError> {
    #[cfg(feature = "std")]
    {
        if !bytes.starts_with(&MAGIC) {
            return decode_legacy_schema(bytes);
        }
        if bytes.len() < FIXED_HEADER_SIZE {
            return Err(format_error("装配二进制信封头被截断"));
        }
        let envelope_version = read_u16(bytes, 8)?;
        if envelope_version != ENVELOPE_VERSION {
            return Err(format_error(format!(
                "不支持的装配二进制信封版本: {envelope_version}"
            )));
        }
        let version_length = read_u16(bytes, 10)? as usize;
        let payload_length = usize::try_from(read_u64(bytes, 12)?)
            .map_err(|_| format_error("装配二进制负载长度超出当前平台地址范围"))?;
        let expected_crc = read_u32(bytes, 20)?;
        if version_length == 0 || version_length > MAX_VERSION_BYTES {
            return Err(format_error("装配 schema 版本长度非法"));
        }
        if payload_length > MAX_PAYLOAD_BYTES {
            return Err(format_error("装配二进制负载超过安全上限"));
        }
        let version_end = FIXED_HEADER_SIZE
            .checked_add(version_length)
            .ok_or_else(|| format_error("装配二进制信封长度溢出"))?;
        let payload_end = version_end
            .checked_add(payload_length)
            .ok_or_else(|| format_error("装配二进制负载长度溢出"))?;
        if payload_end != bytes.len() {
            return Err(format_error("装配二进制信封长度与实际文件不一致"));
        }
        let version = core::str::from_utf8(&bytes[FIXED_HEADER_SIZE..version_end])
            .map_err(|_| format_error("装配 schema 版本不是 UTF-8"))?;
        validate_assembly_schema_version(version)
            .map_err(|error| format_error(error.to_string()))?;
        let payload = &bytes[version_end..payload_end];
        if crc32(payload) != expected_crc {
            return Err(format_error("装配二进制负载校验失败"));
        }
        let schema: AssemblySchema = bincode::deserialize(payload).map_err(|error| {
            format_error(format!("装配二进制负载反序列化失败: {error}"))
        })?;
        if schema.version != version {
            return Err(format_error("信封版本与装配 schema 版本不一致"));
        }
        normalize_assembly_schema(schema)
    }
    #[cfg(not(feature = "std"))]
    {
        let _ = bytes;
        Err(format_error("装配二进制格式需要 std feature"))
    }
}

#[cfg(feature = "std")]
fn decode_legacy_schema(bytes: &[u8]) -> Result<AssemblySchema, SerializationError> {
    let schema = bincode::deserialize(bytes).map_err(|error| {
        format_error(format!(
            "文件既不是版本化装配信封，也无法按旧版 schema 读取: {error}"
        ))
    })?;
    normalize_assembly_schema(schema)
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, SerializationError> {
    let value = bytes.get(offset..offset + 2)
        .ok_or_else(|| format_error("装配二进制信封头被截断"))?;
    Ok(u16::from_le_bytes([value[0], value[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, SerializationError> {
    let value = bytes.get(offset..offset + 4)
        .ok_or_else(|| format_error("装配二进制信封头被截断"))?;
    Ok(u32::from_le_bytes([value[0], value[1], value[2], value[3]]))
}

fn read_u64(bytes: &[u8], offset: usize) -> Result<u64, SerializationError> {
    let value = bytes.get(offset..offset + 8)
        .ok_or_else(|| format_error("装配二进制信封头被截断"))?;
    Ok(u64::from_le_bytes([
        value[0], value[1], value[2], value[3],
        value[4], value[5], value[6], value[7],
    ]))
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (0_u32.wrapping_sub(crc & 1)));
        }
    }
    !crc
}

fn format_error(message: impl Into<alloc::string::String>) -> SerializationError {
    SerializationError::FormatError(message.into())
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn envelope_roundtrip_preserves_schema() {
        let schema = AssemblySchema::new("测试装配".to_string());
        let bytes = encode_assembly_schema(&schema).unwrap();
        let restored = decode_assembly_schema(&bytes).unwrap();
        assert_eq!(restored.metadata.name, schema.metadata.name);
        assert_eq!(restored.version, schema.version);
    }

    #[test]
    fn envelope_rejects_corrupted_payload() {
        let schema = AssemblySchema::new("测试装配".to_string());
        let mut bytes = encode_assembly_schema(&schema).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        assert!(decode_assembly_schema(&bytes).is_err());
    }
}
