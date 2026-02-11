pub struct Solution;

trait Grid<T> {
    fn get_value_at(&self, point: (usize, usize)) -> Option<T>;
    fn count_of(&self, value: T) -> usize;
}

impl<T> Grid<T> for Vec<Vec<T>>
where
    T: Copy + PartialEq,
{
    fn get_value_at(&self, point: (usize, usize)) -> Option<T> {
        self.get(point.0).and_then(|r| r.get(point.1).copied())
    }

    fn count_of(&self, value: T) -> usize {
        self.iter()
            .map(|row| row.iter().filter(|v| value == **v).count())
            .sum()
    }
}

trait Point {
    fn adjacent_points(&self) -> impl Iterator<Item = (usize, usize)>;
}

impl Point for (usize, usize) {
    fn adjacent_points(&self) -> impl Iterator<Item = (usize, usize)> {
        [
            self.0.checked_add(1).map(|new_row| (new_row, self.1)),
            self.1.checked_add(1).map(|new_col| (self.0, new_col)),
            self.0.checked_sub(1).map(|new_row| (new_row, self.1)),
            self.1.checked_sub(1).map(|new_col| (self.0, new_col)),
        ]
        .into_iter()
        .flatten()
    }
}

fn f(
    board: &Vec<Vec<char>>,
    word: &Vec<char>,
    p: usize,
    point: (usize, usize),
    path: &mut Vec<(usize, usize)>,
) -> bool {
    if let Some(char) = board.get_value_at(point)
        && word[p] == char
    {
        if p == word.len() - 1 {
            return true;
        }
        path.push(point);
        for next in point.adjacent_points() {
            if !path.contains(&next) && f(board, word, p + 1, next, path) {
                return true;
            }
        }
        path.pop();
    }
    false
}

impl Solution {
    pub fn exist(board: Vec<Vec<char>>, word: String) -> bool {
        let mut word: Vec<char> = word.chars().collect();
        if let Some(first) = word.first()
            && let Some(last) = word.last()
            && board.count_of(*first) > board.count_of(*last)
        {
            word = word.into_iter().rev().collect();
        }
        for r in 0..board.len() {
            for c in 0..board[0].len() {
                let point = (r, c);
                if let Some(char) = board.get_value_at(point)
                    && let Some(first) = word.first()
                    && char == *first
                {
                    let mut path = Vec::<(usize, usize)>::new();
                    if f(&board, &word, 0, point, &mut path) {
                        return true;
                    }
                }
            }
        }
        false
    }
}
