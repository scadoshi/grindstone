pub struct Solution;
impl Solution {
    pub fn divide(dividend: i32, divisor: i32) -> i32 {
        let is_neg = (dividend < 0) ^ (divisor < 0);
        let mut d = if dividend > 0 { -dividend } else { dividend };
        let dd = if divisor > 0 { -divisor } else { divisor };
        let mut result = 0;
        for shift in (0..dd.leading_ones()).rev() {
            if d <= (dd << shift) {
                d -= dd << shift;
                result += -1 << shift;
            }
        }
        if is_neg {
            result
        } else if result == i32::MIN {
            i32::MAX
        } else {
            -result
        }
    }
}
