//! Why a text is no SPDX license expression.
//!
//! Pattern: Value Object - a closed list of faults with a stable kebab word each.

use std::fmt;

/// Why a text is no SPDX license expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LicenseExpressionProblem {
    /// Nothing typed.
    Empty,
    /// Longer than [`crate::EXPRESSION_MAX`] bytes (checked before any parsing).
    TooLong,
    /// The foreign reader refuses the text (a lax spelling, an unknown or deprecated id, a broken bracket, an operator in the wrong place).
    Syntax,
}

impl LicenseExpressionProblem {
    /// The stable word of the fault.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Empty => "license-expression-empty",
            Self::TooLong => "license-expression-too-long",
            Self::Syntax => "license-expression-syntax",
        }
    }
}

impl fmt::Display for LicenseExpressionProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for LicenseExpressionProblem {}
