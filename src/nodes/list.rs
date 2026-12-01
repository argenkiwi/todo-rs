use anda::Node;

use crate::ports::Console;
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ListOutcome {
    Done,
}

/// Displays the todos with their numbers. Its only outcome is meant to be
/// left unbound, which ends the program.
pub struct ListNode;

impl<E: Console> Node<State, E> for ListNode {
    type Outcome = ListOutcome;

    fn run(&mut self, state: State, console: &mut E) -> (State, ListOutcome) {
        if state.todos.is_empty() {
            console.write_line("No todos.");
        }
        // Right-align numbers so the texts line up past #9.
        let width = state.todos.len().to_string().len();
        for (i, todo) in state.todos.iter().enumerate() {
            console.write_line(&format!("{:>width$}. {todo}", i + 1));
        }
        (state, ListOutcome::Done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;

    fn list(todos: &[String]) -> Vec<String> {
        let mut env = ScriptedEnv::default();
        let state = State {
            todos: todos.to_vec(),
            ..State::default()
        };
        let (_, outcome) = ListNode.run(state, &mut env);
        assert_eq!(outcome, ListOutcome::Done);
        env.lines().into_iter().map(str::to_owned).collect()
    }

    #[test]
    fn empty_list() {
        assert_eq!(list(&[]), vec!["No todos."]);
    }

    #[test]
    fn numbers_from_one() {
        assert_eq!(list(&["a".into(), "b".into()]), vec!["1. a", "2. b"]);
    }

    #[test]
    fn aligns_numbers() {
        let todos: Vec<String> = (1..=10).map(|n| format!("t{n}")).collect();
        let lines = list(&todos);
        assert_eq!(lines[0], " 1. t1");
        assert_eq!(lines[9], "10. t10");
    }
}
