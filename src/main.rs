//! Todo program from `spec.md`.
//!
//! ```text
//!   ┌──────────┐
//!   │  PARSE   ├──Invalid──► (end)
//!   └────┬─────┘
//!        │ Parsed
//!   ┌────▼─────┐
//!   │   LOAD   ├──IoError──► (end)
//!   └────┬─────┘
//!        │ Loaded
//!   ┌────▼─────┐         ┌────────┐
//!   │ DISPATCH ├──List──►│  LIST  ├──Done──► (end)
//!   └────┬─────┘         └────────┘
//!        │               ┌────────┐
//!        ├──Add─────────►│  ADD   ├──Done──────┐
//!        │               ├────────┤            │
//!        ├──Edit────────►│  EDIT  ├──Done──────┤
//!        │               ├────────┤            │
//!        └──Delete──────►│ DELETE ├──Done──────┤
//!                        └───┬────┘            │
//!          (EDIT, DELETE)    │ NotFound        │
//!                            ▼             ┌───▼────┐
//!                          (end)           │  SAVE  ├──IoError──► (end)
//!                                          └───┬────┘
//!                                              │ Saved
//!                                          ┌───▼────┐
//!                                          │ REPORT ├──Done──► (end)
//!                                          └────────┘
//! ```
//!
//! PARSE runs before LOAD so bad arguments never touch the file. DISPATCH
//! is a pure routing node: it picks its outcome from `verb`.
//!
//! Every successful end is a `Done` outcome (LIST, REPORT); every failure
//! ends on a differently named one. [`exit_code`] relies on that.

mod add;
mod delete;
mod dispatch;
mod edit;
mod env;
mod list;
mod load;
mod parse;
mod report;
mod save;
mod state;

use std::path::PathBuf;
use std::process::ExitCode;

use anda::{BuildError, Exit, Graph, GraphBuilder};

use add::{AddNode, AddOutcome};
use delete::{DeleteNode, DeleteOutcome};
use dispatch::{DispatchNode, DispatchOutcome};
use edit::{EditNode, EditOutcome};
use env::{Console, Store, SystemEnv};
use list::ListNode;
use load::{LoadNode, LoadOutcome};
use parse::{ParseNode, ParseOutcome};
use report::ReportNode;
use save::{SaveNode, SaveOutcome};
use state::State;

/// Todo file used when `$TODO_FILE` isn't set.
const DEFAULT_FILE: &str = "todo.txt";

/// Declares the program: nodes and how their outcomes connect.
fn todo_graph<E>() -> Result<Graph<State, E>, BuildError>
where
    E: Console + Store + 'static,
{
    let mut g = GraphBuilder::new();

    let parse = g.add("parse", ParseNode);
    let load = g.add("load", LoadNode);
    let dispatch = g.add("dispatch", DispatchNode);
    let list = g.add("list", ListNode);
    let add = g.add("add", AddNode);
    let edit = g.add("edit", EditNode);
    let delete = g.add("delete", DeleteNode);
    let save = g.add("save", SaveNode);
    let report = g.add("report", ReportNode);

    g.on(parse, ParseOutcome::Parsed, load)
        .on(load, LoadOutcome::Loaded, dispatch)
        .on(dispatch, DispatchOutcome::List, list)
        .on(dispatch, DispatchOutcome::Add, add)
        .on(dispatch, DispatchOutcome::Edit, edit)
        .on(dispatch, DispatchOutcome::Delete, delete)
        .on(add, AddOutcome::Done, save)
        .on(edit, EditOutcome::Done, save)
        .on(delete, DeleteOutcome::Done, save)
        .on(save, SaveOutcome::Saved, report)
        // Unbound, so the program ends: ParseOutcome::Invalid,
        // LoadOutcome::IoError, ListOutcome::Done, EditOutcome::NotFound,
        // DeleteOutcome::NotFound, SaveOutcome::IoError, ReportOutcome::Done.
        .entry(parse);

    g.build()
}

