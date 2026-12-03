fn main() {
    match oss_rcmg_rust::run_contract() {
        Ok(report) => println!("RCMG consumer: {report:?}"),
        Err(error) => {
            eprintln!("RCMG consumer failed: {error}");
            std::process::exit(1);
        }
    }
}
