use std::collections::BTreeSet;

pub const LIMIT: u64 = 100_000;

pub fn is_host_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '-' | '.' | '_')
}

pub fn set<S: AsRef<str>>(xs: &[S]) -> BTreeSet<&str> {
    xs.iter().map(AsRef::as_ref).collect()
}

pub fn small(text: &str) -> bool {
    expansion(text).is_some_and(|n| n <= LIMIT)
}

fn expansion(text: &str) -> Option<u64> {
    items(text).try_fold(0_u64, |n, x| n.checked_add(product(x)?))
}

pub fn whitespace_inside_an_item(text: &str) -> bool {
    items(text).any(|x| {
        x.trim()
            .chars()
            .filter(outside_brackets())
            .any(char::is_whitespace)
    })
}

fn items(text: &str) -> impl Iterator<Item = &str> {
    let mut outside = outside_brackets();

    text.split(move |c| outside(&c) && c == ',')
}

fn outside_brackets() -> impl FnMut(&char) -> bool {
    let mut depth = 0_usize;

    move |c| {
        match c {
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            _ => {}
        }

        depth == 0
    }
}

fn product(item: &str) -> Option<u64> {
    item.split('[')
        .skip(1)
        .filter_map(|x| x.split(']').next())
        .try_fold(1_u64, |n, x| n.checked_mul(group(x)?))
}

fn group(text: &str) -> Option<u64> {
    text.split(',')
        .try_fold(0_u64, |n, x| n.checked_add(span(x)?))
}

fn span(text: &str) -> Option<u64> {
    let Some((a, b)) = text.split_once('-') else {
        return Some(1);
    };

    match (a.trim().parse::<u64>(), b.trim().parse::<u64>()) {
        (Ok(a), Ok(b)) => a.abs_diff(b).checked_add(1),
        _ => Some(1),
    }
}

#[cfg(test)]
mod tests {
    use crate::{LIMIT, expansion, small, whitespace_inside_an_item};

    #[test]
    fn a_name_with_no_range_counts_once_for_each_item() {
        assert_eq!(expansion("a,b, c"), Some(3));
    }

    #[test]
    fn ranges_of_one_name_multiply() {
        assert_eq!(expansion("n[1-10]x[01-03,7]"), Some(40));
    }

    #[test]
    fn items_add() {
        assert_eq!(expansion("n[1-10],m[5, 2-3]"), Some(13));
    }

    #[test]
    fn a_reversed_range_counts_its_span() {
        assert_eq!(expansion("n[ 9 - 0 ]"), Some(10));
    }

    #[test]
    fn a_comma_in_a_range_does_not_end_the_item() {
        assert_eq!(expansion("n[1,2][3,4],m"), Some(5));
    }

    #[test]
    fn the_full_span_of_u64_overflows() {
        assert_eq!(expansion("n[0-18446744073709551615]"), None);
    }

    #[test]
    fn a_product_past_u64_overflows() {
        assert_eq!(expansion("n[1-4294967296][1-4294967296]"), None);
    }

    #[test]
    fn the_limit_is_small() {
        assert!(small(&format!("n[1-{LIMIT}]")));
    }

    #[test]
    fn one_past_the_limit_is_not_small() {
        assert!(!small(&format!("n[0-{LIMIT}]")));
    }

    #[test]
    fn the_slow_range_is_not_small() {
        assert!(!small("b[01-1550150,01-6]"));
    }

    #[test]
    fn whitespace_between_two_names_is_inside_an_item() {
        assert!(whitespace_inside_an_item("a,b c"));
    }

    #[test]
    fn whitespace_around_a_comma_is_outside_an_item() {
        assert!(!whitespace_inside_an_item(" a , b\t"));
    }

    #[test]
    fn whitespace_in_brackets_is_outside_an_item() {
        assert!(!whitespace_inside_an_item("n[ 1, 2 - 3 ]x"));
    }
}
