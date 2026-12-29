//! `LicenseExpression`: a valid SPDX license expression.
//!
//! Pattern: Value Object + Adapter - the foreign `spdx` reader (strict mode, unchanged) decides what is valid; this type keeps the
//! checked text and names the licenses by SPDX id. There is no own parser.

use std::fmt;
use std::str::FromStr;

use crate::LicenseExpressionProblem;

/// The longest text that is looked at; a longer text is refused before any parsing (the work stays bounded).
pub const EXPRESSION_MAX: usize = 512;

/// One spelling per expression: runs of white space become one space, none stands inside a bracket (`( MIT )` is `(MIT)`), one stands before an opening bracket that follows a word (`AND(X)` is `AND (X)`). Applied only to a text the
/// reader accepted; the words, their case and their order are never touched.
fn canonical(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut previous = '(';
    for c in text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
    {
        let opens_after_word = c == '(' && previous != '(' && previous != ' ';
        let word_after_close = previous == ')' && c != ')' && c != ' ';
        if (opens_after_word || word_after_close) && !out.is_empty() {
            out.push(' ');
        }
        if c == ' ' && (previous == '(' || out.is_empty()) {
            continue;
        }
        if c == ')' && out.ends_with(' ') {
            out.pop();
        }
        out.push(c);
        previous = c;
    }
    out
}

/// A valid SPDX license expression (`MIT`, `Apache-2.0 OR MIT`, `GPL-3.0-or-later WITH GCC-exception-3.1`). Two are equal when
/// their text is equal; the text is kept in one canonical spelling (white space only), so `MIT  OR  X` and `MIT OR X` are one value.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LicenseExpression(String);

impl LicenseExpression {
    /// The expression written as `text` (white space is normalised, see the type).
    ///
    /// # Errors
    /// `Empty` for no text, `TooLong` over [`EXPRESSION_MAX`] bytes, `Syntax` when the foreign reader refuses it.
    pub fn parse(text: &str) -> Result<Self, LicenseExpressionProblem> {
        if text.len() > EXPRESSION_MAX {
            return Err(LicenseExpressionProblem::TooLong);
        }
        let text = text.trim();
        if text.is_empty() {
            return Err(LicenseExpressionProblem::Empty);
        }
        spdx::Expression::parse(text).map_err(|_| LicenseExpressionProblem::Syntax)?;
        Ok(Self(canonical(text)))
    }

    /// The expression as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The SPDX ids of the licenses the expression names, in order of appearance, each once (an exception after `WITH` is not a
    /// license and is not listed; a `-or-later` id is listed as written).
    #[must_use]
    pub fn license_ids(&self) -> Vec<String> {
        let Ok(parsed) = spdx::Expression::parse(&self.0) else {
            return Vec::new();
        };
        let mut ids: Vec<String> = Vec::new();
        for requirement in parsed.requirements() {
            let id = requirement.req.license.to_string();
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids
    }
}

impl fmt::Display for LicenseExpression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for LicenseExpression {
    type Err = LicenseExpressionProblem;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}
