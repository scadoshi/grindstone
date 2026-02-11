pub struct Solution;
impl Solution {
    pub fn remove_element(nums: &mut Vec<i32>, val: i32) -> i32 {
        let mut p = 0;
        while p < nums.len() {
            if nums[p] == val {
                nums.swap_remove(p);
                continue;
            }
            p += 1;
        }
        nums.len() as i32
    }
}
