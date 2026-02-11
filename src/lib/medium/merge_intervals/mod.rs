pub struct Solution;
impl Solution {
    pub fn merge(intervals: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        if intervals.len() == 1 {
            return intervals;
        }
        let mut input = intervals;
        input.sort();
        let mut build = input.remove(0);
        let mut output = Vec::<Vec<i32>>::new();
        for i in input.into_iter() {
            if build[1] >= i[0] {
                build[1] = build[1].max(i[1]);
            } else {
                output.push(build);
                build = i;
            }
        }
        output.push(build);
        output
    }
}
