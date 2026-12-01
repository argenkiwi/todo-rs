use anda::Node;

use crate::ports::{Console, Store};
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SaveOutcome {
    Saved,
    /// The store couldn't be written.
    IoError,
}

/// Writes `todos` back to the store.
pub struct SaveNode;

impl<E: Console + Store> Node<State, E> for SaveNode {
    type Outcome = SaveOutcome;

    fn run(&mut self, state: State, env: &mut E) -> (State, SaveOutcome) {
        match env.save(&state.todos) {
            Ok(()) => (state, SaveOutcome::Saved),
            Err(e) => {
                env.error_line(&format!("Failed to save todos: {e}"));
                (state, SaveOutcome::IoError)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;

    fn with_todos() -> State {
        State {
            todos: vec!["a".into(), "b".into()],
            ..State::default()
        }
    }

    #[test]
    fn saves_todos() {
        let mut env = ScriptedEnv::new(&[]);
        let (_, outcome) = SaveNode.run(with_todos(), &mut env);
        assert_eq!(outcome, SaveOutcome::Saved);
        assert_eq!(env.todos, vec!["a", "b"]);
        assert_eq!(env.saves, 1);
    }

    #[test]
    fn reports_write_errors() {
        let mut env = ScriptedEnv::new(&["old"]).failing_save();
        let (_, outcome) = SaveNode.run(with_todos(), &mut env);
        assert_eq!(outcome, SaveOutcome::IoError);
        assert_eq!(env.todos, vec!["old"]);
        assert_eq!(env.err_lines(), vec!["Failed to save todos: disk full"]);
    }
}
