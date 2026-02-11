pub struct Solution;

impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let mut output = vec![1; nums.len()];
        let mut current = 1;
        for (i, n) in nums.iter().enumerate() {
            current *= n;
            if i < nums.len() - 1 {
                output[i + 1] *= current;
            }
        }
        current = 1;
        for (i, n) in nums.iter().enumerate().rev() {
            current *= n;
            if i > 0 {
                output[i - 1] *= current;
            }
        }
        output
    }
}
