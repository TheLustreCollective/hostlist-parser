#![no_main]

use hostlist_parser::parse;
use hostlist_parser_fuzz::{is_host_char, set, small};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    if !small(text) {
        return;
    }

    match parse(text) {
        Ok(xs) => {
            assert!(!xs.is_empty(), "no name from {text:?}");

            assert!(
                xs.iter()
                    .all(|x| !x.is_empty() && x.chars().all(is_host_char)),
                "an empty name or a name with a separator in {xs:?}"
            );

            assert_eq!(set(&xs).len(), xs.len(), "a name twice in {xs:?}");
        }
        Err(e) => assert!(
            !e.errors.is_empty() && e.position <= text.len(),
            "an error with no reason or a position past the end: {e:?}"
        ),
    }
});
