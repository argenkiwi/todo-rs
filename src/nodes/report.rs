use anda::Node;

use crate::ports::Console;
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReportOutcome {
    Done,
}

/// Displays `notice`, the change that was just saved. Its only outcome is
/// meant to be left unbound, which ends the program.
pub struct ReportNode;

impl<E: Console> Node<State, E> for ReportNode {
    type Outcome = ReportOutcome;

    fn run(&mut self, state: State, console: &mut E) -> (State, ReportOutcome) {
        console.write_line(&state.notice);
        (state, ReportOutcome::Done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;

    #[test]
    fn prints_notice_and_is_done() {
        let mut env = ScriptedEnv::default();
        let state = State {
            notice: "Added #1: a".into(),
            ..State::default()
        };
        let (_, outcome) = ReportNode.run(state, &mut env);
        assert_eq!(outcome, ReportOutcome::Done);
        assert_eq!(env.lines(), vec!["Added #1: a"]);
    }
}
