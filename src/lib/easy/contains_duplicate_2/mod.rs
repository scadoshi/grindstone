use std::collections::HashMap;

pub struct Solution;

impl Solution {
    pub fn contains_nearby_duplicate(nums: Vec<i32>, k: i32) -> bool {
        let mut map: HashMap<i32, usize> = HashMap::new();
        for (i, n) in nums.into_iter().enumerate() {
            if let Some(j) = map.get(&n)
                && i.abs_diff(*j) as i32 <= k
            {
                return true;
            }
            map.insert(n, i);
        }
        false
    }
}
