use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use crate::utils::tree_node::TreeNode;

pub struct Solution;

impl Solution {
    pub fn invert_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        if let Some(root) = root.clone() {
            let mut queue = VecDeque::<Rc<RefCell<TreeNode>>>::from([root]);
            while let Some(node) = queue.pop_front() {
                if let Some(left) = node.borrow().left.clone() {
                    queue.push_back(left);
                }
                if let Some(right) = node.borrow().right.clone() {
                    queue.push_back(right);
                }
                let r = node.borrow().right.clone();
                let l = node.borrow().left.clone();
                node.borrow_mut().left = r;
                node.borrow_mut().right = l;
            }
        }
        root
    }
}
