# Fuzzing

Coverage-guided fuzz targets for `hostlist-parser`, run with
[`cargo fuzz`](https://github.com/rust-fuzz/cargo-fuzz) (libFuzzer). This
directory is a workspace of its own with its own lock file and a pinned nightly
in [`rust-toolchain.toml`](rust-toolchain.toml), so the crate and its checks do
not change. The targets use only the public API.

## Targets

| Target  | What it holds |
| ------- | ------------- |
| `parse` | Any text gives a non-empty list of unique, non-empty host names, each made of letters, digits, `-`, `.` and `_`, or an error with a reason and a position inside the text. A text that `parse` accepts has no whitespace inside an item (split at the commas outside the brackets, trimmed) outside the brackets. No text panics. |
| `names` | Any text, with no expansion limit, gives an error, or names of which the first 1,000 come with no panic, each non-empty and made of letters, digits, `-`, `.` and `_`. For a text under the expansion limit, these names without their duplicates are the start of the list that `parse` gives. |
| `fold`  | The words of the text (runs of letters, digits, `-`, `.` and `_`) are a list of host names: `fold` and then `parse` give the same set of names, and a second `fold` gives the same expression. A text that `parse` accepts gives names that keep the same two properties. |

## The expansion limit

`parse` expands each range in memory, so a short text can ask for a very long
list: `a[1-100000000]` is 100 million names, and `b[01-1550150,01-6]` takes
some seconds. The `parse` and `fold` targets skip a text whose ranges expand
to more than **100,000 names** (`LIMIT` in [`src/lib.rs`](src/lib.rs)). The fuzz crate
counts the names from the text with checked arithmetic before it calls
`parse`: the sum over the items of the product of the range sizes of each
item. The count is an upper bound, and a sum or a product that overflows
`u64` is past the limit. The two inputs above are in `regressions/`, so each
run checks that the targets skip them. The `names` target takes at most
1,000 names, so it needs no limit: these inputs are its seeds, and it uses
the limit only to compare with `parse`.

## Run a target

From this directory:

```sh
mkdir -p corpus/parse regressions/parse
cargo fuzz run -O parse corpus/parse seeds/parse regressions/parse
```

The first directory takes the new inputs; it stays out of git.
[`seeds/`](seeds) holds hostlist expressions and lists of names, one file
for each.

## Add a regression input

Minimize the input that failed, and put it in `regressions/<target>/` under a
name that says what it holds:

```sh
cargo fuzz tmin -O parse artifacts/parse/crash-<hash>
cp artifacts/parse/minimized-from-<hash> regressions/parse/<name>
```

Each run replays the seeds and the regression inputs first. Add a normal test
in the crate that has the bug as well.

## Read a failure

libFuzzer prints the panic message and writes the input to
`artifacts/<target>/`. In CI, the `fuzz-<target>` artifact holds that input and
the log. Run the input again with:

```sh
cargo fuzz run -O <target> artifacts/<target>/crash-<hash>
```
