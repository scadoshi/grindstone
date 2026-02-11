use std::{cell::RefCell, collections::VecDeque, rc::Rc};

#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        Self {
            val,
            left: None,
            right: None,
        }
    }

    pub fn from_nums<I>(iter: I) -> Option<Rc<RefCell<Self>>>
    where
        I: IntoIterator<Item = Option<i32>>,
    {
        let mut nums = iter.into_iter();
        let root = Rc::new(RefCell::new(TreeNode::new(nums.next()??)));
        let mut queue = VecDeque::from([root.clone()]);
        while let Some(parent) = queue.pop_front() {
            if let Some(Some(val)) = nums.next() {
                let left = Rc::new(RefCell::new(TreeNode::new(val)));
                parent.borrow_mut().left = Some(left.clone());
                queue.push_back(left);
            }
            if let Some(Some(val)) = nums.next() {
                let right = Rc::new(RefCell::new(TreeNode::new(val)));
                parent.borrow_mut().right = Some(right.clone());
                queue.push_back(right);
            }
        }
        Some(root)
    }
}
