fn main() {
    let (src, input, config): (String, String, rust_engine::Config) =
        serde_json::from_reader(std::io::stdin()).unwrap();
    serde_json::to_writer(
        std::io::stdout(),
        &rust_engine::run_profile(&src, &input, config),
    )
    .unwrap();
}
