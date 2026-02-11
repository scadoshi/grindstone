pub struct Solution;
impl Solution {
    pub fn my_atoi(s: String) -> i32 {
        let mut sign = 1;
        let mut output: i32 = 0;
        for (i, c) in s.trim().chars().enumerate() {
            if i == 0 && ['+', '-'].contains(&c) {
                if c == '-' {
                    sign = -1;
                }
                continue;
            }
            if let Some(d) = c
                .to_digit(10)
                .and_then(|u| i32::try_from(u).ok())
                .map(|d| d * sign)
            {
                let new = output.saturating_mul(10).saturating_add(d);
                output = new;
            } else {
                break;
            }
        }
        output
    }
}
