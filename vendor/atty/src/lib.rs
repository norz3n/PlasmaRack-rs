//! Terminal detection backed by [`std::io::IsTerminal`].
//!
//! This crate replaces the unmaintained `atty` dependency that `nih_log` pulls
//! in. It exposes the same small API used by the plugin's dependency graph,
//! without the unaligned pointer dereference on Windows (GHSA-g98v-hv3f-hcfr).

use std::io::{stderr, stdin, stdout, IsTerminal};

/// A standard stream handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stream {
    /// Standard input.
    Stdin,
    /// Standard output.
    Stdout,
    /// Standard error.
    Stderr,
}

impl Stream {
    fn is_terminal(self) -> bool {
        match self {
            Stream::Stdin => stdin().is_terminal(),
            Stream::Stdout => stdout().is_terminal(),
            Stream::Stderr => stderr().is_terminal(),
        }
    }
}

/// Returns `true` when the stream is attached to a terminal.
pub fn is(stream: Stream) -> bool {
    stream.is_terminal()
}

/// Returns `true` when the stream is not attached to a terminal.
pub fn isnt(stream: Stream) -> bool {
    !stream.is_terminal()
}
