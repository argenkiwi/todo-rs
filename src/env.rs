//! Effect traits (ports) used by the todo nodes, and their implementations.
//!
//! Nodes never touch stdout/stderr or the file system directly. They bound
//! the graph environment `E` by the traits below and call through it, so a
//! test can run the same graph against [`ScriptedEnv`].

use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

pub trait Console {
    /// Writes one line of regular output.
    fn write_line(&mut self, text: &str);
    /// Writes one line of error output.
    fn error_line(&mut self, text: &str);
}

/// Where the todo list lives.
pub trait Store {
    /// Returns the todos in order. A store that doesn't exist yet is empty.
    fn load(&mut self) -> io::Result<Vec<String>>;
    /// Replaces the stored todos.
    fn save(&mut self, todos: &[String]) -> io::Result<()>;
}

/// The real world: stdout, stderr and a text file with one todo per line.
pub struct SystemEnv {
    path: PathBuf,
}

impl SystemEnv {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Prefixes `e` with the file path, so messages say which file failed.
    fn with_path(&self, e: io::Error) -> io::Error {
        io::Error::new(e.kind(), format!("{}: {e}", self.path.display()))
    }
}

impl Console for SystemEnv {
    fn write_line(&mut self, text: &str) {
        let _ = writeln!(io::stdout().lock(), "{text}");
    }

    fn error_line(&mut self, text: &str) {
        let _ = writeln!(io::stderr().lock(), "{text}");
    }
}

impl Store for SystemEnv {
    fn load(&mut self) -> io::Result<Vec<String>> {
        match fs::read_to_string(&self.path) {
            Ok(text) => Ok(text.lines().map(str::to_owned).collect()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(self.with_path(e)),
        }
    }

    /// Writes to a sibling temporary file first and renames it into place,
    /// so a failed write never leaves a half-written list behind.
    fn save(&mut self, todos: &[String]) -> io::Result<()> {
        let text: String = todos.iter().map(|todo| format!("{todo}\n")).collect();
        let mut tmp = self.path.clone().into_os_string();
        tmp.push(".tmp");
        fs::write(&tmp, text)
            .and_then(|()| fs::rename(&tmp, &self.path))
            .map_err(|e| self.with_path(e))
    }
}

/// Deterministic environment for tests: the "file" is an in-memory list and
/// all output is captured.
#[cfg(test)]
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

#[cfg(test)]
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

#[cfg(test)]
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

#[cfg(test)]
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A path in the system temp dir that no other test uses.
    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("todo-test-{}-{name}.txt", std::process::id()))
    }

    #[test]
    fn missing_file_is_empty() {
        let mut env = SystemEnv::new(temp_path("missing"));
        assert_eq!(env.load().unwrap(), Vec::<String>::new());
    }

    #[test]
    fn save_then_load_round_trips() {
        let path = temp_path("round-trip");
        let mut env = SystemEnv::new(&path);
        let todos = vec!["buy milk".to_string(), "call mum".to_string()];
        env.save(&todos).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "buy milk\ncall mum\n");
        assert_eq!(env.load().unwrap(), todos);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn errors_name_the_file() {
        let path = temp_path("no-such-dir").join("todo.txt");
        let e = SystemEnv::new(&path).save(&[]).unwrap_err();
        assert!(e.to_string().contains(&path.display().to_string()));
    }
}
