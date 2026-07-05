//! CLI entry point for `elicit_doc`.

mod boundary;

fn main() {
    if let Err(report) = boundary::run() {
        boundary::exit_on_error(report);
    }
}
