pub struct Solution;

impl Solution {
    pub fn unique_paths(r: i32, c: i32) -> i32 {
        let (r, c) = (r as usize, c as usize);
        let mut dp = vec![vec![0; c]; r];
        (0..r).for_each(|r| dp[r][0] = 1);
        (0..c).for_each(|c| dp[0][c] = 1);
        (1..r).for_each(|r| (1..c).for_each(|c| dp[r][c] = dp[r - 1][c] + dp[r][c - 1]));
        dp[r - 1][c - 1]
    }
}
