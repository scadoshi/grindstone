pub struct Solution;

impl Solution {
    pub fn is_valid(s: String) -> bool {
        let mut stack = std::collections::VecDeque::<char>::new();
        for c in s.chars() {
            if ['(', '[', '{'].contains(&c) {
                stack.push_back(c);
            } else if let Some(l) = stack.back()
                && (c == ')' && *l == '(' || c == ']' && *l == '[' || c == '}' && *l == '{')
            {
                stack.pop_back();
            } else {
                return false;
            }
        }
        stack.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_valid() {
        assert!(Solution::is_valid("()[]{}".to_string()));
        assert!(Solution::is_valid("([{}])".to_string()));
        assert!(!Solution::is_valid("())".to_string()));
        assert!(!Solution::is_valid(")".to_string()));
        assert!(!Solution::is_valid("(".to_string()));
    }
}
