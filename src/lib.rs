// Copyright (c) 2022 DDN. All rights reserved.
// Use of this source code is governed by a MIT-style
// license that can be found in the LICENSE file.

mod fold;
mod structures;

pub use crate::fold::fold;
use crate::structures::{Part, RangeOutput};
use combine::{
    attempt, between, choice, eof,
    error::{ParseError, StreamError},
    look_ahead, many1, not_followed_by, optional,
    parser::{
        char::{alpha_num, digit, space, spaces},
        combinator::ignore,
        repeat::repeat_until,
        EasyParser,
    },
    sep_by1, skip_many1,
    stream::{Stream, StreamErrorFor},
    token, Parser,
};
use itertools::Itertools as _;

fn comma<I>() -> impl Parser<I, Output = char>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    token(',')
}

fn open_bracket<I>() -> impl Parser<I, Output = char>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    token('[')
}

fn close_bracket<I>() -> impl Parser<I, Output = char>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    token(']')
}

fn dash<I>() -> impl Parser<I, Output = char>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    token('-')
}

fn optional_spaces<I>() -> impl Parser<I, Output = Option<()>>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    optional(spaces())
}

fn host_char<I>() -> impl Parser<I, Output = char>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    alpha_num().or(dash()).or(token('.')).or(token('_'))
}

fn host_elements<I>() -> impl Parser<I, Output = String>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    many1(host_char())
}

fn whitespace_inside<I>() -> impl Parser<I, Output = ()>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    optional(attempt(look_ahead(
        skip_many1(space()).with(open_bracket().or(host_char())),
    )))
    .silent()
    .and_then(|x| match x {
        Some(_) => Err(StreamErrorFor::<I>::unexpected_static_message(
            "whitespace in a host name; separate hosts with a comma",
        )),
        None => Ok(()),
    })
}

fn digits<I>() -> impl Parser<I, Output = String>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    many1(digit())
}

fn leading_zeros<I>() -> impl Parser<I, Output = (usize, u64)>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    digits().and_then(|x| {
        let mut digits = x.chars().take_while(|x| x == &'0').count();

        if x.len() == digits {
            digits -= 1;
        }

        x.parse::<u64>()
            .map(|num| (digits, num))
            .map_err(StreamErrorFor::<I>::other)
    })
}

fn range_digits<I>() -> impl Parser<I, Output = RangeOutput>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    attempt((
        leading_zeros(),
        optional_spaces().with(dash()),
        optional_spaces().with(leading_zeros()),
    ))
    .and_then(|((start_zeros, start), _, (end_zeros, end))| {
        let (range, start_zeros, end_zeros) = if start > end {
            (
                RangeOutput::RangeReversed(end_zeros, end, start),
                end_zeros,
                start_zeros,
            )
        } else {
            (
                RangeOutput::Range(start_zeros, start, end),
                start_zeros,
                end_zeros,
            )
        };

        if end_zeros > start_zeros {
            Err(StreamErrorFor::<I>::unexpected_static_message(
                "larger end padding",
            ))
        } else {
            Ok(range)
        }
    })
}

fn disjoint_digits<I>() -> impl Parser<I, Output = RangeOutput>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    let not_name = not_followed_by(
        optional_spaces()
            .with(digits())
            .skip(optional_spaces())
            .skip(dash())
            .map(|_| ""),
    );

    sep_by1(
        optional_spaces()
            .with(leading_zeros())
            .skip(optional_spaces()),
        attempt(comma().skip(not_name)),
    )
    .map(RangeOutput::Disjoint)
}

fn range<I>() -> impl Parser<I, Output = Vec<RangeOutput>>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    between(
        open_bracket(),
        close_bracket(),
        sep_by1(
            optional_spaces()
                .with(range_digits().or(disjoint_digits()))
                .skip(optional_spaces()),
            comma(),
        ),
    )
}

fn hostlist<I>() -> impl Parser<I, Output = Vec<Part>>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    optional_spaces()
        .silent()
        .with(repeat_until(
            choice([
                range().map(Part::Range).left(),
                optional_spaces()
                    .with(host_elements())
                    .map(Part::String)
                    .right(),
            ])
            .skip(whitespace_inside()),
            attempt(optional_spaces().skip(ignore(comma()).or(eof()))),
        ))
        .and_then(|xs: Vec<_>| {
            if xs.is_empty() {
                Err(StreamErrorFor::<I>::unexpected_static_message(
                    "no host found",
                ))
            } else {
                Ok(xs)
            }
        })
}

