use is_executable::IsExecutable;
use std::env;
use std::fs;
#[path = "core/autocompletion.rs"]
mod autocompletion;
#[path = "core/builtin/echo.rs"]
mod echo;
#[path = "core/utils.rs"]
mod utils;
#[allow(unused_imports)]
#[warn(unused_variables)]
// use std::io::{self, Write};
use std::io;
use std::io::Write;
use std::path;
use std::path::Path;
use std::process::Command;

// this function's logic isn't enterily mine so i took some help writing this
fn parse_line(input: &str) -> Vec<String> {
    let mut in_quote: bool = false;
    let mut current = String::new();
    let mut tokens: Vec<String> = Vec::new();
    let mut escaped: bool = false;

    for c in input.chars() {
        if escaped {
            current.push(c);
            escaped = false;
            continue;
        } else if c == '\\' {
            escaped = true;
            continue;
        } else if c == '\'' {
            in_quote = !in_quote;
        } else if c.is_whitespace() && !in_quote {
            if !current.is_empty() {
                // current.push_str(input);
                tokens.push(current.clone());
                current.clear();
            }
        } else {
            current.push(c);
        }
    }

    if !current.is_empty() {
        tokens.push(current);
    }

    // operator_thing(&tokens);
    return tokens;
}

fn main() {
    let builtin_commands: Vec<&str> = vec!["echo", "exit", "pwd", "cd"];
    loop {
        let mut user_input = String::new();
        print!("$ ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut user_input).unwrap();

        let input = user_input.trim();
        let mut parts = input.split_whitespace();
        // let command = parts.next().unwrap_or("");
        // let args: Vec<&str> = parts.collect();

        let tokens = parse_line(input);
        let command = tokens.first().map(String::as_str).unwrap_or("");
        let mut args: Vec<&str> = tokens.iter().skip(1).map(String::as_str).collect();
        let mut i = 0;
        while i < args.len() {
            if args[i] == ">" || args[i] == "2>" || args[i] == ">>" || args[i] == "2>>" {
                args.remove(i);
                if i < args.len() {
                    args.remove(i);
                }
            } else {
                i += 1;
            }
        }
        match command {
            "hello" => {
                println!("hello back!");
            }
            "echo" => {
                echo::echo(args.join(" "));
            }

            "cd" => {
                let first_arg = args.first().unwrap();
                let first_arg_path = Path::new(first_arg);
                fn change_to_aboslute_path(target_dir: &Path) -> std::io::Result<()> {
                    env::set_current_dir(target_dir)?;

                    println!("Current directory: {:?}", env::current_dir()?);
                    Ok(())
                }
                if first_arg.starts_with("/") {
                    if first_arg_path.is_dir() {
                        let _ = change_to_aboslute_path(first_arg_path);
                    } else {
                        println!(
                            "cd: {}: No such file or directory",
                            first_arg_path.display()
                        );
                    }
                } else if first_arg.starts_with("../") || first_arg.starts_with("..") {
                    if let Some(parent) = first_arg_path.parent() {
                        // println!("{:?}: changed to", parent);
                        let _ = env::set_current_dir("../");
                    }
                } else if first_arg.starts_with("./") {
                    let current_dir = env::current_dir();
                    let current_dir2 = &current_dir.unwrap();
                    let sub_dir: Vec<&str> = first_arg.split("./").collect();
                    let sub_dir2 = &sub_dir[1];
                    let current_dir_format = format!("{}/{sub_dir2}", current_dir2.display());
                    let sub_dir_path = Path::new(&current_dir_format);
                    if sub_dir_path.is_dir() {
                        println!("changed to: {}", &sub_dir_path.display());
                        let _ = change_to_aboslute_path(&sub_dir_path);
                    } else {
                        println!("{}: No such directory", &sub_dir2);
                    }
                } else if *first_arg == "~" {
                    fn go_home() -> io::Result<()> {
                        let home = env::home_dir().ok_or_else(|| {
                            io::Error::new(io::ErrorKind::NotFound, "Home directory not found")
                        })?;

                        env::set_current_dir(home)
                    }
                    let _ = go_home();
                }
            }

            "pwd" => {
                // only the dyn box is not my logic aka ai :<

                fn return_pwd() -> Result<(), Box<dyn std::error::Error>> {
                    let path = env::current_dir()?;
                    println!("{}", path.display());
                    Ok(())
                }

                let _ = return_pwd();
            }

            "type" => {
                let first_arg = args.first();
                if let Some(args) = first_arg {
                    if builtin_commands.contains(args) {
                        println!("{} is a shell command", args);
                    } else {
                        let env_path = env::var("PATH").expect("path is not initialized");
                        let sep_env_path: Vec<&str> = env_path.split(":").collect();
                        let mut i = 0;

                        if let Some(name) = first_arg {
                            loop {
                                if i < sep_env_path.len() {
                                    let dir = &sep_env_path[i];
                                    let whole_path = format!("{}/{}", dir, name);
                                    let path = Path::new(&whole_path);
                                    if path.is_executable() {
                                        println!("{whole_path}");
                                        // let run_program_from_path =
                                        //     Command::new(whole_path).output().unwrap();
                                        // let formatted_output =
                                        //     String::from_utf8_lossy(&run_program_from_path.stdout);
                                        // for line in formatted_output.lines() {
                                        //     println!("{}", line);
                                        //
                                        //     // operator_thing(&tokens, line);
                                        // }

                                        break;
                                    } else {
                                        i += 1;
                                    }
                                } else {
                                    println!("{}: command not recogised", first_arg.unwrap());
                                    break;
                                }
                            }
                        }
                    }
                } else {
                    println!("missing arguments!")
                }
            }

            "test" => {
                let env_path = env::var("PATH").expect("path is not initialized");
                let sep_env_path: Vec<&str> = env_path.split(":").collect();
                let first_arg = args.first();
                if let Some(name) = first_arg {
                    let mut i = 0;
                    loop {
                        let dir = sep_env_path[i];
                        let whole_path = format!("{}/{}", dir, name);
                        let path = Path::new(&whole_path);
                        // println!("{dir}");
                        if path.is_executable() {
                            println!("{whole_path}");
                            break;
                        } else {
                            i += 1;
                        }
                    }
                } else {
                    println!("missing args")
                }
            }

            "exit" => {
                break;
            }

            _ => {
                // println!("{}: command not found", user_input.trim());
                // let first_arg = args.first();

                // parse_line(input);

                let env_path = env::var("PATH").expect("path is not initialized");
                let sep_env_path: Vec<&str> = env_path.split(":").collect();
                let mut i = 0;
                loop {
                    if i < sep_env_path.len() {
                        let dir = &sep_env_path[i];
                        let whole_path = format!("{}/{}", dir, command);
                        let path = Path::new(&whole_path);
                        if path.is_executable() {
                            // println!("{whole_path}");
                            let run_program_from_path =
                                Command::new(whole_path).args(&args).output().unwrap();
                            let formatted_output =
                                String::from_utf8_lossy(&run_program_from_path.stdout);
                            let formatted_error =
                                String::from_utf8_lossy(&run_program_from_path.stderr);
                            let has_stderr_redirect = tokens.iter().any(|t| t == "2>");
                            let has_stdout_append = tokens.iter().any(|t| t == ">>");

                            let has_stderr_append = tokens.iter().any(|t| t == "2>>");

                            if has_stdout_append {
                                utils::append_stdout_operator(&tokens, &formatted_output);
                            } else {
                                if has_stderr_append {
                                    utils::append_stderr_operator(&tokens, &formatted_error);
                                }
                                if has_stderr_redirect {
                                    utils::stderr_operator(&tokens, &formatted_error);
                                } else {
                                    for line in formatted_error.lines() {
                                        println!("{}", line);
                                    }
                                }

                                if utils::stdout_operator(&tokens, &formatted_output) {
                                } else {
                                    for line in formatted_output.lines() {
                                        println!("{}", line);
                                    }
                                }
                            }
                            break;
                        } else {
                            i += 1;
                        }
                    } else {
                        println!("{} command not recogised", command);
                        break;
                    }
                }
            }
        }
    }
}

// fn check_exe_file(path: &Path, name: &str) -> bool {
//     if path.is_executable() {
//         return true;
//     } else {
//         return false;
//     }
// }
