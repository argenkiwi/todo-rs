use anda::Node;

use crate::ports::Console;
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EditOutcome {
    Done,
    /// There's no todo `number`; `todos` is unchanged.
    NotFound,
}

/// Replaces todo `number` with `text`. Uses the console only to report a
/// missing todo; REPORT announces the change once SAVE succeeds.
pub struct EditNode;

impl<E: Console> Node<State, E> for EditNode {
    type Outcome = EditOutcome;

    fn run(&mut self, mut state: State, console: &mut E) -> (State, EditOutcome) {
        let Some(index) = state.index() else {
            console.error_line(&state.not_found());
            return (state, EditOutcome::NotFound);
        };
        state.todos[index] = state.text.clone();
        state.notice = format!("Edited #{}: {}", state.number, state.text);
        (state, EditOutcome::Done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;

    fn edit(number: usize) -> (State, EditOutcome, ScriptedEnv) {
        let state = State {
            number,
            text: "new".into(),
            todos: vec!["a".into(), "b".into()],
            ..State::default()
        };
        let mut env = ScriptedEnv::default();
        let (state, outcome) = EditNode.run(state, &mut env);
        (state, outcome, env)
    }

    #[test]
    fn replaces_text() {
        let (state, outcome, env) = edit(2);
        assert_eq!(outcome, EditOutcome::Done);
        assert_eq!(state.todos, vec!["a", "new"]);
        assert_eq!(state.notice, "Edited #2: new");
        assert_eq!(env.out, "");
    }

    #[test]
    fn missing_todo() {
        let (state, outcome, env) = edit(3);
        assert_eq!(outcome, EditOutcome::NotFound);
        assert_eq!(state.todos, vec!["a", "b"]);
        assert_eq!(env.err_lines(), vec!["No todo #3 (there are 2)."]);
    }
}
