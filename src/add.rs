use anda::Node;

use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AddOutcome {
    Done,
}

/// Appends `text` to `todos`. Pure: works with any environment. It doesn't
/// announce the change; REPORT does that once SAVE succeeds.
pub struct AddNode;

impl<E> Node<State, E> for AddNode {
    type Outcome = AddOutcome;

    fn run(&mut self, mut state: State, _: &mut E) -> (State, AddOutcome) {
        state.todos.push(state.text.clone());
        state.notice = format!("Added #{}: {}", state.todos.len(), state.text);
        (state, AddOutcome::Done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_and_sets_notice() {
        let state = State {
            text: "c".into(),
            todos: vec!["a".into(), "b".into()],
            ..State::default()
        };
        let (state, outcome) = AddNode.run(state, &mut ());
        assert_eq!(outcome, AddOutcome::Done);
        assert_eq!(state.todos, vec!["a", "b", "c"]);
        assert_eq!(state.notice, "Added #3: c");
    }
}
