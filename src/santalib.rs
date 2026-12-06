//! Common helper functions for Advent of Code solutions

/// Serves as an iterator over the digits of a number, starting from the least significant digit
struct DigitsIter {
    is_zero: bool,
    value: usize,
}

impl Iterator for DigitsIter {
    type Item = usize;
    fn next(&mut self) -> Option<Self::Item> {
        if self.is_zero {
            self.is_zero = false;
            Some(0)
        } else if self.value == 0 {
            None
        } else {
            let digit = self.value % 10;
            self.value /= 10;
            Some(digit)
        }
    }
}

pub(crate) trait Digits {
    fn digits(self) -> impl Iterator<Item = usize>;
}

impl Digits for usize {
    /// Iterator over the digits of a number, starting from the least significant digit. The number 0 is treated as a single digit 0.
    /// # Examples
    /// ```
    /// assert_eq!(0.digits().collect::<Vec<_>>(), vec![0])
    /// assert_eq!(12345.digits().collect::<Vec<_>>(), vec![5, 4, 3, 2, 1])
    /// ```
    fn digits(self) -> impl Iterator<Item = usize> {
        if self == 0 {
            DigitsIter {
                is_zero: true,
                value: self,
            }
        } else {
            DigitsIter {
                is_zero: false,
                value: self,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_digits() {
        assert_eq!(0.digits().collect::<Vec<_>>(), vec![0]);
        assert_eq!(12345.digits().collect::<Vec<_>>(), vec![5, 4, 3, 2, 1]);
    }
}
