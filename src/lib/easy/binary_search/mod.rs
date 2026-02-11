pub struct Solution;

impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        let mut l = 0;
        let Some(mut r) = nums.len().checked_sub(1) else {
            return -1;
        };
        while l <= r
            && let Some(n) = r.checked_sub(l).and_then(|x| x.checked_div(2))
            && let Some(m) = l.checked_add(n)
        {
            if let Some(v) = nums.get(m) {
                if *v == target {
                    return m as i32;
                } else if *v < target {
                    if let Some(n) = m.checked_add(1) {
                        l = n;
                    } else {
                        return -1;
                    }
                } else if *v > target
                    && let Some(n) = m.checked_sub(1)
                {
                    r = n;
                } else {
                    return -1;
                }
            } else {
                return -1;
            }
        }
        -1
    }
}
