//! `cargo run -- <case-id> '<JSON>'`，与浏览器调用同一份 Rust 示例。
mod mcp;
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.first().is_none_or(|id| id == "list") {
        println!("{}", rcmg_showcase::capability_catalog());
        return;
    }
    if args[0] == "mcp" {
        if let Err(e) = mcp::serve() {
            eprintln!("{e}");
            std::process::exit(1)
        }
        return;
    }
    if args[0] == "structures" {
        println!("{}", rcmg_showcase::structure_catalog());
        return;
    }
    match rcmg_showcase::run_example(&args[0], args.get(1).map_or("{}", String::as_str)) {
        Ok(result) => println!("{result}"),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
