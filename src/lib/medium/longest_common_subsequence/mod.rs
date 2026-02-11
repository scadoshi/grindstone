pub struct Solution;
impl Solution {
    pub fn longest_common_subsequence(text1: String, text2: String) -> i32 {
        let mut dp = vec![vec![0; text2.len() + 1]; text1.len() + 1];
        for r in 1..text1.len() + 1 {
            for c in 1..text2.len() + 1 {
                if text1[r - 1..r] == text2[c - 1..c] {
                    dp[r][c] = dp[r - 1][c - 1] + 1;
                } else {
                    dp[r][c] = dp[r - 1][c].max(dp[r][c - 1]);
                }
            }
        }
        dp[text1.len()][text2.len()]
    }
}
