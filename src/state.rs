/// The command to run, as parsed from the arguments.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Verb {
    #[default]
    List,
    Add,
    Edit,
    Delete,
}

/// Shared state passed through every node of the todo program.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct State {
    /// Command-line arguments, without the program name.
    pub args: Vec<String>,
    pub verb: Verb,
    /// 1-based todo number given to `edit` / `delete`.
    pub number: usize,
    /// Todo text given to `add` / `edit`.
    pub text: String,
    /// The todo list, in file order.
    pub todos: Vec<String>,
    /// What REPORT displays once the change is saved.
    pub notice: String,
}

impl State {
    pub fn new(args: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            args: args.into_iter().map(Into::into).collect(),
            ..Self::default()
        }
    }

    /// Index into `todos` of the todo `number` refers to, if it exists.
    pub fn index(&self) -> Option<usize> {
        let index = self.number.checked_sub(1)?;
        (index < self.todos.len()).then_some(index)
    }

    /// Error message for a `number` that [`State::index`] can't find.
    pub fn not_found(&self) -> String {
        format!("No todo #{} (there are {}).", self.number, self.todos.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(number: usize, todos: &[&str]) -> State {
        State {
            number,
            todos: todos.iter().map(|todo| todo.to_string()).collect(),
            ..State::default()
        }
    }

    #[test]
    fn index_is_number_minus_one_when_in_range() {
        assert_eq!(with(1, &["a", "b"]).index(), Some(0));
        assert_eq!(with(2, &["a", "b"]).index(), Some(1));
    }

    #[test]
    fn index_is_none_out_of_range() {
        assert_eq!(with(0, &["a"]).index(), None);
        assert_eq!(with(2, &["a"]).index(), None);
        assert_eq!(with(1, &[]).index(), None);
    }
}
