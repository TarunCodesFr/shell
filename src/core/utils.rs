use std::fs;
use std::fs::OpenOptions;

pub fn stderr_operator(tokens: &[String], output: &str) -> bool {
    let Some(pos) = tokens.iter().position(|s| s == "2>") else {
        return false;
    };
    let Some(value) = tokens.get(pos + 1) else {
        return false;
    };
    fs::write(value, output).is_ok()
}
pub fn stdout_operator(tokens: &[String], output: &str) -> bool {
    let Some(pos) = tokens.iter().position(|s| s == ">") else {
        return false;
    };
    let Some(value) = tokens.get(pos + 1) else {
        return false;
    };
    fs::write(value, output).is_ok()
    // let mut file = OpenOptions::new().create(true).append(true).open(output);
    // writeln!(file, value);
}

// TODO: fix file appending from start of the file instead of the end of the file
pub fn append_stdout_operator(tokens: &[String], output: &str) -> bool {
    let Some(pos) = tokens.iter().position(|s| s == ">>" || s == "1>>") else {
        return false;
    };
    let Some(value) = tokens.get(pos + 1) else {
        return false;
    };
    let file = OpenOptions::new().create(true).append(true).open(value);
    // writeln!(file, value)
    fs::write(value, output).is_ok()
}

pub fn append_stderr_operator(tokens: &[String], output: &str) -> bool {
    let Some(pos) = tokens.iter().position(|s| s == "2>>") else {
        return false;
    };
    let Some(value) = tokens.get(pos + 1) else {
        return false;
    };
    let file = OpenOptions::new().create(true).append(true).open(value);
    // writeln!(file, value)
    println!("inside !!{value}{output}");
    fs::write(value, output).is_ok()
}
