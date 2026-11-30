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

use anda::{Exit, Graph, Next, Routed};

use add::{AddNode, AddOutcome};
use delete::{DeleteNode, DeleteOutcome};
use dispatch::{DispatchNode, DispatchOutcome};
use edit::{EditNode, EditOutcome};
use env::{Console, Store, SystemEnv};
use list::{ListNode, ListOutcome};
use load::{LoadNode, LoadOutcome};
use parse::{ParseNode, ParseOutcome};
use report::{ReportNode, ReportOutcome};
use save::{SaveNode, SaveOutcome};
use state::State;

/// Todo file used when `$TODO_FILE` isn't set.
const DEFAULT_FILE: &str = "todo.txt";

/// Names of the nodes in the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Id {
    Parse,
    Load,
    Dispatch,
    List,
    Add,
    Edit,
    Delete,
    Save,
    Report,
}

/// Builds a node together with the router that says where each outcome goes.
/// Outcomes routed to `Next::End` end the program: `ParseOutcome::Invalid`,
/// `LoadOutcome::IoError`, `ListOutcome::Done`, `EditOutcome::NotFound`,
/// `DeleteOutcome::NotFound`, `SaveOutcome::IoError`, `ReportOutcome::Done`.
fn node<E>(id: Id) -> Routed<State, E, Id>
where
    E: Console + Store + 'static,
{
    match id {
        Id::Parse => Routed::new(ParseNode, |o| match o {
            ParseOutcome::Parsed => Next::To(Id::Load),
            ParseOutcome::Invalid => Next::End,
        }),
        Id::Load => Routed::new(LoadNode, |o| match o {
            LoadOutcome::Loaded => Next::To(Id::Dispatch),
            LoadOutcome::IoError => Next::End,
        }),
        Id::Dispatch => Routed::new(DispatchNode, |o| match o {
            DispatchOutcome::List => Next::To(Id::List),
            DispatchOutcome::Add => Next::To(Id::Add),
            DispatchOutcome::Edit => Next::To(Id::Edit),
            DispatchOutcome::Delete => Next::To(Id::Delete),
        }),
        Id::List => Routed::new(ListNode, |o| match o {
            ListOutcome::Done => Next::End,
        }),
        Id::Add => Routed::new(AddNode, |o| match o {
            AddOutcome::Done => Next::To(Id::Save),
        }),
        Id::Edit => Routed::new(EditNode, |o| match o {
            EditOutcome::Done => Next::To(Id::Save),
            EditOutcome::NotFound => Next::End,
        }),
        Id::Delete => Routed::new(DeleteNode, |o| match o {
            DeleteOutcome::Done => Next::To(Id::Save),
            DeleteOutcome::NotFound => Next::End,
        }),
        Id::Save => Routed::new(SaveNode, |o| match o {
            SaveOutcome::Saved => Next::To(Id::Report),
            SaveOutcome::IoError => Next::End,
        }),
        Id::Report => Routed::new(ReportNode, |o| match o {
            ReportOutcome::Done => Next::End,
        }),
    }
}

/// Declares the program: its entry node and the node factory.
fn todo_graph<E>() -> Graph<State, E, Id>
where
    E: Console + Store + 'static,
{
    Graph::new(Id::Parse, node)
}

/// Success iff the program ended on a `Done` outcome.
fn exit_code(exit: &Exit<State, Id>) -> ExitCode {
    if exit.outcome == "Done" {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn main() -> ExitCode {
    let path =
        std::env::var_os("TODO_FILE").map_or_else(|| PathBuf::from(DEFAULT_FILE), PathBuf::from);
    let mut env = SystemEnv::new(path);
    let state = State::new(std::env::args().skip(1));
    let exit = todo_graph().run(state, &mut env);
    exit_code(&exit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use env::ScriptedEnv;
    use parse::USAGE;

    fn run(args: &[&str], env: &mut ScriptedEnv) -> Exit<State, Id> {
        todo_graph().run(State::new(args.iter().copied()), env)
    }

    #[test]
    fn add_saves_then_reports() {
        let mut env = ScriptedEnv::new(&["buy milk"]);
        let exit = run(&["add", "call", "mum"], &mut env);
        assert_eq!(
            (exit.last_node, exit.outcome.as_str()),
            (Id::Report, "Done")
        );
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
        assert_eq!((exit.last_node, exit.outcome.as_str()), (Id::List, "Done"));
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
            (Id::Delete, "NotFound")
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
            (Id::Parse, "Invalid")
        );
        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert!(env.err.ends_with(&format!("{USAGE}\n")));
        assert_eq!(env.out, "");
    }

    #[test]
    fn unreadable_store_fails() {
        let mut env = ScriptedEnv::new(&["a"]).failing_load();
        let exit = run(&["list"], &mut env);
        assert_eq!(
            (exit.last_node, exit.outcome.as_str()),
            (Id::Load, "IoError")
        );
        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert_eq!(env.out, "");
    }

    #[test]
    fn failed_save_reports_nothing_as_done() {
        let mut env = ScriptedEnv::new(&["a"]).failing_save();
        let exit = run(&["add", "b"], &mut env);
        assert_eq!(
            (exit.last_node, exit.outcome.as_str()),
            (Id::Save, "IoError")
        );
        assert_eq!(exit_code(&exit), ExitCode::FAILURE);
        assert_eq!(env.todos, vec!["a"]);
        assert_eq!(env.out, "");
        assert_eq!(env.err_lines(), vec!["Failed to save todos: disk full"]);
    }
}
