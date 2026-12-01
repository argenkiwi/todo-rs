use anda::Node;

use crate::ports::{Console, Store};
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LoadOutcome {
    /// `todos` holds the stored list.
    Loaded,
    /// The store couldn't be read; `todos` is unchanged.
    IoError,
}

/// Reads the todo list from the store into `todos`.
pub struct LoadNode;

impl<E: Console + Store> Node<State, E> for LoadNode {
    type Outcome = LoadOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, LoadOutcome) {
        match env.load() {
            Ok(todos) => {
                state.todos = todos;
                (state, LoadOutcome::Loaded)
            }
            Err(e) => {
                env.error_line(&format!("Failed to read todos: {e}"));
                (state, LoadOutcome::IoError)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;

    #[test]
    fn loads_todos() {
        let mut env = ScriptedEnv::new(&["a", "b"]);
        let (state, outcome) = LoadNode.run(State::default(), &mut env);
        assert_eq!(outcome, LoadOutcome::Loaded);
        assert_eq!(state.todos, vec!["a", "b"]);
    }

    #[test]
    fn reports_read_errors() {
        let mut env = ScriptedEnv::new(&["a"]).failing_load();
        let (state, outcome) = LoadNode.run(State::default(), &mut env);
        assert_eq!(outcome, LoadOutcome::IoError);
        assert!(state.todos.is_empty());
        assert_eq!(
            env.err_lines(),
            vec!["Failed to read todos: disk unreadable"]
        );
    }
}
