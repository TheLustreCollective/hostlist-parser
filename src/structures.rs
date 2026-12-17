// Copyright (c) 2022 DDN. All rights reserved.
// Use of this source code is governed by a MIT-style
// license that can be found in the LICENSE file.

use itertools::Either;
use std::{
    iter::{Flatten, Once, Rev},
    ops::RangeInclusive,
    vec,
};

#[derive(Debug, Clone)]
pub(crate) enum RangeOutput {
    Range(usize, u64, u64),
    RangeReversed(usize, u64, u64),
    Disjoint(Vec<(usize, u64)>),
}

impl IntoIterator for RangeOutput {
    type Item = String;
    type IntoIter = RangeOutputIter;

    fn into_iter(self) -> Self::IntoIter {
        match self {
            RangeOutput::Range(zeros, start, end) => {
                RangeOutputIter::Up(token_width(zeros, start), start..=end)
            }
            RangeOutput::RangeReversed(zeros, end, start) => {
                RangeOutputIter::Down(token_width(zeros, end), (end..=start).rev())
            }
            RangeOutput::Disjoint(xs) => RangeOutputIter::Disjoint(xs.into_iter()),
        }
    }
}

#[derive(Clone)]
pub(crate) enum RangeOutputIter {
    Up(usize, RangeInclusive<u64>),
    Down(usize, Rev<RangeInclusive<u64>>),
    Disjoint(vec::IntoIter<(usize, u64)>),
}

impl Iterator for RangeOutputIter {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            RangeOutputIter::Up(width, xs) => xs.next().map(|x| pad(*width, x)),
            RangeOutputIter::Down(width, xs) => xs.next().map(|x| pad(*width, x)),
            RangeOutputIter::Disjoint(xs) => {
                xs.next().map(|(zeros, x)| pad(token_width(zeros, x), x))
            }
        }
    }
}

fn pad(width: usize, x: u64) -> String {
    format!("{x:0>width$}")
}

fn token_width(zeros: usize, num: u64) -> usize {
    zeros + num.to_string().len()
}

#[derive(Debug, Clone)]
pub(crate) enum Part {
    String(String),
    Range(Vec<RangeOutput>),
}

impl IntoIterator for Part {
    type Item = String;
    type IntoIter = Either<Once<String>, Flatten<vec::IntoIter<RangeOutput>>>;

    fn into_iter(self) -> Self::IntoIter {
        match self {
            Part::String(x) => Either::Left(std::iter::once(x)),
            Part::Range(xs) => Either::Right(xs.into_iter().flatten()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use insta::assert_debug_snapshot;

    #[test]
    fn test_range_output_range_iter() {
        assert_debug_snapshot!(RangeOutput::Range(3, 1, 10).into_iter().collect::<Vec<_>>());
    }

    #[test]
    fn test_range_output_disjoint_iter() {
        assert_debug_snapshot!(RangeOutput::Disjoint(vec![(0, 1), (1, 10)])
            .into_iter()
            .collect::<Vec<_>>());
    }
}