fn hostlists<I>() -> impl Parser<I, Output = Vec<Vec<Part>>>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    sep_by1(hostlist(), attempt(optional_spaces().with(comma())))
}

pub fn parse(input: &str) -> Result<Vec<String>, combine::stream::easy::Errors<char, &str, usize>> {
    Ok(names(input)?.unique().collect())
}

/// Use `names`, not [`parse`], when a short expression can stand for a very long list: the
/// caller can stop early, because a name is made only when the caller asks for it. The errors
/// are those of [`parse`], found before the first name, and the order is that of [`parse`].
///
/// `names` keeps the duplicates. To remove them, it must remember each name that it gave, and
/// a short expression can have very many duplicates: `a[1,1][1,1]…` with 40 groups has 2^40
/// combinations and one name, so a `take(2)` on the unique names would never end. With the
/// duplicates kept, the memory is in the order of the expression and the time is in the order
/// of the names taken. [`parse`] is `names` with the duplicates removed.
///
/// To put a limit on a list, take one name more than the limit, and refuse the list when that
/// name comes:
///
/// ```
/// const MAX: usize = 1_000;
///
/// let xs: Vec<String> = hostlist_parser::names("n[1-100000000]")
///     .map_err(|e| e.to_string())?
///     .take(MAX + 1)
///     .collect();
///
/// assert!(xs.len() > MAX, "refuse a list of more than {MAX} names");
/// # Ok::<(), String>(())
/// ```
pub fn names(
    input: &str,
) -> Result<impl Iterator<Item = String>, combine::stream::easy::Errors<char, &str, usize>> {
    let (hosts, _) = hostlists()
        .easy_parse(input)
        .map_err(|err| err.map_position(|p| p.translate_position(input)))?;

    Ok(hosts.into_iter().flat_map(|parts| {
        parts
            .into_iter()
            .multi_cartesian_product()
            .map(|xs| xs.concat())
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use combine::parser::EasyParser;
    use insta::{assert_debug_snapshot, assert_snapshot};
    use proptest::prelude::*;

    const HOST: &str = "[a-z0-9._-]{0,6}";

    #[derive(Debug, Clone)]
    enum Piece {
        Name(String),
        Group(Vec<(u64, Option<u64>)>),
    }

    fn piece() -> impl Strategy<Value = Piece> {
        prop_oneof![
            "[a-z0-9]{1,3}".prop_map(Piece::Name),
            prop::collection::vec((0_u64..5, prop::option::of(0_u64..5)), 1..3)
                .prop_map(Piece::Group),
        ]
    }

    fn lists() -> impl Strategy<Value = Vec<Vec<Piece>>> {
        prop::collection::vec(prop::collection::vec(piece(), 1..4), 1..4)
    }

    fn list(xs: &[Vec<Piece>]) -> String {
        xs.iter()
            .map(|x| format!("~{}~", x.iter().map(template).join("")))
            .join(",")
    }

    fn template(x: &Piece) -> String {
        match x {
            Piece::Name(x) => x.clone(),
            Piece::Group(xs) => format!(
                "[{}]",
                xs.iter()
                    .map(|(a, b)| match b {
                        Some(b) => format!("~{a}~-~{b}~"),
                        None => format!("~{a}~"),
                    })
                    .join(",")
            ),
        }
    }

    proptest! {
        #[test]
        fn parse_expands_a_range(prefix in HOST, suffix in HOST, start in 0_u64..1_000, len in 0_u64..50, pad in 0_usize..=5) {
            let token = format!("{start:0>pad$}");

            let width = token.len();

            let expected: Vec<_> = (start..=start + len)
                .map(|n| format!("{prefix}{n:0>width$}{suffix}"))
                .collect();

            prop_assert_eq!(parse(&format!("{prefix}[{token}-{}]{suffix}", start + len)).map_err(|e| e.to_string()), Ok(expected));
        }

        #[test]
        fn parse_expands_a_reversed_range_with_the_width_of_its_end(prefix in HOST, suffix in HOST, end in 0_u64..1_000, len in 1_u64..50, pad in 0_usize..=5) {
            let token = format!("{end:0>pad$}");

            let width = token.len();

            let expected: Vec<_> = (end..=end + len)
                .rev()
                .map(|n| format!("{prefix}{n:0>width$}{suffix}"))
                .collect();

            prop_assert_eq!(parse(&format!("{prefix}[{}-{token}]{suffix}", end + len)).map_err(|e| e.to_string()), Ok(expected));
        }

        #[test]
        fn parse_keeps_the_first_of_each_name(xs in prop::collection::vec("[a-z0-9._-]{1,6}", 1..20), sep in prop::sample::select(vec![",", ", ", " , "])) {
            let expected: Vec<_> = xs.iter().cloned().unique().collect();

            prop_assert_eq!(parse(&xs.join(sep)).map_err(|e| e.to_string()), Ok(expected));
        }

        #[test]
        fn parse_ignores_whitespace_at_the_edges(xs in lists(), ws in prop::collection::vec("[ \t\n\u{a0}]{0,2}", 1..8)) {
            let text = list(&xs);

            let plain = text.replace('~', "");

            let spaced: String = text
                .split('~')
                .interleave_shortest(ws.iter().map(String::as_str).cycle())
                .collect();

            prop_assert_eq!(parse(&spaced).map_err(|e| e.to_string()), Ok(parse(&plain).unwrap()));
        }

        #[test]
        fn parse_is_names_without_duplicates(xs in lists()) {
            let text = list(&xs).replace('~', "");

            prop_assert_eq!(
                parse(&text).map_err(|e| e.to_string()),
                names(&text).map(|xs| xs.unique().collect()).map_err(|e| e.to_string())
            );
        }
    }

    #[test]
    fn test_leading_zeros() {
        for (name, x) in [
            ("leading_zeros", "001"),
            ("leading_zeros-2", "0001"),
            ("leading_zeros-3", "01"),
            ("leading_zeros-4", "00"),
            ("leading_zeros-5", "0"),
            ("leading_zeros-6", "042"),
            ("leading_zeros-7", "042"),
        ] {
            assert_debug_snapshot!(name, leading_zeros().easy_parse(x));
        }
    }

    #[test]
    fn test_range_digits() {
        for (name, x) in [
            ("range_digits", "001-003"),
            ("range_digits-2", "001 -  003"),
            ("range_digits-3", "1-100"),
            ("range_digits-4", "100-0"),
        ] {
            assert_debug_snapshot!(name, range_digits().easy_parse(x));
        }
    }

    #[test]
    fn test_disjoint_digits() {
        for (name, x) in [
            ("disjoint_digits", "1,2,3,4,5]"),
            ("disjoint_digits-2", "1,2,3-5"),
            ("disjoint_digits-3", "1,2,006,0007,3-5"),
        ] {
            assert_debug_snapshot!(name, disjoint_digits().easy_parse(x));
        }
    }

    #[test]
    fn test_range() {
        for (name, x) in [
            ("range", "[1,2,3,4,5]"),
            ("range-2", "[1,2,3-5]"),
            ("range-3", "[1,2,3-5,6,7,8-10]"),
            ("range-4", "[01-10]"),
        ] {
            assert_debug_snapshot!(name, range().easy_parse(x));
        }
    }

    #[test]
    fn test_hostlist() {
        for (name, x) in [
            ("hostlist", "oss1.local"),
            ("hostlist-2", "oss[1,2].local"),
            (
                "hostlist-3",
                "hostname[2,6,7].iml.com,hostname[10,11-12,2-3,5].iml.com,hostname[15-17].iml.com",
            ),
        ] {
            assert_debug_snapshot!(name, hostlist().easy_parse(x));
        }
    }

    #[test]
    fn test_hostlists() {
        for (name, x) in [
            ("hostlists", "oss1.local"),
            ("hostlists-2", "oss[1,2].local"),
            ("hostlists-3", "hostname[2,6,7].iml.com,hostname[10,11-12,2-3,5].iml.com,hostname[15-17].iml.com"),
            ("hostlists-4", "hostname[2,6,7].iml.com, hostname[10,11-12,2-3,5].iml.com, hostname[15-17].iml.com"),
        ] {
            assert_debug_snapshot!(name, hostlists().easy_parse(x));
        }
    }

    #[test]
    fn test_parse() {
        for (name, x) in [
            ("parse", "oss[1,2].local"),
            ("parse-2", "oss1.local"),
            ("parse-3", "hostname[10,11-12,002-003,5].iml.com"),
            ("parse-4", "hostname[2,6,7].iml.com,hostname[10,11-12,2-3,5].iml.com,hostname[15-17].iml.com"),
            ("parse-5", "hostname[2,6,7].iml.com,  hostname[10,11-12,2-3,5].iml.com, hostname[15-17].iml.com"),
            ("single item without ranges", "hostname1.iml.com"),
            ("two items without ranges", "hostname1.iml.com, hostname2.iml.com"),
            ("single item with single range", "hostname[6].iml.com"),
            ("single item with single range and nothing after the range", "hostname[6]"),
            ("single item with single digit prefixed range", "hostname[09-11]"),
            ("single item with double digit prefixed range", "hostname[009-011]"),
            ("single item in reverse order", "hostname[7-5]"),
            ("multiple items combined into regular and reverse order", "hostname[7-5], hostname[8,9], hostname[3,2,1]"),
            ("long range with prefix", "hostname[001-999]"),
            ("single item with two ranges", "hostname[6,7]-[9-11].iml.com"),
            ("single item with range containing mixture of comma and dash", "hostname[7,9-11].iml.com"),
            ("Single range per hostname with dup", "hostname[2,6,7].iml.com,hostname[10,11-12,2-4,5].iml.com, hostname[15-17].iml.com"),
            ("Multiple ranges per hostname in which the difference is 1", "hostname[1,2-3].iml[2,3].com,hostname[3,4,5].iml[2,3].com,hostname[5-6,7].iml[2,3].com"),
            ("Multiple ranges per hostname in which the difference is 1 two formats", "hostname[1,2-3].iml[2,3].com,hostname[1,2,3].iml[2,4].com"),
            ("Multiple ranges per hostname in which the difference is gt 1", "hostname[1,2-3].iml[2,3].com,hostname[4,5].iml[3,4].com"),
            ("Overlapping ranges", "hostname[1,2-3].iml[2,3].com,hostname[3,4,5].iml[3,4].com"),
            ("Duplicate without using a range", "hostname4.iml.com,hostname4.iml.com"),
            ("Single item with single range and additional characters after range", "hostname[0-3]-eth0.iml.com"),
            ("Single item with an underscore before the range", "lustre1_mdt[0000-0001]"),
            ("Single item with three ranges separated by character", "hostname[1,2]-[3-4]-[5,6].iml.com"),
            ("Single item with two ranges and no separation between the ranges", "hostname[1,2][3,4].iml.com"),
            ("Single item with prefix range starting at 0", "test[000-002].localdomain"),
            ("Combined Ranges", "hostname[2,6,7].iml.com,hostname[10,11-12,2-3,5].iml.com, hostname[15-17].iml.com"),
            ("Padding with a single and double digit number", "hostname[06-10]"),
            ("Invalid character in range (snowman)", "test[00☃-002].localdomain"),
            ("Empty expression", ""),
            ("No separation between comma's", "hostname[1,,2].iml.com"),
            ("No separation between dashes", "hostname[1--2].iml.com"),
            ("No separation between dash and comma", "hostname[1-,2].iml.com"),
            ("No separation between comma and dash", "hostname[1,-2].iml.com"),
            ("Missing closing brace", "hostname[1"),
            ("Ending an expression with a comma", "hostname[1],"),
            ("Beginning and ending prefixes don't match two single digit numbers", "hostname[01-009]"),
            ("Having a closing brace before an opening brace", "hostname]00[asdf"),
        ] {
            assert_debug_snapshot!(name, parse(x));
        }
    }

    #[test]
    fn test_parse_whitespace_around_an_item() {
        for (name, x) in [
            ("Whitespace before the first name", " a"),
            ("Whitespace after the last name", "a "),
            ("Tab and newline around a name", "\ta\n"),
            ("No-break space before a name", "\u{a0}a"),
            ("Whitespace before a range at the start", " [1-2]"),
            ("Whitespace before a name with a range", " n[1-2]"),
            ("Whitespace after a range at the end", "n[1-2] "),
            ("Whitespace before a comma", "a ,b"),
            ("Whitespace after a comma", "a, b"),
            ("Whitespace around a comma", "a , b"),
            ("Tabs around a comma", "a\t,\tb"),
            ("Newline after a comma", "a,\nb"),
            ("Whitespace after a comma before a range", "a, [1-2]"),
            ("Whitespace after a range before a comma", "n[1-2] ,m"),
            ("Whitespace around a range in brackets", "n[ 1-2 ]"),
            ("Whitespace around a dash in brackets", "n[1 - 2]"),
            ("Whitespace before a comma in brackets", "n[1 ,2]"),
            ("Whitespace around numbers in brackets", "n[ 1, 2 ]"),
            ("Whitespace after a bracket before a range", "n[ 1-2,3]"),
            ("Whitespace after a range before a bracket", "n[1-2 ]"),
            (
                "Whitespace around a comma between two ranges",
                "n[1-2 , 3-4]",
            ),
            ("Only whitespace", "  "),
            ("Whitespace before a last comma", "a ,"),
        ] {
            assert_debug_snapshot!(name, parse(x));
        }
    }

    #[test]
    fn test_parse_whitespace_inside_an_item() {
        for (name, x) in [
            ("Whitespace between two names", "node1 node2"),
            ("Whitespace between a name and a range", "node [1-2]"),
            ("Whitespace between a range and a name", "node[1-2] .local"),
            ("Whitespace between two ranges", "n[1-2] [3-4]"),
            ("Tab between two names", "a\tb"),
            ("Newline between two names", "a\nb"),
            ("No-break space between two names", "a\u{a0}b"),
            ("Whitespace inside the second item", "a,b c"),
            ("Whitespace inside the first item", "a b,c"),
            ("Two spaces between two names", "a  b"),
            ("Whitespace between two numbers in brackets", "n[1 2]"),
        ] {
            assert_debug_snapshot!(name, parse(x));
        }
    }

    fn first_three(input: &str) -> Result<Vec<String>, String> {
        names(input)
            .map(|xs| xs.take(3).collect())
            .map_err(|e| e.to_string())
    }

    #[test]
    fn test_names_gives_the_first_names_of_the_full_range_of_u64() {
        assert_eq!(
            first_three("a[1-18446744073709551615]"),
            Ok(["a1", "a2", "a3"].map(String::from).to_vec())
        );
    }

    #[test]
    fn test_names_gives_the_first_duplicates_of_40_groups() {
        assert_eq!(
            first_three(&format!("a{}", "[1,1]".repeat(40))),
            Ok(vec![format!("a{}", "1".repeat(40)); 3])
        );
    }

    #[test]
    fn test_names_gives_the_errors_of_parse() {
        for x in [
            "",
            " ",
            "a ,",
            "n[1 2]",
            "node [1-2]",
            "hostname[01-009]",
            "test[00☃-002]",
            "a[1-18446744073709551616]",
        ] {
            assert_eq!(names(x).map(|_| ()), parse(x).map(|_| ()), "{x:?}");
        }
    }

    #[test]
    fn test_parse_refuses_a_start_with_less_padding_than_its_end() {
        assert_debug_snapshot!(
            "no prefix to prefix should throw an error",
            parse("hostname[9-0011]").unwrap_err()
        );
    }

    #[test]
    fn test_parse_large_expression() {
        let xs = parse("atla-pio-03-o[048-051],atla-pio-05-o[052-055],atla-pio-07-o[056-059],atla-pio-09-o[060-063],atla-pio-11-o[064-067],atla-pio-13-o[068-071],atla-pip-03-o[072-075],atla-pip-05-o[076-079],atla-pip-07-o[080-083],atla-pip-11-o[088-091],atla-pip-13-o[092-095],atla-pip-09-o[085,087],atla-piq-03-o[096-099],atla-piq-05-o[100-103],atla-piq-07-o[104-107],atla-piq-09-o[108-111],atla-piq-11-o[112-115],atla-piq-13-o[116-119],atla-pir-03-o[120-123],atla-pir-05-o[124-127],atla-pir-07-o[128-131],atla-pir-09-o[132-135],atla-pir-11-o[136-139],atla-pir-13-o[140-143],atla-pis-03-m[000-003],atla-pis-05-o[000-003],atla-pis-07-o[004-007],atla-pis-09-o[008-011],atla-pis-11-o[012-015],atla-pis-13-o[016-019],atla-pis-15-o[020-023],atla-pit-03-m[004-007],atla-pit-05-o[024-027],atla-pit-07-o[028-031],atla-pit-09-o[032-035],atla-pit-11-o[036-039],atla-pit-15-o[044-047],atla-pit-13-o[040,042]").unwrap();

        assert_debug_snapshot!("Large expression", xs);
    }

    fn ends(input: &str) -> String {
        let xs = parse(input).unwrap();

        format!(
            "{:?} {:?} {}",
            xs.first_chunk::<3>().unwrap(),
            xs.last_chunk::<2>().unwrap(),
            xs.len()
        )
    }

    #[test]
    fn test_padded_range_keeps_start_width() {
        assert_snapshot!(ends("n[010-100]"), @r#"["n010", "n011", "n012"] ["n099", "n100"] 91"#);
    }

    #[test]
    fn test_padded_range_keeps_start_width_of_four() {
        assert_snapshot!(ends("n[0010-0100]"), @r#"["n0010", "n0011", "n0012"] ["n0099", "n0100"] 91"#);
    }

    #[test]

    fn test_parse_osts() {
        assert_debug_snapshot!("Leading 0s", parse("OST01[00,01]"));
    }
}
