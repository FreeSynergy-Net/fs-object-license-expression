# Open work - fs-object-license-expression

- [ ] 29.12. The land head needs the indexed `fs-core-objects` 0.11.0 (now a CI patch by sha), the registry lock and no patch; the wasm32 check; the line for this crate in the wasm crate list of the release tool.
- [ ] 29.12. Check that `spdx` 0.13 in strict mode refuses every row of `tests/declaration.rs` and accepts the good ones (read the first CI run); add the shared cases file once `fs-data-licenses` exists.
- [ ] 29.12. `license_ids` lists an id as written; mapping a deprecated id or a `+` suffix to the current id is the data repo's answer (`fs-data-licenses`), not this crate's.
