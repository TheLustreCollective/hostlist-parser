#![no_main]

use hostlist_parser::{fold, parse};
use hostlist_parser_fuzz::{is_host_char, set, small};
use libfuzzer_sys::fuzz_target;

fn round_trip<S: AsRef<str>>(xs: &[S]) {
    let folded = fold(xs);

    let parsed = parse(&folded).unwrap_or_else(|e| panic!("{folded:?} of {:?}: {e}", set(xs)));

    assert_eq!(set(&parsed), set(xs), "through {folded:?}");

    assert_eq!(fold(&parsed), folded, "a second fold of {parsed:?}");
}

fuzz_target!(|text: &str| {
    let names: Vec<&str> = text
        .split(|c| !is_host_char(c))
        .filter(|x| !x.is_empty())
        .collect();

    if !names.is_empty() {
        round_trip(&names);
    }

    if let Some(Ok(xs)) = small(text).then(|| parse(text)) {
        round_trip(&xs);
    }
});
