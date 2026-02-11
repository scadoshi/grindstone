#[derive(Debug, PartialEq, Eq, Clone)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

pub trait FromNums {
    fn from_nums<I>(nums: I) -> Option<Box<Self>>
    where
        I: IntoIterator<Item = i32>;
}

impl FromNums for ListNode {
    fn from_nums<I>(nums: I) -> Option<Box<Self>>
    where
        I: IntoIterator<Item = i32>,
    {
        let mut temp = ListNode::new(0);
        let mut ptr = &mut temp.next;
        for num in nums {
            *ptr = Some(Box::new(ListNode::new(num)));
            ptr = &mut ptr.as_mut().unwrap().next;
        }
        temp.next
    }
}
