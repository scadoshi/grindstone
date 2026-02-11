//use std::collections::HashMap;

pub struct Solution;

impl Solution {
    //pub fn climb_stairs(n: i32) -> i32 {
    //    let mut successful = 0;
    //    let mut paths = HashMap::<i32, usize>::from([(0, 1)]);
    //    while !paths.is_empty() {
    //        let mut next = HashMap::<i32, usize>::new();
    //        paths.iter().for_each(|(value, count)| {
    //            (1..=2).for_each(|incr| {
    //                let sum = *value + incr;
    //                if sum == n {
    //                    successful += i32::try_from(*count).unwrap();
    //                }
    //                if sum < n {
    //                    *next.entry(sum).or_default() += count;
    //                }
    //            });
    //        });
    //        paths = next;
    //    }
    //    successful
    //}
    // well shit i need to work on this
    pub fn climb_stairs(n: i32) -> i32 {
        if n <= 2 {
            return n;
        }
        let (mut prev, mut curr) = (1, 2);
        for _ in 3..=n {
            (prev, curr) = (curr, prev + curr);
        }
        curr
    }
}
