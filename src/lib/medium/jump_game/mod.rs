pub struct Solution;
impl Solution {
    pub fn can_jump(nums: Vec<i32>) -> bool {
        let mut dp = vec![false; nums.len()];
        dp[0] = true;
        let mut max = nums[0] as usize;
        for i in 1..dp.len() {
            if i <= max {
                dp[i] = true;
                max = max.max(i + nums[i] as usize);
            }
        }
        dp[nums.len() - 1]
    }
}
