// Definition for singly-linked list.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

pub struct Solution;

pub trait NodeToVec {
    fn node_to_vec(self) -> Vec<i32>;
}

impl NodeToVec for Option<Box<ListNode>> {
    fn node_to_vec(self) -> Vec<i32> {
        let mut ptr = self;
        let mut nums = Vec::<i32>::new();
        while let Some(node) = ptr {
            nums.push(node.val);
            ptr = node.next;
        }
        nums.into_iter().rev().collect()
    }
}

pub trait VecToNode {
    fn vec_to_node(self) -> Option<Box<ListNode>>;
}

impl VecToNode for Vec<i32> {
    fn vec_to_node(self) -> Option<Box<ListNode>> {
        let mut nums = self;
        let mut temp = ListNode::new(0);
        let mut ptr = &mut temp.next;
        while let Some(val) = nums.pop() {
            *ptr = Some(Box::new(ListNode::new(val)));
            ptr = &mut ptr.as_mut().unwrap().next;
        }
        temp.next
    }
}

impl Solution {
    pub fn add_two_numbers(
        l1: Option<Box<ListNode>>,
        l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let mut v1 = l1.node_to_vec();
        let mut v2 = l2.node_to_vec();
        let mut nums = Vec::<i32>::new();
        while !v1.is_empty() || !v2.is_empty() {
            match (v1.pop(), v2.pop()) {
                (Some(n1), Some(n2)) => nums.push(n1 + n2),
                (Some(n1), None) => nums.push(n1),
                (None, Some(n2)) => nums.push(n2),
                (None, None) => (), // unreachable
            }
        }
        let mut carry = 0;
        let mut ptr = 0;
        while ptr < nums.len() {
            nums[ptr] += carry;
            carry = nums[ptr] / 10;
            nums[ptr] %= 10;
            if ptr == nums.len() - 1 && carry > 0 {
                nums.push(carry);
                carry = 0;
            }
            ptr += 1;
        }
        nums = nums.into_iter().rev().collect();
        nums.vec_to_node()
    }
}
