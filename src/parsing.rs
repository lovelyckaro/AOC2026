//! Helper functions and types for parsing input data with Winnow

// re-export winnow's Parser trait as `WinnowParser` to avoid name conflicts with our own `Parser` trait
pub(crate) use winnow::Parser as WinnowParser;
use winnow::{ascii::digit1, error::ContextError, token::take_while, combinator::terminated};

use crate::SolutionError;

/// A trait for parsers that operate on `&str` input, fail with `ContextError` and produce an output of type `O`.
pub(crate) trait Parser<'i, O>: WinnowParser<&'i str, O, ContextError> {
    /// Parse the entire input string and return the result or a `SolutionError` if the parsing fails.
    fn parse_res(&mut self, input: &'i str) -> Result<O, SolutionError>
    where
        Self: Sized,
    {
        self.parse(input)
            .map_err(|err| format!("Failed to parse input: {}", err).into())
    }

    fn trailing_eol(self) -> impl Parser<'i, O>
    where
        Self: Sized,
    {
        terminated(self, take_while(0.., '\n'))
    }
}
impl<'i, O, T> Parser<'i, O> for T where T: WinnowParser<&'i str, O, ContextError> {}

/// A parser that produces a `usize` from a string of ascii decimal digits.
pub(crate) fn decimal<'i>() -> impl Parser<'i, usize> {
    digit1.parse_to()
}
