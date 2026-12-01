use std::io;

use crate::ports::{Console, Store};

/// Deterministic environment for tests: the "file" is an in-memory list and
/// all output is captured.
#[derive(Debug, Default)]
pub struct ScriptedEnv {
    /// Contents of the store; updated by successful saves.
    pub todos: Vec<String>,
    /// Everything written with [`Console::write_line`].
    pub out: String,
    /// Everything written with [`Console::error_line`].
    pub err: String,
    /// Number of successful saves.
    pub saves: usize,
    fail_load: bool,
    fail_save: bool,
    forbid_store: bool,
}

impl ScriptedEnv {
    pub fn new(todos: &[&str]) -> Self {
        Self {
            todos: todos.iter().map(|todo| todo.to_string()).collect(),
            ..Self::default()
        }
    }

    /// Makes [`Store::load`] fail.
    pub fn failing_load(mut self) -> Self {
        self.fail_load = true;
        self
    }

    /// Makes [`Store::save`] fail.
    pub fn failing_save(mut self) -> Self {
        self.fail_save = true;
        self
    }

    /// Makes any use of the store panic, to assert a path never reaches it.
    pub fn forbidding_store(mut self) -> Self {
        self.forbid_store = true;
        self
    }

    pub fn lines(&self) -> Vec<&str> {
        self.out.lines().collect()
    }

    pub fn err_lines(&self) -> Vec<&str> {
        self.err.lines().collect()
    }

    fn check_store_allowed(&self) {
        assert!(
            !self.forbid_store,
            "ScriptedEnv: the store must not be used"
        );
    }
}

impl Console for ScriptedEnv {
    fn write_line(&mut self, text: &str) {
        self.out.push_str(text);
        self.out.push('\n');
    }

    fn error_line(&mut self, text: &str) {
        self.err.push_str(text);
        self.err.push('\n');
    }
}

impl Store for ScriptedEnv {
    fn load(&mut self) -> io::Result<Vec<String>> {
        self.check_store_allowed();
        if self.fail_load {
            return Err(io::Error::other("disk unreadable"));
        }
        Ok(self.todos.clone())
    }

    fn save(&mut self, todos: &[String]) -> io::Result<()> {
        self.check_store_allowed();
        if self.fail_save {
            return Err(io::Error::other("disk full"));
        }
        self.todos = todos.to_vec();
        self.saves += 1;
        Ok(())
    }
}
