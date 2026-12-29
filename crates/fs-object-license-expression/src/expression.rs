//! `LicenseExpression`: a valid SPDX license expression.
//!
//! Pattern: Value Object + Adapter - the foreign `spdx` reader (strict mode, unchanged) decides what is valid; this type keeps the
//! checked text and names the licenses by SPDX id. There is no own parser.

use std::fmt;
use std::str::FromStr;

use crate::LicenseExpressionProblem;

/// The longest text that is looked at; a longer text is refused before any parsing (the work stays bounded).
pub const EXPRESSION_MAX: usize = 512;

/// A valid SPDX license expression (`MIT`, `Apache-2.0 OR MIT`, `GPL-3.0-or-later WITH GCC-exception-3.1`). Two are equal when
/// their text is equal.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LicenseExpression(String);

impl LicenseExpression {
    /// The expression written as `text` (spaces around it do not matter).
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
        Ok(Self(text.to_owned()))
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
