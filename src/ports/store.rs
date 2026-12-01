use std::io;

/// Where the todo list lives.
pub trait Store {
    /// Returns the todos in order. A store that doesn't exist yet is empty.
    fn load(&mut self) -> io::Result<Vec<String>>;
    /// Replaces the stored todos.
    fn save(&mut self, todos: &[String]) -> io::Result<()>;
}
