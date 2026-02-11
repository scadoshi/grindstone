pub struct Solution;
impl Solution {
    pub fn largest_number(nums: Vec<i32>) -> String {
        let mut strs: Vec<String> = nums.into_iter().map(|n| n.to_string()).collect();
        strs.sort_by(|a, b| {
            let x = format!("{}{}", a, b);
            let y = format!("{}{}", b, a);
            y.cmp(&x)
        });
        let result = strs.join("");
        if result.starts_with('0') {
            String::from("0")
        } else {
            result
        }
    }
}
