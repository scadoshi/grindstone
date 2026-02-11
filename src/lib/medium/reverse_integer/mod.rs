pub struct Solution;
impl Solution {
    pub fn reverse(x: i32) -> i32 {
        let mut x = x;
        let mut y: i32 = 0;
        while x != 0 {
            let Some(z) = y.checked_mul(10).and_then(|y| y.checked_add(x % 10)) else {
                return 0;
            };
            y = z;
            x /= 10;
        }
        y
    }
}
