use anda::Node;

use crate::ports::Console;
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeleteOutcome {
    Done,
    /// There's no todo `number`; `todos` is unchanged.
    NotFound,
}

/// Removes todo `number`, renumbering the ones after it. Uses the console
/// only to report a missing todo; REPORT announces the change once SAVE
/// succeeds.
pub struct DeleteNode;

impl<E: Console> Node<State, E> for DeleteNode {
    type Outcome = DeleteOutcome;

    fn run(&mut self, mut state: State, console: &mut E) -> (State, DeleteOutcome) {
        let Some(index) = state.index() else {
            console.error_line(&state.not_found());
            return (state, DeleteOutcome::NotFound);
        };
        let removed = state.todos.remove(index);
        state.notice = format!("Deleted #{}: {removed}", state.number);
        (state, DeleteOutcome::Done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;

    fn delete(number: usize) -> (State, DeleteOutcome, ScriptedEnv) {
        let state = State {
            number,
            todos: vec!["a".into(), "b".into(), "c".into()],
            ..State::default()
        };
        let mut env = ScriptedEnv::default();
        let (state, outcome) = DeleteNode.run(state, &mut env);
        (state, outcome, env)
    }

    #[test]
    fn removes_todo() {
        let (state, outcome, env) = delete(2);
        assert_eq!(outcome, DeleteOutcome::Done);
        assert_eq!(state.todos, vec!["a", "c"]);
        assert_eq!(state.notice, "Deleted #2: b");
        assert_eq!(env.out, "");
    }

    #[test]
    fn missing_todo() {
        let (state, outcome, env) = delete(4);
        assert_eq!(outcome, DeleteOutcome::NotFound);
        assert_eq!(state.todos.len(), 3);
        assert_eq!(env.err_lines(), vec!["No todo #4 (there are 3)."]);
    }
}
