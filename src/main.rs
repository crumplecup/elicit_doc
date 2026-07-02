//! CLI entry point for `elicit_doc`.

fn main() {
    if elicit_doc::cli::run().is_err() {
        std::process::exit(1);
    }
}
