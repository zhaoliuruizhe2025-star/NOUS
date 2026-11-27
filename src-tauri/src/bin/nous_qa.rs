fn main() {
    if let Err(error)=nous_lib::run_isolated_qa(){eprintln!("Isolated QA refused: {error}");std::process::exit(2);}
}
