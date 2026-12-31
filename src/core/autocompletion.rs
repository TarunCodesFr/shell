use rustyline::error::ReadlineError;
use rustyline::{
    Cmd, ConditionalEventHandler, DefaultEditor, Event, EventContext, EventHandler, KeyCode,
    KeyEvent, Modifiers, RepeatCount, Result,
};
use std::io::{self, Write};

struct TabHandler;

impl ConditionalEventHandler for TabHandler {
    fn handle(&self, _: &Event, _: RepeatCount, _: bool, _: &EventContext) -> Option<Cmd> {
        print!("\r\nTAB!\r\n>> ");
        let _ = io::stdout().flush();
        Some(Cmd::Noop)
    }
}

fn main() -> Result<()> {
    let mut rl = DefaultEditor::new()?;

    rl.bind_sequence(
        KeyEvent(KeyCode::Tab, Modifiers::NONE),
        EventHandler::Conditional(Box::new(TabHandler)),
    );

    loop {
        match rl.readline(">> ") {
            Ok(line) => println!("Line: {line}"),
            Err(ReadlineError::Interrupted) => break,
            Err(ReadlineError::Eof) => break,
            Err(err) => {
                println!("Error: {err:?}");
                break;
            }
        }
    }

    Ok(())
}
