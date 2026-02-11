pub struct Solution;
impl Solution {
    pub fn word_break(s: String, word_dict: Vec<String>) -> bool {
        let dict = std::collections::HashSet::<String>::from_iter(word_dict);
        let mut dp = vec![false; s.len() + 1];
        dp[0] = true;
        for i in 1..dp.len() {
            for j in 0..i {
                if dp[j] && dict.contains(&s[j..i]) {
                    dp[i] = true;
                    break;
                }
            }
        }
        *dp.last().unwrap()
    }
}
