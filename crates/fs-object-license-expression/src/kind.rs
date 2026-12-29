//! `LicenseExpressionKind`: the kind of object "license expression".
//!
//! Pattern: Template method with a sealed call - the kind brings its check, only the contract (`Object::make`) calls it.

use fs_core_objects::{AiCeiling, CheckToken, Declared, Kind, Marking, Sight};

use crate::{LicenseExpression, LicenseExpressionProblem};

/// The kind of object "license expression". Make one with `Object::<LicenseExpressionKind>::make(id, "MIT OR Apache-2.0")`.
#[derive(Clone, Copy, Debug)]
pub struct LicenseExpressionKind;

impl Declared for LicenseExpressionKind {
    const NAME: &'static str = "license-expression";
    const VERSION: u32 = 1;
    const MARKING: Marking = Marking::Open;
    const SIGHT: Sight = Sight::Everyone;
    const AI_CEILING: AiCeiling = AiCeiling::Read;
}

impl Kind for LicenseExpressionKind {
    type Value = LicenseExpression;
    type Problem = LicenseExpressionProblem;

    fn check(
        _token: &CheckToken,
        raw: &str,
    ) -> Result<LicenseExpression, LicenseExpressionProblem> {
        LicenseExpression::parse(raw)
    }

    fn text(value: &LicenseExpression) -> String {
        value.as_str().to_owned()
    }
}
