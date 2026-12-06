//! RCMG 架构门禁。
//!
//! 分层和能力 owner 直接读取 `rcmg::architecture`，本工具不得维护第二份规则表。

use rcmg::architecture::{
    CRATE_BOUNDARIES, IMPLEMENTATION_SURFACE_BOUNDARIES, capabilities_owned_by,
    crate_boundary, dependency_allowed, validate_architecture_registry,
    validate_implementation_surface_registry,
};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug)]
struct Package {
    dependencies: Vec<String>,
    source_dir: PathBuf,
}

fn internal_dependencies(table: Option<&toml::value::Table>) -> Vec<String> {
    table
        .into_iter()
        .flat_map(|entries| entries.keys())
        .filter(|name| name.starts_with("rcmg-"))
        .cloned()
        .collect()
}

fn read_package(path: &Path) -> Result<(String, Package), Box<dyn Error>> {
    let value: toml::Value = toml::from_str(&fs::read_to_string(path)?)?;
    let name = value
        .get("package")
        .and_then(|package| package.get("name"))
        .and_then(toml::Value::as_str)
        .ok_or("Cargo.toml 缺少 package.name")?
        .to_owned();
    let mut dependencies = internal_dependencies(value.get("dependencies").and_then(toml::Value::as_table));
    dependencies.extend(internal_dependencies(
        value.get("dev-dependencies").and_then(toml::Value::as_table),
    ));
    dependencies.sort();
    dependencies.dedup();
    let source_dir = path.parent().ok_or("Cargo.toml 缺少父目录")?.join("src");
    Ok((name, Package { dependencies, source_dir }))
}

fn rust_sources(directory: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    fn visit(directory: &Path, sources: &mut Vec<PathBuf>) -> Result<(), Box<dyn Error>> {
        if !directory.is_dir() {
            return Ok(());
        }
        let mut entries = fs::read_dir(directory)?.collect::<Result<Vec<_>, _>>()?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            if path.is_dir() {
                visit(&path, sources)?;
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                sources.push(path);
            }
        }
        Ok(())
    }

    let mut sources = Vec::new();
    visit(directory, &mut sources)?;
    Ok(sources)
}

fn tokens(source: &str) -> Vec<&str> {
    source
        .split(|character: char| !character.is_ascii_alphanumeric() && character != '_')
        .filter(|token| !token.is_empty())
        .collect()
}

fn declares(tokens: &[&str], symbol: &str) -> bool {
    tokens.windows(2).any(|pair| {
        matches!(pair[0], "struct" | "enum" | "type" | "trait") && pair[1] == symbol
    })
}

fn audit_implementation_surfaces(
    packages: &BTreeMap<String, Package>,
) -> Result<Vec<String>, Box<dyn Error>> {
    let mut errors = Vec::new();
    for (package_name, package) in packages {
        for path in rust_sources(&package.source_dir)? {
            let source = fs::read_to_string(&path)?;
            let mut public_use = String::new();
            for line in source.lines() {
                let trimmed = line.trim_start();
                if trimmed.starts_with("//") {
                    continue;
                }
                let line_tokens = tokens(trimmed);
                for boundary in IMPLEMENTATION_SURFACE_BOUNDARIES {
                    if package_name != boundary.owner
                        && declares(&line_tokens, boundary.symbol)
                    {
                        errors.push(format!(
                            "重复具体实现候选: {package_name} 在 {} 声明 {}，唯一 owner 为 {}",
                            path.display(), boundary.symbol, boundary.owner
                        ));
                    }
                }

                if public_use.is_empty() && trimmed.starts_with("pub use ") {
                    public_use.push_str(trimmed);
                } else if !public_use.is_empty() {
                    public_use.push(' ');
                    public_use.push_str(trimmed);
                }
                if !public_use.is_empty() && public_use.contains(';') {
                    let use_tokens = tokens(&public_use);
                    for boundary in IMPLEMENTATION_SURFACE_BOUNDARIES {
                        if package_name != boundary.owner
                            && use_tokens.contains(&boundary.symbol)
                        {
                            errors.push(format!(
                                "具体实现公共泄漏: {package_name} 在 {} 重导出 {}，唯一 owner 为 {}",
                                path.display(), boundary.symbol, boundary.owner
                            ));
                        }
                    }
                    public_use.clear();
                }
            }
        }
    }
    Ok(errors)
}

