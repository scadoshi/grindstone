pub struct Solution;

impl Solution {
    pub fn max_area(heights: Vec<i32>) -> i32 {
        let mut l = 0;
        let mut r = heights.len() - 1;
        let mut most = 0;
        while l < r {
            let height = heights[l].min(heights[r]);
            let width = i32::try_from(r - l).unwrap();
            let area = height * width;
            if area > most {
                most = area
            }
            if heights[l] > heights[r] {
                r -= 1;
            } else {
                l += 1;
            }
        }
        most
    }
}
