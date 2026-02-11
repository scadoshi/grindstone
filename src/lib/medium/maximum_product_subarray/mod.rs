pub struct Solution;
impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i32 {
        let mut max = vec![0; nums.len()];
        max[0] = nums[0];
        let mut min = vec![0; nums.len()];
        min[0] = nums[0];
        for i in 1..nums.len() {
            max[i] = nums[i].max(min[i - 1] * nums[i]).max(max[i - 1] * nums[i]);
            min[i] = nums[i].min(min[i - 1] * nums[i]).min(max[i - 1] * nums[i]);
        }
        max.into_iter().max().unwrap()
    }
}
