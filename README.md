# hostlister

A fork of [`hostlist-parser`](https://github.com/whamcloud/hostlist-parser) that adds `fold`, `names`, `_` in host names and exact whitespace rules.

```sh
cargo add hostlister
```

Parses hostlist expressions into a deduped `Vec` of Strings

This library implements hostlist parsing. It takes a hostlist expression and produces a Result of unique hostnames, or a parse error that can be introspected to see issues.

The fn to parse a hostlist is:

```rust
parse(input: &str,) -> Result<Vec<String>, combine::stream::easy::Errors<char, &str, usize>>
```

`names` checks the expression in the same way and gives the same hosts in the same order, one at a time, with the duplicates kept, so that a caller can stop early on a very long list:

```rust
names(input: &str) -> Result<impl Iterator<Item = String>, combine::stream::easy::Errors<char, &str, usize>>
```

To put a limit on a list, take one name more than the limit, and refuse the list when that name comes:

```rust
const MAX: usize = 1_000;

let xs: Vec<String> = hostlister::names("n[1-100000000]")
    .map_err(|e| e.to_string())?
    .take(MAX + 1)
    .collect();

assert!(xs.len() > MAX, "refuse a list of more than {MAX} names");
```

Separate hosts with a comma. Whitespace may stand at the start and at the end of the text, around a comma between two hosts, and inside the brackets after `[`, before `]` and around each `,` and `-`. Whitespace inside a host name, as in `node1 node2`, `node [1-2]` or `n[1 2]`, is an error.

This parser can compile to native code and also with the `wasm32-unknown-unknown` target.

## Folding

`fold` is the inverse of `parse`. It takes host names and returns a canonical hostlist expression:

```rust
assert_eq!(fold(["n1", "n2", "n3", "n5"]), "n[1-3,5]");
assert_eq!(fold(["oss01-ib", "oss02-ib", "mds1"]), "mds1,oss[01-02]-ib");
```

Zero padding is kept: `n1` and `n01` are different hosts, so they fold into different groups.

## Checks

`.github/workflows/rust.yml` runs on each pull request and on `master`: `rustfmt`,
`cargo deny`, `taplo`, `cargo machete`, the `ast-grep` rules in `rules/`,
`cargo check` for the host and for `wasm32-unknown-unknown`, `clippy`,
`cargo doc`, the tests, coverage, `cargo crap` (no function above 30) and
`slopguard`. The pre-commit hook in `.crusty-hooks.toml` runs the fast
checks; `cargo setup` installs the tools and `crusty-hooks init` installs
the hook.

## Fuzz tests

`fuzz/` holds `cargo fuzz` targets for `parse`, `names` and `fold`.
`.github/workflows/fuzz.yml` runs each target for one minute on a pull
request and for 30 minutes each night. See [`fuzz/README.md`](fuzz/README.md).
