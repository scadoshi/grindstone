pub struct Solution;

// [10, 9, 2, 5, 3, 7, 101, 18]

impl Solution {
    pub fn length_of_lis(nums: Vec<i32>) -> i32 {
        let mut dp = vec![1; nums.len()];
        (0..nums.len()).for_each(|i| {
            (0..i).for_each(|j| {
                if nums[j] < nums[i] {
                    dp[i] = dp[i].max(dp[j] + 1);
                }
            });
        });
        dp.into_iter().max().unwrap() as i32
    }
}
