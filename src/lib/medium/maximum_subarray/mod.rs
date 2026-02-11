pub struct Solution;

impl Solution {
    pub fn max_sub_array(nums: Vec<i32>) -> i32 {
        let mut max = nums[0];
        nums.iter().fold(0, |acc, n| {
            let sum = acc + n;
            max = max.max(sum);
            0.max(sum)
        });
        max
    }
}
