pub struct Solution;

pub fn is_palindrome(s: &str) -> bool {
    if !s.is_empty() {
        let mut l = 0;
        let mut r = s.len() - 1;
        while l < r {
            if s[l..=l] != s[r..=r] {
                return false;
            }
            l += 1;
            r -= 1;
        }
    }
    true
}

impl Solution {
    pub fn longest_palindrome(s: String) -> String {
        let mut longest = "";
        for i in 0..s.len() {
            for j in i + 1..s.len() + 1 {
                if s[i..j].len() > longest.len() && is_palindrome(&s[i..j]) {
                    longest = &s[i..j];
                }
            }
        }
        longest.to_owned()
    }
}
