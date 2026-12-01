use std::io::{self, Read};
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = String::new();
    let result = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|_| run(&input, &args));
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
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
