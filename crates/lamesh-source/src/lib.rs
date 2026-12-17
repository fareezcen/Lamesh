//! Source positions and structured diagnostics.
use std::fmt;
/// A byte range in UTF-8 source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}
/// An additional location associated with a diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    pub span: Span,
    pub message: String,
}
/// A stable diagnostic code and source locations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub message: String,
    pub span: Span,
    pub secondary: Vec<Label>,
    pub help: Option<String>,
}
impl Diagnostic {
    pub fn new(code: &'static str, message: impl Into<String>, span: Span) -> Self {
        Self {
            code,
            message: message.into(),
            span,
            secondary: Vec::new(),
            help: None,
        }
    }
    /// Add a secondary source label.
    pub fn with_label(mut self, span: Span, message: impl Into<String>) -> Self {
        self.secondary.push(Label {
            span,
            message: message.into(),
        });
        self
    }
    /// Add guidance where a correction is known.
    pub fn with_help(mut self, message: impl Into<String>) -> Self {
        self.help = Some(message.into());
        self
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
    /// Return one source line without its newline terminator, using one-based indexing.
    pub fn line(&self, number: usize) -> Option<&str> {
        let start = *self.line_starts.get(number.checked_sub(1)?)?;
        let end = self
            .line_starts
            .get(number)
            .copied()
            .unwrap_or(self.text.len());
        let line = &self.text[start..end];
        let line = line.strip_suffix('\n').unwrap_or(line);
        Some(line.strip_suffix('\r').unwrap_or(line))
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

/// Explain a diagnostic code emitted by the implemented subset.
pub fn explain(code: &str) -> Option<&'static str> {
    match code {
        "E0001" => Some("A string literal is missing its closing quote."),
        "E0002" => Some("A string literal contains an unsupported escape sequence."),
        "E0003" => Some("The lexer encountered an unsupported character."),
        "E0004" => Some("A block comment is missing its closing delimiter."),
        "E0005" => Some(
            "A numeric literal is malformed, out of range, or has an unsupported integer suffix.",
        ),
        "E0006" => Some("A floating-point literal is invalid or out of range."),
        "E0007" => Some("A character literal must contain exactly one valid character."),
        "E0100" => Some("The source does not match the expected syntax."),
        "E0101" => Some("The main function is missing or has an invalid declaration."),
        "E0102" => Some("A statement is not supported in this position."),
        "E0200" => Some("A referenced binding or function was not found."),
        "E0201" => Some("The declared type is not supported."),
        "E0202" => Some("A binding, function, or parameter is declared more than once."),
        "E0203" => Some("A value or operand has an incompatible type."),
        "E0204" => Some("An assignment targets an immutable binding."),
        "E0205" => Some("A function call has the wrong number of arguments."),
        "E0206" => Some("A return statement or function control flow is invalid."),
        "E0207" => Some("A match must cover each variant exactly once or end with a wildcard."),
        "E0400" => Some("The LIR failed validation and cannot be executed."),
        "E0500" => Some("An integer arithmetic operation overflowed."),
        "E0501" => Some("An integer division or remainder used zero as the divisor."),
        "E0505" => Some("An array index is outside its valid range."),
        "E0506" => Some("Printing composite values is not supported."),
        "E0508" => Some("The maximum composite value nesting depth was exceeded."),
        "E0507" => Some("An enum payload access did not match the current variant."),
        "E0504" => Some("The shift count must be non-negative and less than the integer width."),
        "E0503" => Some("A floating-point operation produced a non-finite result."),
        "E0502" => Some("The maximum function call depth was exceeded."),
        _ => None,
    }
}
