pub struct Solution;

impl Solution {
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        let mut p = 0;
        let mut seen = std::collections::HashSet::<i32>::new();
        while p < nums.len() {
            if !seen.insert(nums[p]) {
                nums.remove(p);
                continue;
            }
            p += 1;
        }
        nums.len() as i32
    }
}
