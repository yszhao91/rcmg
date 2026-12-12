// 中文：手动Cargo构建也必须具备Python扩展链接语义；默认FFI不引入Python。
#[cfg(feature = "python")]
fn main() {
    pyo3_build_config::add_extension_module_link_args();
}

#[cfg(not(feature = "python"))]
fn main() {}
