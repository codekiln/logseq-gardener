mod cli;
mod docs;
mod fmt;
mod help;
mod output;
mod preview;
mod rename;

fn main() -> std::process::ExitCode {
    let code = match cli::run() {
        Ok(response) => {
            let diagnostics = output::emit(&output::clean(&response.stderr), 0, true);
            let result = output::emit(&response.stdout, response.code, false);
            diagnostics.max(result)
        }
        Err(failure) => output::emit(
            &format!(
                "{}error: {}\nTry 'lsg help'.\n",
                output::clean(&failure.diagnostics),
                output::clean(&failure.message).trim_start_matches("error: ")
            ),
            failure.code,
            true,
        ),
    };
    std::process::ExitCode::from(code)
}
