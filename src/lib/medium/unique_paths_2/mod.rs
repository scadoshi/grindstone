pub struct Solution;
impl Solution {
    pub fn unique_paths_with_obstacles(obstacle_grid: Vec<Vec<i32>>) -> i32 {
        let r = obstacle_grid.len();
        let c = obstacle_grid[0].len();
        let mut dp = vec![vec![0; c]; r];
        for r in 0..r {
            if obstacle_grid[r][0] == 1 {
                break;
            }
            dp[r][0] = 1;
        }
        for c in 0..c {
            if obstacle_grid[0][c] == 1 {
                break;
            }
            dp[0][c] = 1;
        }
        (1..r).for_each(|r| {
            (1..c).for_each(|c| {
                if obstacle_grid[r][c] == 0 {
                    dp[r][c] = dp[r - 1][c] + dp[r][c - 1]
                }
            })
        });
        dp[r - 1][c - 1]
    }
}
