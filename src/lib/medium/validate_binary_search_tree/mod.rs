use std::cell::RefCell;
use std::rc::Rc;

use crate::utils::tree_node::TreeNode;

pub struct Solution;

fn is_valid_bst_r(node: Rc<RefCell<TreeNode>>, min: Option<i32>, max: Option<i32>) -> bool {
    if let Some(min) = min
        && node.borrow().val <= min
    {
        return false;
    }
    if let Some(max) = max
        && node.borrow().val >= max
    {
        return false;
    }

    node.borrow()
        .left
        .clone()
        .is_none_or(|l| is_valid_bst_r(l, min, Some(node.borrow().val)))
        && node
            .borrow()
            .right
            .clone()
            .is_none_or(|r| is_valid_bst_r(r, Some(node.borrow().val), max))
}

impl Solution {
    pub fn is_valid_bst(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        let Some(root) = root else {
            return false;
        };
        is_valid_bst_r(root, None, None)
    }
}
