use anda::Node;

use crate::state::{State, Verb};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DispatchOutcome {
    List,
    Add,
    Edit,
    Delete,
}

/// Routes on `verb`: branching on state is just a node whose outcome is
/// picked from it. Pure: works with any environment.
pub struct DispatchNode;

impl<E> Node<State, E> for DispatchNode {
    type Outcome = DispatchOutcome;

    fn run(&mut self, state: State, _: &mut E) -> (State, DispatchOutcome) {
        let outcome = match state.verb {
            Verb::List => DispatchOutcome::List,
            Verb::Add => DispatchOutcome::Add,
            Verb::Edit => DispatchOutcome::Edit,
            Verb::Delete => DispatchOutcome::Delete,
        };
        (state, outcome)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outcome_follows_verb() {
        for (verb, expected) in [
            (Verb::List, DispatchOutcome::List),
            (Verb::Add, DispatchOutcome::Add),
            (Verb::Edit, DispatchOutcome::Edit),
            (Verb::Delete, DispatchOutcome::Delete),
        ] {
            let state = State {
                verb,
                ..State::default()
            };
            let (out, outcome) = DispatchNode.run(state.clone(), &mut ());
            assert_eq!(outcome, expected);
            assert_eq!(out, state);
        }
    }
}
