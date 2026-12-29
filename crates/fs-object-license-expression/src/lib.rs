//! Pattern: Value kind of the object contract - the SPDX license expression as a kind of object (`LicenseExpressionKind`), with its
//! value [`LicenseExpression`] and its refusal [`LicenseExpressionProblem`].
//!
//! The text is read by the foreign `spdx` crate in strict mode, unchanged: what it refuses (a lax spelling, an unknown id, a
//! deprecated id, an unbalanced bracket) is refused here. The value names the licenses it refers to by SPDX id
//! ([`LicenseExpression::license_ids`]); the license objects themselves are data (`fs-data-licenses`), never copied in here.
//!
//! Not here: the license list, the policy (which licences are allowed) and the check over a dependency tree (`fs-module-licenses`,
//! `fs-operator-code`).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod expression;
mod kind;
mod problem;

pub use expression::{EXPRESSION_MAX, LicenseExpression};
pub use kind::LicenseExpressionKind;
pub use problem::LicenseExpressionProblem;
