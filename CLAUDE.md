# CLAUDE.md

## Code style

- The public API is `parse` and `fold`. Its signatures and its behaviour do not change without a new major version: the crate has many users.
- Use totality, not defaults or `unreachable!`. Encode each state in the type, so the compiler checks it.
- Use `_` separators in numeric literals and before type suffixes: `1_000_000`, `1_u64`.
- Use `_ = expr`, not `let _ = expr`, to discard a value.
- Use short names for bindings: `x` for one value, `xs` for a collection. Use descriptive names for functions and types.
- Use `vec![]`, not `Vec::new()`.
- Merge the imports of a crate into one `use`. Put no blank lines between imports.
- Use `foo.rs` with a `foo/` directory, not `foo/mod.rs`.
- Keep visibility minimal: `pub(crate)` or private. `pub` is only for the library API.
- Write zero comments. If code needs a comment, change the code. Exception: one short line for a *why* that the code cannot show.
- Remove dead code: unused functions, types and imports.
- Use `BTreeMap` and `BTreeSet`, not `HashMap` and `HashSet`: `fold` gives one canonical order.
- Use the newest version of a crate when you add it.
- Put a blank line between statements.
- Put bindings into format strings (`"{x}"`). Do not make a `let` binding only for this; use a positional argument for an expression.
- Do not index where it can panic, except in tests.
- Make one assertion in each test. For a table of cases, assert once in a loop.
- Import a trait that you only use for its methods as `Trait as _`.

## Workflow

- Run `cargo check` and `cargo clippy` during development.
- After a code change, make sure that the doc comments and the markdown files are still correct.
- The pre-commit hook (`.crusty-hooks.toml`) runs `cargo +nightly fmt --check`, `cargo machete`, `cargo deny check`, `taplo format --check`, `just fmt --check`, `ast-grep scan` and `ast-grep test`. Never use `--no-verify`.
- Run `just verify` (`cargo ci-clippy` and `cargo nt`) before a commit.
- The CI workflow (`.github/workflows/rust.yml`) also runs `cargo doc`, the doc tests, the `wasm32-unknown-unknown` check (`cargo ci-wasm`), coverage, `cargo crap` and `slopguard`. Run one of them locally with the same command as its job.
- The crate must build for `wasm32-unknown-unknown`: the README promises it. Add no dependency that needs an OS.
- `cargo crap` fails when a function has a CRAP score above 30 (`.cargo-crap.toml`). It reads `lcov.info`: `cargo ci-coverage --lcov --output-path lcov.info`, then `cargo crap --lcov lcov.info --workspace`. Bring a function under the limit with tests or with smaller functions, not with a higher limit or an exclude.
- Run `slopguard scan --no-ai --no-colors --report-unused-disable .` (`slopguard.toml`) after a code change.
- An ast-grep rule goes in `rules/`, with its tests in `rule-tests/`.
- Test a total function with `proptest` when a property is stronger than a few cases.
- A fuzz target goes in `fuzz/fuzz_targets/`, its seeds in `fuzz/seeds/<target>/`, and an input that failed goes in `fuzz/regressions/<target>/` (`fuzz/README.md`). `.github/workflows/fuzz.yml` runs the fuzz checks.
- `build.warnings = "deny"` makes an unused `[dependencies]` entry fatal. `cargo machete` also finds unused `[dev-dependencies]` entries. Put a test-only dependency in `[dev-dependencies]`.
- Run `cargo deny check` before you add a dependency.
