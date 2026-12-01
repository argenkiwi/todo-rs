pub trait Console {
    /// Writes one line of regular output.
    fn write_line(&mut self, text: &str);
    /// Writes one line of error output.
    fn error_line(&mut self, text: &str);
}
