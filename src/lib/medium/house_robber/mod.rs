pub struct Solution;
impl Solution {
    pub fn rob(nums: Vec<i32>) -> i32 {
        if nums.len() == 1 {
            return nums[0];
        }
        let mut dp = vec![0; nums.len()];
        dp[0] = nums[0];
        dp[1] = nums[0].max(nums[1]);
        for i in 2..nums.len() {
            let if_rob = nums[i] + dp[i - 2];
            let if_skip = dp[i - 1];
            dp[i] = if_rob.max(if_skip);
        }
        dp[nums.len() - 1]
    }
}
