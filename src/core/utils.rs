use std::fs;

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
}
