use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub length: usize,
}

impl Span {
    pub fn new(file: impl Into<String>, line: usize, column: usize, length: usize) -> Self {
        Self {
            file: file.into(),
            line,
            column,
            length,
        }
    }

    pub fn synthetic(file: impl Into<String>) -> Self {
        Self {
            file: file.into(),
            line: 1,
            column: 1,
            length: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCategory {
    Lexer,
    Parser,
    Type,
    Semantic,
    Codegen,
    Linker,
    Build,
    Runtime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AeroError {
    pub code: String,
    pub category: ErrorCategory,
    pub span: Span,
    pub description: String,
    pub suggestion: String,
}

impl AeroError {
    pub fn new(
        code: impl Into<String>,
        category: ErrorCategory,
        span: Span,
        description: impl Into<String>,
        suggestion: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            category,
            span,
            description: description.into(),
            suggestion: suggestion.into(),
        }
    }
}

impl fmt::Display for AeroError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "AERO ERROR {}", self.code)?;
        writeln!(f)?;
        writeln!(f, "File: {}", self.span.file)?;
        writeln!(f, "Line: {}", self.span.line)?;
        writeln!(f, "Column: {}", self.span.column)?;
        writeln!(f)?;
        writeln!(f, "Description:")?;
        writeln!(f, "{}", self.description)?;
        writeln!(f)?;
        writeln!(f, "Suggestion:")?;
        write!(f, "{}", self.suggestion)
    }
}

impl std::error::Error for AeroError {}

#[derive(Debug, Default, Clone)]
pub struct DiagnosticBag {
    pub errors: Vec<AeroError>,
}

impl DiagnosticBag {
    pub fn new() -> Self {
        Self { errors: Vec::new() }
    }

    pub fn push(&mut self, err: AeroError) {
        self.errors.push(err);
    }

    pub fn extend(&mut self, other: DiagnosticBag) {
        self.errors.extend(other.errors);
    }

    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    pub fn render_all(&self) -> String {
        self.errors
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join("\n\n----------------------------------------\n\n")
    }
}
