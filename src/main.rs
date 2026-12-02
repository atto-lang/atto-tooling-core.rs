mod input;
use std::io;
use std::process::ExitCode;

fn run(input: &str, args: &[String]) -> Result<String, String> {
    let [offset] = args else {
        return Err("usage: atto-tooling-core BYTE_OFFSET".into());
    };
    let offset = offset.parse().map_err(|_| "invalid byte offset")?;
    let (line, column) =
        atto_tooling_core::position(input, offset).ok_or("offset is outside a UTF-8 boundary")?;
    Ok(format!("line={line} utf16_column={column}\n"))
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>();
    let args = match args {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let result = input::text(io::stdin().lock(), 1024 * 1024)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|input| run(&input, &args));
    match result {
        Ok(output) => {
            use std::io::Write;
            match std::io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("stdout: {error}");
                    ExitCode::from(2)
                }
            }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(
            run(include_str!("../examples/input.txt"), &["5".to_owned()]).unwrap(),
            "line=0 utf16_column=3\n"
        );
    }
}
