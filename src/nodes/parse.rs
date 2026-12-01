use anda::Node;

use crate::ports::Console;
use crate::state::{State, Verb};

pub const USAGE: &str = "\
Usage:
  todo [list]
  todo add <text>
  todo edit <n> <text>
  todo delete <n>";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParseOutcome {
    /// `verb`, and `number` / `text` where the verb needs them, are set.
    Parsed,
    /// The arguments aren't a valid command; the state is unchanged.
    Invalid,
}

/// Turns `args` into `verb`, `number` and `text`. Uses the console only to
/// report invalid arguments.
pub struct ParseNode;

impl<E: Console> Node<State, E> for ParseNode {
    type Outcome = ParseOutcome;

    fn run(&mut self, mut state: State, console: &mut E) -> (State, ParseOutcome) {
        match parse(&state.args) {
            Ok(command) => {
                (state.verb, state.number, state.text) = command;
                (state, ParseOutcome::Parsed)
            }
            Err(message) => {
                console.error_line(&message);
                console.error_line(USAGE);
                (state, ParseOutcome::Invalid)
            }
        }
    }
}

type Command = (Verb, usize, String);

fn parse(args: &[String]) -> Result<Command, String> {
    let Some((verb, rest)) = args.split_first() else {
        return Ok((Verb::List, 0, String::new()));
    };
    match verb.as_str() {
        "list" => {
            no_more(rest)?;
            Ok((Verb::List, 0, String::new()))
        }
        "add" => Ok((Verb::Add, 0, text(rest)?)),
        "edit" => {
            let (number, rest) = number(rest)?;
            Ok((Verb::Edit, number, text(rest)?))
        }
        "delete" => {
            let (number, rest) = number(rest)?;
            no_more(rest)?;
            Ok((Verb::Delete, number, String::new()))
        }
        other => Err(format!("Unknown command '{other}'.")),
    }
}

fn no_more(rest: &[String]) -> Result<(), String> {
    if rest.is_empty() {
        Ok(())
    } else {
        Err(format!("Unexpected arguments: '{}'.", rest.join(" ")))
    }
}

fn number(rest: &[String]) -> Result<(usize, &[String]), String> {
    let Some((first, rest)) = rest.split_first() else {
        return Err("Missing todo number.".into());
    };
    match first.parse::<usize>() {
        Ok(n) if n > 0 => Ok((n, rest)),
        _ => Err(format!("'{first}' is not a todo number (1, 2, 3, ...).")),
    }
}

fn text(rest: &[String]) -> Result<String, String> {
    let joined = rest.join(" ");
    let text = joined.trim();
    if text.is_empty() {
        return Err("Missing todo text.".into());
    }
    // The todo's line number is its id, so it must stay on one line.
    if text.contains(['\n', '\r']) {
        return Err("Todo text must fit on one line.".into());
    }
    Ok(text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;

    fn parse_args(args: &[&str]) -> (State, ParseOutcome, ScriptedEnv) {
        let mut env = ScriptedEnv::default();
        let (state, outcome) = ParseNode.run(State::new(args.iter().copied()), &mut env);
        (state, outcome, env)
    }

    fn parsed(args: &[&str]) -> (Verb, usize, String) {
        let (state, outcome, env) = parse_args(args);
        assert_eq!(outcome, ParseOutcome::Parsed, "stderr: {}", env.err);
        assert_eq!(env.err, "");
        (state.verb, state.number, state.text)
    }

    fn invalid(args: &[&str]) -> String {
        let (state, outcome, env) = parse_args(args);
        assert_eq!(outcome, ParseOutcome::Invalid);
        assert_eq!(state, State::new(args.iter().copied()), "state changed");
        assert!(env.err.ends_with(&format!("{USAGE}\n")));
        env.err_lines()[0].to_owned()
    }

    #[test]
    fn no_args_lists() {
        assert_eq!(parsed(&[]), (Verb::List, 0, String::new()));
    }

    #[test]
    fn list() {
        assert_eq!(parsed(&["list"]), (Verb::List, 0, String::new()));
    }

    #[test]
    fn add_joins_words() {
        assert_eq!(
            parsed(&["add", "buy", " milk "]),
            (Verb::Add, 0, "buy  milk".into())
        );
    }

    #[test]
    fn edit() {
        assert_eq!(
            parsed(&["edit", "2", "call mum"]),
            (Verb::Edit, 2, "call mum".into())
        );
    }

    #[test]
    fn delete() {
        assert_eq!(parsed(&["delete", "3"]), (Verb::Delete, 3, String::new()));
    }

    #[test]
    fn unknown_verb() {
        assert_eq!(invalid(&["frob"]), "Unknown command 'frob'.");
    }

    #[test]
    fn extra_arguments() {
        assert_eq!(invalid(&["list", "all"]), "Unexpected arguments: 'all'.");
        assert_eq!(invalid(&["delete", "1", "2"]), "Unexpected arguments: '2'.");
    }

    #[test]
    fn missing_or_blank_text() {
        assert_eq!(invalid(&["add"]), "Missing todo text.");
        assert_eq!(invalid(&["add", "  "]), "Missing todo text.");
        assert_eq!(invalid(&["edit", "1"]), "Missing todo text.");
    }

    #[test]
    fn multi_line_text() {
        assert_eq!(invalid(&["add", "a\nb"]), "Todo text must fit on one line.");
    }

    #[test]
    fn bad_numbers() {
        assert_eq!(invalid(&["delete"]), "Missing todo number.");
        for bad in ["0", "-1", "x", "1.5"] {
            assert_eq!(
                invalid(&["delete", bad]),
                format!("'{bad}' is not a todo number (1, 2, 3, ...).")
            );
        }
    }
}
