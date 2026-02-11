pub struct Solution;
impl Solution {
    pub fn min_path_sum(grid: Vec<Vec<i32>>) -> i32 {
        let r = grid.len();
        let c = grid[0].len();
        let mut dp = vec![vec![0; c]; r];
        for r in 0..r {
            dp[r][0] = grid[r][0];
            if let Some(rup) = r.checked_sub(1) {
                dp[r][0] += dp[rup][0];
            }
        }
        for c in 0..c {
            dp[0][c] = grid[0][c];
            if let Some(cleft) = c.checked_sub(1) {
                dp[0][c] += dp[0][cleft];
            }
        }
        for r in 1..r {
            for c in 1..c {
                dp[r][c] = grid[r][c] + dp[r - 1][c].min(dp[r][c - 1]);
            }
        }
        dp[r - 1][c - 1]
    }
}
