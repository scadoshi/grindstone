pub struct Solution;

use std::cell::RefCell;
use std::rc::Rc;

use crate::utils::tree_node::TreeNode;

impl Solution {
    pub fn diameter_of_binary_tree(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        pub enum Step {
            Visit(Rc<RefCell<TreeNode>>),
            Calculate,
        }
        let mut stack = Vec::new();
        if let Some(r) = root {
            stack.push(Step::Visit(r));
        }
        let mut heights = Vec::new();
        let mut max_d = 0;
        while let Some(step) = stack.pop() {
            match step {
                Step::Visit(node) => {
                    let n = node.borrow();
                    stack.push(Step::Calculate);
                    if let Some(r) = n.right.clone() {
                        stack.push(Step::Visit(r));
                    } else {
                        heights.push(0);
                    }
                    if let Some(l) = n.left.clone() {
                        stack.push(Step::Visit(l));
                    } else {
                        heights.push(0);
                    }
                }
                Step::Calculate => {
                    let left_h = heights.pop().unwrap_or_default();
                    let right_h = heights.pop().unwrap_or_default();
                    max_d = max_d.max(left_h + right_h);
                    heights.push(left_h.max(right_h) + 1);
                }
            }
        }
        max_d
    }
}