fn load_packages(crates_dir: &Path) -> Result<BTreeMap<String, Package>, Box<dyn Error>> {
    let mut packages = BTreeMap::new();
    for entry in fs::read_dir(crates_dir)? {
        let manifest = entry?.path().join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }
        let (name, package) = read_package(&manifest)?;
        if name.starts_with("rcmg-") {
            packages.insert(name, package);
        }
    }
    Ok(packages)
}

fn find_cycle(packages: &BTreeMap<String, Package>) -> Option<Vec<String>> {
    fn visit(
        name: &str,
        packages: &BTreeMap<String, Package>,
        visited: &mut BTreeSet<String>,
        active: &mut Vec<String>,
    ) -> Option<Vec<String>> {
        if let Some(start) = active.iter().position(|entry| entry == name) {
            let mut cycle = active[start..].to_vec();
            cycle.push(name.to_owned());
            return Some(cycle);
        }
        if !visited.insert(name.to_owned()) {
            return None;
        }
        active.push(name.to_owned());
        if let Some(package) = packages.get(name) {
            for dependency in &package.dependencies {
                if packages.contains_key(dependency)
                    && let Some(cycle) = visit(dependency, packages, visited, active)
                {
                    return Some(cycle);
                }
            }
        }
        active.pop();
        None
    }

    let mut visited = BTreeSet::new();
    for name in packages.keys() {
        if let Some(cycle) = visit(name, packages, &mut visited, &mut Vec::new()) {
            return Some(cycle);
        }
    }
    None
}

fn audit(packages: &BTreeMap<String, Package>) -> Result<Vec<String>, Box<dyn Error>> {
    let mut errors = Vec::new();
    if let Err(error) = validate_architecture_registry() {
        errors.push(format!("能力所有权登记无效: {error:?}"));
    }
    if let Err(error) = validate_implementation_surface_registry() {
        errors.push(format!("具体实现所有权登记无效: {error:?}"));
    }
    for name in packages.keys() {
        if crate_boundary(name).is_none() {
            errors.push(format!("未登记的内部 crate: {name}"));
        }
    }
    for boundary in CRATE_BOUNDARIES {
        if !packages.contains_key(boundary.package) {
            errors.push(format!("登记存在但 crate 缺失: {}", boundary.package));
        }
    }
    for (name, package) in packages {
        for dependency in &package.dependencies {
            if !dependency_allowed(name, dependency) {
                errors.push(format!("非法依赖: {name} -> {dependency}"));
            }
        }
    }
    if let Some(cycle) = find_cycle(packages) {
        errors.push(format!("循环依赖: {}", cycle.join(" -> ")));
    }
    errors.extend(audit_implementation_surfaces(packages)?);
    Ok(errors)
}

fn print_report(packages: &BTreeMap<String, Package>, errors: &[String]) {
    println!("RCMG 架构门禁");
    println!("crate 数量: {}", packages.len());
    for boundary in CRATE_BOUNDARIES {
        let dependency_count = packages
            .get(boundary.package)
            .map_or(0, |package| package.dependencies.len());
        let capability_count = capabilities_owned_by(boundary.package).count();
        println!(
            "L{} {:<18} {:<12} 能力 {:>2} 依赖 {:>2}",
            boundary.layer.number(),
            boundary.package,
            boundary.layer.name(),
            capability_count,
            dependency_count
        );
    }
    if errors.is_empty() {
        println!("结果: 通过，分层、能力 owner 与依赖图一致");
    } else {
        println!("结果: 失败，共 {} 项", errors.len());
        for error in errors {
            println!("- {error}");
        }
    }
}

fn run() -> Result<bool, Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .ok_or("无法定位 RCMG 根目录")?
        .to_path_buf();
    let packages = load_packages(&root.join("crates"))?;
    let errors = audit(&packages)?;
    print_report(&packages, &errors);
    Ok(errors.is_empty())
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("架构门禁执行失败: {error}");
            ExitCode::FAILURE
        }
    }
}
