//! Source positions and structured diagnostics.
use std::fmt;
/// A byte range in UTF-8 source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}
/// A stable diagnostic code and a source location.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub message: String,
    pub span: Span,
}
impl Diagnostic {
    pub fn new(code: &'static str, message: impl Into<String>, span: Span) -> Self {
        Self {
            code,
            message: message.into(),
            span,
        }
    }
    /// Return one-based line and Unicode scalar column for a valid byte offset.
    pub fn position(&self, source: &str) -> (usize, usize) {
        let mut end = self.span.start.min(source.len());
        while !source.is_char_boundary(end) {
            end -= 1;
        }
        let prefix = &source[..end];
        (
            prefix.bytes().filter(|&b| b == b'\n').count() + 1,
            prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1,
        )
    }
}
impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "error[{}]: {}", self.code, self.message)
    }
}
impl std::error::Error for Diagnostic {}

/// Identifies a source within one `SourceManager`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SourceId(usize);

/// An immutable UTF-8 source and its line index.
#[derive(Clone, Debug)]
pub struct SourceFile {
    name: String,
    text: String,
    line_starts: Vec<usize>,
}

impl SourceFile {
    /// Human-readable name, such as a path or `<repl>`.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// Complete UTF-8 contents.
    pub fn text(&self) -> &str {
        &self.text
    }
    /// Return a one-based line and Unicode scalar column for a character boundary.
    /// The offset at EOF is valid; out-of-range and mid-character offsets are rejected.
    pub fn position(&self, offset: usize) -> Option<(usize, usize)> {
        if offset > self.text.len() || !self.text.is_char_boundary(offset) {
            return None;
        }
        let line = self.line_starts.partition_point(|&start| start <= offset) - 1;
        let column = self.text[self.line_starts[line]..offset].chars().count() + 1;
        Some((line + 1, column))
    }
    /// Return the source covered by a valid UTF-8 byte span.
    pub fn slice(&self, span: Span) -> Option<&str> {
        self.text.get(span.start..span.end)
    }
}

/// Owns multiple sources, including loaded files and in-memory input.
#[derive(Default, Debug)]
pub struct SourceManager {
    files: Vec<SourceFile>,
}
impl SourceManager {
    /// Create an empty source manager.
    pub fn new() -> Self {
        Self::default()
    }
    /// Register an in-memory source and return its stable identifier.
    pub fn add(&mut self, name: impl Into<String>, text: impl Into<String>) -> SourceId {
        let text = text.into();
        let mut line_starts = vec![0];
        line_starts.extend(text.match_indices('\n').map(|(index, _)| index + 1));
        let id = SourceId(self.files.len());
        self.files.push(SourceFile {
            name: name.into(),
            text,
            line_starts,
        });
        id
    }
    /// Load a UTF-8 file, preserving I/O and invalid UTF-8 errors.
    pub fn load(&mut self, path: impl AsRef<std::path::Path>) -> std::io::Result<SourceId> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path)?;
        Ok(self.add(path.display().to_string(), text))
    }
    /// Look up a source by identifier.
    pub fn get(&self, id: SourceId) -> Option<&SourceFile> {
        self.files.get(id.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_source_has_valid_eof_position() {
        let mut manager = SourceManager::new();
        let id = manager.add("empty", "");
        assert_eq!(manager.get(id).unwrap().position(0), Some((1, 1)));
    }
}
