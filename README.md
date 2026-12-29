# fs-object-license-expression

The SPDX license expression (`MIT`, `Apache-2.0 OR MIT`, `GPL-3.0-or-later WITH GCC-exception-3.1`) as a kind of object. The text is read by the foreign `spdx` crate in strict mode, unchanged (no own parser): what it refuses is refused here. The crate brings `LicenseExpression`, `LicenseExpressionKind`, `LicenseExpressionProblem`. The value names the licenses it refers to by SPDX id (`license_ids`); the license objects are data (`fs-data-licenses`). An object is made only through the contract: `Object::<LicenseExpressionKind>::make(id, "MIT OR Apache-2.0")`.

The kind declares: marking `Open`, sight everyone, AI ceiling `Read`. A change of any of them is a change of the kind (the golden row in `tests/declaration.rs`).

Not here: the license list (`fs-data-licenses`), the policy and the links (`fs-module-licenses`), the check over a dependency tree (`fs-operator-code`).

AI participation: written with Claude Sonnet 5.5.
