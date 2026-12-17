#![no_main]

use hostlist_parser::{names, parse};
use hostlist_parser_fuzz::{is_host_char, small};
use libfuzzer_sys::fuzz_target;
use std::collections::BTreeSet;

const TAKE: usize = 1_000;

fuzz_target!(|text: &str| {
    let Ok(xs) = names(text) else {
        return;
    };

    let taken: Vec<String> = xs.take(TAKE).collect();

    assert!(
        taken
            .iter()
            .all(|x| !x.is_empty() && x.chars().all(is_host_char)),
        "an empty name or a name with a separator in {taken:?}"
    );

    if let Some(Ok(all)) = small(text).then(|| parse(text)) {
        let mut seen = BTreeSet::new();

        let first: Vec<&String> = taken.iter().filter(|x| seen.insert(*x)).collect();

        assert_eq!(
            first,
            all.iter().take(first.len()).collect::<Vec<_>>(),
            "the names of {text:?} are not the start of its list"
        );
    }
});
