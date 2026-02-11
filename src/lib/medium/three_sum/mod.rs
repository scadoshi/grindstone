pub struct Solution;

impl Solution {
    pub fn three_sum(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let mut nums = nums;
        nums.sort();
        let mut result = Vec::<Vec<i32>>::new();
        for i in 0..nums.len() {
            if i > 0 && nums[i] == nums[i - 1] {
                continue;
            }
            let (mut l, mut r) = (i + 1, nums.len() - 1);
            while l < r {
                let triplet = [nums[i], nums[l], nums[r]];
                let sum: i32 = triplet.iter().copied().sum();
                if sum > 0 {
                    r -= 1;
                } else if sum < 0 {
                    l += 1;
                } else {
                    result.push(triplet.to_vec());
                    while l < r && nums[r] == nums[r - 1] {
                        r -= 1;
                    }
                    while l < r && nums[l] == nums[l - 1] {
                        l += 1;
                    }
                    l += 1;
                    r -= 1;
                }
            }
        }
        result
    }
}
