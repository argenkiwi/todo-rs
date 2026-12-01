//! Effect traits (ports). Nodes bound the graph environment `E` by the ports
//! they use and call through it, never touching stdout/stderr or the file
//! system directly.

mod console;
mod store;

pub use console::Console;
pub use store::Store;
