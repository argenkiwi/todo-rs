use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use crate::ports::{Console, Store};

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
