pub struct Solution;

use std::collections::{HashSet, VecDeque};

fn adjacent_points(point: (usize, usize)) -> Vec<(usize, usize)> {
    let mut output = Vec::<(usize, usize)>::new();
    if let Some(sub) = point.0.checked_sub(1) {
        output.push((sub, point.1));
    }
    if let Some(add) = point.0.checked_add(1) {
        output.push((add, point.1));
    }
    if let Some(sub) = point.1.checked_sub(1) {
        output.push((point.0, sub));
    }
    if let Some(add) = point.1.checked_add(1) {
        output.push((point.0, add));
    }
    output
}

impl Solution {
    pub fn num_islands(grid: Vec<Vec<char>>) -> i32 {
        let mut total_islands = 0;
        let mut checked: HashSet<(usize, usize)> = HashSet::new();
        (0..grid.len()).for_each(|r| {
            (0..grid[0].len()).for_each(|c| {
                let point = (r, c);
                if !checked.contains(&point)
                    && let Some(value) = grid.get(point.0).and_then(|r| r.get(point.1))
                    && *value == '1'
                {
                    checked.insert(point);
                    total_islands += 1;
                    let mut inner = VecDeque::new();
                    for ipoint in adjacent_points(point) {
                        if !checked.contains(&ipoint) {
                            inner.push_back(ipoint);
                        }
                    }
                    while let Some(ipoint) = inner.pop_front() {
                        if let Some(ivalue) = grid.get(ipoint.0).and_then(|r| r.get(ipoint.1))
                            && !checked.contains(&ipoint)
                        {
                            checked.insert(ipoint);
                            if *ivalue == '1' {
                                for aipoint in adjacent_points(ipoint) {
                                    if !checked.contains(&aipoint) {
                                        inner.push_front(aipoint);
                                    }
                                }
                            }
                        }
                    }
                }
            })
        });
        total_islands
    }
}