/// Success iff the program ended on a `Done` outcome.
fn exit_code(exit: &Exit<State>) -> ExitCode {
    if exit.outcome == "Done" {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn main() -> Result<ExitCode, BuildError> {
    let path =
        std::env::var_os("TODO_FILE").map_or_else(|| PathBuf::from(DEFAULT_FILE), PathBuf::from);
    let mut env = SystemEnv::new(path);
    let state = State::new(std::env::args().skip(1));
    let exit = todo_graph()?.run(state, &mut env);
    Ok(exit_code(&exit))
}

#[cfg(test)]
mod tests {
    use super::*;
    use env::ScriptedEnv;
    use parse::USAGE;

    fn run(args: &[&str], env: &mut ScriptedEnv) -> Exit<State> {
        todo_graph()
            .unwrap()
            .run(State::new(args.iter().copied()), env)
    }

    #[test]
    fn add_saves_then_reports() {
        let mut env = ScriptedEnv::new(&["buy milk"]);
        let exit = run(&["add", "call", "mum"], &mut env);
        assert_eq!((exit.last_node, exit.outcome.as_str()), ("report", "Done"));
        assert_eq!(exit.steps, 6); // parse, load, dispatch, add, save, report
        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(env.todos, vec!["buy milk", "call mum"]);
        assert_eq!(env.lines(), vec!["Added #2: call mum"]);
        assert_eq!(env.err, "");
    }

    #[test]
    fn no_args_lists_without_saving() {
        let mut env = ScriptedEnv::new(&["a", "b"]);
        let exit = run(&[], &mut env);
        assert_eq!((exit.last_node, exit.outcome.as_str()), ("list", "Done"));
        assert_eq!(exit_code(&exit), ExitCode::SUCCESS);
        assert_eq!(env.lines(), vec!["1. a", "2. b"]);
        assert_eq!(env.saves, 0);
    }

    #[test]
    fn edit_replaces_in_place() {
        let mut env = ScriptedEnv::new(&["a", "b", "c"]);
        run(&["edit", "2", "B"], &mut env);
        assert_eq!(env.todos, vec!["a", "B", "c"]);
        assert_eq!(env.lines(), vec!["Edited #2: B"]);
    }

    #[test]
    fn delete_renumbers_later_todos() {
        let mut env = ScriptedEnv::new(&["a", "b", "c"]);
        run(&["delete", "1"], &mut env);
        run(&["list"], &mut env);
        assert_eq!(env.lines(), vec!["Deleted #1: a", "1. b", "2. c"]);
    }

    #[test]
    fn missing_todo_fails_without_saving() {
        let mut env = ScriptedEnv::new(&["a"]);
        let exit = run(&["delete", "9"], &mut env);
        assert_eq!(
            (exit.last_node, exit.outcome.as_str()),
            ("delete", "NotFound")
        );
        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert_eq!(env.saves, 0);
        assert_eq!(env.err_lines(), vec!["No todo #9 (there are 1)."]);
    }

    #[test]
    fn invalid_args_never_touch_the_store() {
        let mut env = ScriptedEnv::default().forbidding_store();
        let exit = run(&["edit", "x", "y"], &mut env);
        assert_eq!(
            (exit.last_node, exit.outcome.as_str()),
            ("parse", "Invalid")
        );
        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert!(env.err.ends_with(&format!("{USAGE}\n")));
        assert_eq!(env.out, "");
    }

    #[test]
    fn unreadable_store_fails() {
        let mut env = ScriptedEnv::new(&["a"]).failing_load();
        let exit = run(&["list"], &mut env);
        assert_eq!((exit.last_node, exit.outcome.as_str()), ("load", "IoError"));
        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert_eq!(env.out, "");
    }

    #[test]
    fn failed_save_reports_nothing_as_done() {
        let mut env = ScriptedEnv::new(&["a"]).failing_save();
        let exit = run(&["add", "b"], &mut env);
        assert_eq!((exit.last_node, exit.outcome.as_str()), ("save", "IoError"));
        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert_eq!(env.todos, vec!["a"]);
        assert_eq!(env.out, "");
        assert_eq!(env.err_lines(), vec!["Failed to save todos: disk full"]);
    }
}
