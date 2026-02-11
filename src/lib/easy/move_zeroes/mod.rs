pub struct Solution;
impl Solution {
    #[allow(clippy::ptr_arg)]
    pub fn move_zeroes(nums: &mut Vec<i32>) {
        let mut read = 0;
        let mut write = 0;
        while read < nums.len() {
            if nums[read] != 0 {
                nums.swap(read, write);
                write += 1;
            }
            read += 1;
        }
    }
}
