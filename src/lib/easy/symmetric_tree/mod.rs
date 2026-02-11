use std::cell::RefCell;
use std::rc::Rc;

use crate::utils::tree_node::TreeNode;

pub struct Solution;

fn is_mirror(left: Option<Rc<RefCell<TreeNode>>>, right: Option<Rc<RefCell<TreeNode>>>) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(l), Some(r)) => {
            l.borrow().val == r.borrow().val
                && is_mirror(l.borrow().right.clone(), r.borrow().left.clone())
                && is_mirror(l.borrow().left.clone(), r.borrow().right.clone())
        }
        _ => false,
    }
}

impl Solution {
    pub fn is_symmetric(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        root.is_none_or(|r| is_mirror(r.borrow().left.clone(), r.borrow().right.clone()))
    }
}
