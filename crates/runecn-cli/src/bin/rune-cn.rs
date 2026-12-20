//! The same program as `runecn`. Rune runs any `rune-<name>` it finds, so this is `rune cn`.

fn main() -> std::process::ExitCode {
    runecn_cli::main("rune cn")
}
