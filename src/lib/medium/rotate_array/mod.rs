pub struct Solution;
impl Solution {
    #[allow(clippy::ptr_arg)]
    pub fn rotate(nums: &mut Vec<i32>, k: i32) {
        let len = nums.len();
        if len == 1 {
            return;
        }
        let k = usize::try_from(k).unwrap() % len;
        // reverse everything
        (0..len / 2).for_each(|i| {
            nums.swap(i, len - 1 - i);
        });
        // reverse everything up to k
        (0..k / 2).for_each(|i| {
            nums.swap(i, k - 1 - i);
        });
        // reverse everything after k
        (k..k + (len - k) / 2).for_each(|i| {
            nums.swap(i, len - 1 - (i - k));
        });
    }
}
