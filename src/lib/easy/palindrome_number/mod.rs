pub struct Solution;

trait DigitHandling
where
    Self: Sized,
{
    fn digit_count(self) -> usize;
    fn get_digit_value(self, which_digit: usize) -> Option<Self>;
}
impl DigitHandling for u32 {
    fn digit_count(self) -> usize {
        let mut num = self;
        let mut digit_count = 1;
        while num / 10 != 0 {
            digit_count += 1;
            num /= 10;
        }
        digit_count
    }
    /// 1-indexed
    fn get_digit_value(self, which_digit: usize) -> Option<Self> {
        let digit_count = self.digit_count();
        if which_digit > digit_count {
            return None;
        }
        let which_digit = Self::try_from(which_digit).ok()?;
        Some((self / 10_u32.pow(which_digit - 1)) % 10)
    }
}

impl Solution {
    pub fn is_palindrome(x: i32) -> bool {
        let Ok(x) = u32::try_from(x) else {
            return false;
        };
        let digit_count = x.digit_count();
        for d in 1..=digit_count {
            if !digit_count.is_multiple_of(2) && d == digit_count / 2 + 1 {
                continue;
            }
            if x.get_digit_value(d) != x.get_digit_value(digit_count - d + 1) {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_digit_count() {
        assert_eq!(0.digit_count(), 1);
        assert_eq!(1.digit_count(), 1);
        assert_eq!(10.digit_count(), 2);
        assert_eq!(100.digit_count(), 3);
        assert_eq!(1_000.digit_count(), 4);
        assert_eq!(10_000.digit_count(), 5);
    }

    #[test]
    fn get_digit_value() {
        assert_eq!(12321.get_digit_value(3), Some(3));
        assert_eq!(12321.get_digit_value(99), None);
    }

    #[test]
    fn test_is_palindrome() {
        assert!(Solution::is_palindrome(12321));
        assert!(!Solution::is_palindrome(1234));
    }
}
