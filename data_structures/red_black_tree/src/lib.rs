//! A binary search tree set with red-black insertion and deletion fixup.
//!
//! Values must implement [`Ord`]. Inserting a value already in the tree is a
//! no-op and returns `false`. Insertions and removals preserve red-black
//! balance, keeping operations logarithmic in the number of values.

use std::cmp::PartialEq;

type Link<T> = Option<Box<Node<T>>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Color {
    Red,
    Black,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
}

#[derive(Debug)]
struct Node<T> {
    value: T,
    color: Color,
    left: Link<T>,
    right: Link<T>,
}

impl<T> Node<T> {
    /// Creates a leaf node containing `value` with the supplied color.
    fn new(value: T, color: Color) -> Self {
        Self {
            value,
            color,
            left: None,
            right: None,
        }
    }
}

/// Returns whether `link` contains a red node.
fn is_red<T>(link: &Link<T>) -> bool {
    link.as_ref().map_or(false, |node| node.color == Color::Red)
}

/// Follows `path` from `root` and returns the link at its destination.
///
/// Panics if any direction in `path` points through an empty link.
fn link_at_path_mut<'a, T>(root: &'a mut Link<T>, path: &[Direction]) -> &'a mut Link<T> {
    let mut link = root;
    for direction in path {
        let node = link.as_mut().expect("invalid tree path");
        link = match direction {
            Direction::Left => &mut node.left,
            Direction::Right => &mut node.right,
        };
    }
    link
}

/// Rotates the subtree at `link` left, promoting its right child.
///
/// Panics if `link` is empty or its node has no right child.
fn left_rotate<T>(link: &mut Link<T>) {
    let mut x = link.take().expect("left rotation requires a node");
    let mut y = x
        .right
        .take()
        .expect("left rotation requires a right child");
    x.right = y.left.take();
    y.left = Some(x);
    *link = Some(y);
}

/// Rotates the subtree at `link` right, promoting its left child.
///
/// Panics if `link` is empty or its node has no left child.
fn right_rotate<T>(link: &mut Link<T>) {
    let mut x = link.take().expect("right rotation requires a node");
    let mut y = x.left.take().expect("right rotation requires a left child");
    x.left = y.right.take();
    y.right = Some(x);
    *link = Some(y);
}

/// Repairs a black-height deficit in `root.left` and reports whether the
/// deficit must continue through the root.
fn fix_left_deficit<T>(mut root: Box<Node<T>>) -> (Box<Node<T>>, bool) {
    if is_red(&root.right) {
        root.right.as_mut().expect("red sibling must exist").color = Color::Black;
        root.color = Color::Red;

        let mut rotated = Some(root);
        left_rotate(&mut rotated);
        let mut promoted = rotated.expect("rotation must produce a root");
        let mut old_root = promoted.left.take().expect("rotation must retain old root");
        let (old_root, deficit) = fix_left_deficit(old_root);
        promoted.left = Some(old_root);
        return (promoted, deficit);
    }

    let near_is_red = root
        .right
        .as_ref()
        .is_some_and(|sibling| is_red(&sibling.left));
    let far_is_red = root
        .right
        .as_ref()
        .is_some_and(|sibling| is_red(&sibling.right));

    if !far_is_red && near_is_red {
        let sibling = root.right.as_mut().expect("near child requires sibling");
        sibling.color = Color::Red;
        sibling
            .left
            .as_mut()
            .expect("red near child must exist")
            .color = Color::Black;
        right_rotate(&mut root.right);
        return fix_left_deficit(root);
    }

    if far_is_red {
        let root_color = root.color;
        let sibling = root.right.as_mut().expect("far child requires sibling");
        sibling.color = root_color;
        sibling
            .right
            .as_mut()
            .expect("red far child must exist")
            .color = Color::Black;
        root.color = Color::Black;

        let mut rotated = Some(root);
        left_rotate(&mut rotated);
        return (rotated.expect("rotation must produce a root"), false);
    }

    if let Some(sibling) = root.right.as_mut() {
        sibling.color = Color::Red;
    }
    if root.color == Color::Red {
        root.color = Color::Black;
        (root, false)
    } else {
        (root, true)
    }
}

/// Repairs a black-height deficit in `root.right` and reports whether the
/// deficit must continue through the root.
fn fix_right_deficit<T>(mut root: Box<Node<T>>) -> (Box<Node<T>>, bool) {
    if is_red(&root.left) {
        root.left.as_mut().expect("red sibling must exist").color = Color::Black;
        root.color = Color::Red;

        let mut rotated = Some(root);
        right_rotate(&mut rotated);
        let mut promoted = rotated.expect("rotation must produce a root");
        let mut old_root = promoted
            .right
            .take()
            .expect("rotation must retain old root");
        let (old_root, deficit) = fix_right_deficit(old_root);
        promoted.right = Some(old_root);
        return (promoted, deficit);
    }

    let near_is_red = root
        .left
        .as_ref()
        .is_some_and(|sibling| is_red(&sibling.right));
    let far_is_red = root
        .left
        .as_ref()
        .is_some_and(|sibling| is_red(&sibling.left));

    if !far_is_red && near_is_red {
        let sibling = root.left.as_mut().expect("near child requires sibling");
        sibling.color = Color::Red;
        sibling
            .right
            .as_mut()
            .expect("red near child must exist")
            .color = Color::Black;
        left_rotate(&mut root.left);
        return fix_right_deficit(root);
    }

    if far_is_red {
        let root_color = root.color;
        let sibling = root.left.as_mut().expect("far child requires sibling");
        sibling.color = root_color;
        sibling
            .left
            .as_mut()
            .expect("red far child must exist")
            .color = Color::Black;
        root.color = Color::Black;

        let mut rotated = Some(root);
        right_rotate(&mut rotated);
        return (rotated.expect("rotation must produce a root"), false);
    }

    if let Some(sibling) = root.left.as_mut() {
        sibling.color = Color::Red;
    }
    if root.color == Color::Red {
        root.color = Color::Black;
        (root, false)
    } else {
        (root, true)
    }
}

/// Removes the minimum node from a valid subtree, repairing any black-height
/// deficit on the way back to its root.
fn take_min_balanced<T>(root: Box<Node<T>>) -> (Link<T>, Box<Node<T>>, bool) {
    let mut ancestors = Vec::new();
    let mut minimum = root;
    while minimum.left.is_some() {
        let mut parent = minimum;
        minimum = parent.left.take().expect("left child was just inspected");
        ancestors.push(parent);
    }

    let removed_color = minimum.color;
    let mut remaining = minimum.right.take();
    let mut deficit = removed_color == Color::Black;
    if deficit && is_red(&remaining) {
        remaining
            .as_mut()
            .expect("red replacement must exist")
            .color = Color::Black;
        deficit = false;
    }

    while let Some(mut parent) = ancestors.pop() {
        parent.left = remaining;
        if deficit {
            let (repaired, still_deficient) = fix_left_deficit(parent);
            remaining = Some(repaired);
            deficit = still_deficient;
        } else {
            remaining = Some(parent);
        }
    }

    (remaining, minimum, deficit)
}

/// Removes the maximum node from a valid subtree, repairing any black-height
/// deficit on the way back to its root.
fn take_max_balanced<T>(root: Box<Node<T>>) -> (Link<T>, Box<Node<T>>, bool) {
    let mut ancestors = Vec::new();
    let mut maximum = root;
    while maximum.right.is_some() {
        let mut parent = maximum;
        maximum = parent.right.take().expect("right child was just inspected");
        ancestors.push(parent);
    }

    let removed_color = maximum.color;
    let mut remaining = maximum.left.take();
    let mut deficit = removed_color == Color::Black;
    if deficit && is_red(&remaining) {
        remaining
            .as_mut()
            .expect("red replacement must exist")
            .color = Color::Black;
        deficit = false;
    }

    while let Some(mut parent) = ancestors.pop() {
        parent.right = remaining;
        if deficit {
            let (repaired, still_deficient) = fix_right_deficit(parent);
            remaining = Some(repaired);
            deficit = still_deficient;
        } else {
            remaining = Some(parent);
        }
    }

    (remaining, maximum, deficit)
}

/// Removes a subtree root and returns its replacement and any black-height
/// deficit that must be repaired by its parent.
fn remove_root<T>(node: Box<Node<T>>) -> (Link<T>, bool) {
    let removed_color = node.color;
    let Node { left, right, .. } = *node;

    match (left, right) {
        (None, None) => (None, removed_color == Color::Black),
        (Some(child), None) | (None, Some(child)) => {
            let mut replacement = Some(child);
            let deficit = removed_color == Color::Black && !is_red(&replacement);
            if removed_color == Color::Black && is_red(&replacement) {
                replacement
                    .as_mut()
                    .expect("red replacement must exist")
                    .color = Color::Black;
            }
            (replacement, deficit)
        }
        (Some(left), Some(right)) => {
            let (remaining_right, mut successor, deficit) = take_min_balanced(right);
            successor.left = Some(left);
            successor.right = remaining_right;
            successor.color = removed_color;

            if deficit {
                let (repaired, still_deficient) = fix_right_deficit(successor);
                (Some(repaired), still_deficient)
            } else {
                (Some(successor), false)
            }
        }
    }
}

/// A set of values stored in binary search tree order.
///
/// Insertions and removals preserve red-black balance, so operations take
/// `O(log n)` time.
#[derive(Debug)]
pub struct BinarySearchTree<T> {
    root: Link<T>,
    len: usize,
}

impl<T: Ord> Default for BinarySearchTree<T> {
    /// Returns an empty tree.
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> BinarySearchTree<T> {
    /// Creates an empty tree.
    pub fn new() -> Self {
        Self { root: None, len: 0 }
    }

    /// Returns the number of values in the tree.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when the tree contains no values.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Restores insertion color and shape rules after adding a red leaf.
    fn insert_fixup(&mut self, inserted_path: &[Direction]) {
        let mut path = inserted_path.to_vec();
        while path.len() >= 2 {
            // Check whether the parent is red
            let parent_is_red = {
                let parent_path = &path[..path.len() - 1];
                is_red(link_at_path_mut(&mut self.root, parent_path))
            };
            if !parent_is_red {
                break;
            }
            // Directions from grandparent to parent and parent to node
            let parent_dir = path[path.len() - 2];
            let node_dir = path[path.len() - 1];
            // Find grandparent
            let grandparent_path = &path[..path.len() - 2];
            let g_link = link_at_path_mut(&mut self.root, grandparent_path);
            // Check uncle
            let uncle_is_red = {
                let g = g_link.as_ref().expect("grandparent must exist");
                match parent_dir {
                    Direction::Left => is_red(&g.right),
                    Direction::Right => is_red(&g.left),
                }
            };
            if uncle_is_red {
                // CASE 1: Parent and uncle are red
                let g = g_link.as_mut().expect("grandparent must exist");
                match parent_dir {
                    Direction::Left => {
                        g.left.as_mut().unwrap().color = Color::Black;
                        g.right.as_mut().unwrap().color = Color::Black;
                    }
                    Direction::Right => {
                        g.right.as_mut().unwrap().color = Color::Black;
                        g.left.as_mut().unwrap().color = Color::Black;
                    }
                }
                g.color = Color::Red;
                // Continue fixing from the grandparent
                let new_len = path.len() - 2;
                path.truncate(new_len);
            } else {
                // CASE 2 and CASE 3
                match parent_dir {
                    Direction::Left => {
                        if node_dir == Direction::Right {
                            // CASE 2: Left-Right
                            left_rotate(&mut g_link.as_mut().unwrap().left);
                        }
                        // CASE 3: Left-Left
                        {
                            let g = g_link.as_mut().unwrap();
                            g.left.as_mut().unwrap().color = Color::Black;
                            g.color = Color::Red;
                        }
                        right_rotate(g_link);
                    }
                    Direction::Right => {
                        if node_dir == Direction::Left {
                            // CASE 2: Right-Left
                            right_rotate(&mut g_link.as_mut().unwrap().right);
                        }
                        // CASE 3: Right-Right
                        {
                            let g = g_link.as_mut().unwrap();
                            g.right.as_mut().unwrap().color = Color::Black;
                            g.color = Color::Red;
                        }
                        left_rotate(g_link);
                    }
                }
                break;
            }
        }
        // Root must always be black
        if let Some(root) = self.root.as_mut() {
            root.color = Color::Black;
        }
    }
    /// Inserts `value`. Returns `true` if it was added, or `false` if an equal
    /// value was already present.
    pub fn insert(&mut self, value: T) -> bool {
        let mut link = &mut self.root;
        let mut path = Vec::new();

        loop {
            match link {
                Some(node) => match value.cmp(&node.value) {
                    std::cmp::Ordering::Less => {
                        path.push(Direction::Left);
                        link = &mut node.left;
                    }
                    std::cmp::Ordering::Greater => {
                        path.push(Direction::Right);
                        link = &mut node.right;
                    }
                    std::cmp::Ordering::Equal => return false,
                },
                None => {
                    *link = Some(Box::new(Node::new(value, Color::Red)));
                    self.len += 1;
                    self.insert_fixup(&path);
                    return true;
                }
            }
        }
    }
    /// Returns whether an equal value is in the tree.
    pub fn contains(&self, value: &T) -> bool {
        let mut current = self.root.as_deref();

        while let Some(node) = current {
            match value.cmp(&node.value) {
                std::cmp::Ordering::Less => current = node.left.as_deref(),
                std::cmp::Ordering::Greater => current = node.right.as_deref(),
                std::cmp::Ordering::Equal => return true,
            }
        }
        false
    }

    /// Removes `value`. Returns `true` if it was present.
    pub fn remove(&mut self, value: &T) -> bool {
        // Find the target before detaching anything, so a panic in user-defined
        // comparison leaves the tree unchanged.
        let mut path = Vec::new();
        let mut current = self.root.as_deref();
        loop {
            let Some(node) = current else {
                return false;
            };
            match value.cmp(&node.value) {
                std::cmp::Ordering::Less => {
                    path.push(Direction::Left);
                    current = node.left.as_deref();
                }
                std::cmp::Ordering::Greater => {
                    path.push(Direction::Right);
                    current = node.right.as_deref();
                }
                std::cmp::Ordering::Equal => break,
            }
        }

        // Turn the search path into a stack of ancestors, remove the target,
        // then repair any black-height deficit while rebuilding the path.
        let mut ancestors = Vec::with_capacity(path.len());
        let mut subtree = self.root.take();
        for direction in path {
            let mut parent = subtree.take().expect("search path must exist");
            subtree = match direction {
                Direction::Left => parent.left.take(),
                Direction::Right => parent.right.take(),
            };
            ancestors.push((parent, direction));
        }

        let target = subtree.expect("matched node must exist");
        let (mut replacement, mut deficit) = remove_root(target);
        while let Some((mut parent, direction)) = ancestors.pop() {
            match direction {
                Direction::Left => parent.left = replacement,
                Direction::Right => parent.right = replacement,
            }

            if deficit {
                let (repaired, still_deficient) = match direction {
                    Direction::Left => fix_left_deficit(parent),
                    Direction::Right => fix_right_deficit(parent),
                };
                replacement = Some(repaired);
                deficit = still_deficient;
            } else {
                replacement = Some(parent);
            }
        }

        self.root = replacement;
        if let Some(root) = self.root.as_mut() {
            root.color = Color::Black;
        }
        self.len -= 1;
        true
    }

    /// Removes and returns the smallest value, or `None` if the tree is empty.
    pub fn take_min(&mut self) -> Option<T> {
        let root = self.root.take()?;
        let (remaining_root, minimum, _) = take_min_balanced(root);

        self.root = remaining_root;
        if let Some(root) = self.root.as_mut() {
            root.color = Color::Black;
        }
        self.len -= 1;
        Some(minimum.value)
    }

    /// Removes and returns the largest value, or `None` if the tree is empty.
    pub fn take_max(&mut self) -> Option<T> {
        let root = self.root.take()?;
        let (remaining_root, maximum, _) = take_max_balanced(root);

        self.root = remaining_root;
        if let Some(root) = self.root.as_mut() {
            root.color = Color::Black;
        }
        self.len -= 1;
        Some(maximum.value)
    }

    /// Visits values in ascending order.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter::new(self.root.as_deref())
    }
}

impl<T> Drop for BinarySearchTree<T> {
    /// Drops nodes iteratively so a highly skewed tree does not recurse deeply.
    fn drop(&mut self) {
        // Detach each node's children before dropping it so a skewed tree does
        // not recursively destroy a long chain of `Box<Node<T>>` values.
        let mut pending = Vec::new();
        if let Some(root) = self.root.take() {
            pending.push(root);
        }

        while let Some(mut node) = pending.pop() {
            if let Some(left) = node.left.take() {
                pending.push(left);
            }
            if let Some(right) = node.right.take() {
                pending.push(right);
            }
        }
    }
}

/// An in-order iterator over a [`BinarySearchTree`].
///
/// Values are yielded by reference in ascending order. The iterator borrows
/// the tree for its lifetime and does not modify it.
pub struct Iter<'a, T> {
    stack: Vec<&'a Node<T>>,
}

impl<'a, T> Iter<'a, T> {
    /// Creates an iterator positioned at the smallest value in `root`.
    fn new(root: Option<&'a Node<T>>) -> Self {
        let mut iter = Self { stack: Vec::new() };
        iter.push_left_spine(root);
        iter
    }

    /// Pushes the path from `node` to the leftmost node onto the iterator stack.
    fn push_left_spine(&mut self, mut node: Option<&'a Node<T>>) {
        while let Some(current) = node {
            self.stack.push(current);
            node = current.left.as_deref();
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    /// Returns the next value in ascending order, or `None` when exhausted.
    fn next(&mut self) -> Option<Self::Item> {
        let node = self.stack.pop()?;
        self.push_left_spine(node.right.as_deref());
        Some(&node.value)
    }
}

#[cfg(test)]
mod tests {
    use super::{BinarySearchTree, Color, Link, Node};
    use std::cell::Cell;
    use std::cmp::Ordering;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::rc::Rc;

    #[test]
    /// Checks insertion, membership, length, emptiness, and duplicate handling.
    fn insert_contains_and_len_handle_duplicates() {
        let mut tree = BinarySearchTree::new();

        assert!(tree.is_empty());
        assert!(tree.insert(5));
        assert!(tree.insert(2));
        assert!(tree.insert(8));
        assert!(!tree.insert(5));

        assert_eq!(tree.len(), 3);
        assert!(!tree.is_empty());
        assert!(tree.contains(&2));
        assert!(tree.contains(&5));
        assert!(tree.contains(&8));
        assert!(!tree.contains(&4));
    }

    #[test]
    /// Checks that iteration yields all values in ascending order.
    fn iter_returns_values_in_sorted_order() {
        let mut tree = BinarySearchTree::new();
        for value in [8, 3, 10, 1, 6, 14, 4, 7, 13] {
            tree.insert(value);
        }

        assert_eq!(
            tree.iter().copied().collect::<Vec<_>>(),
            vec![1, 3, 4, 6, 7, 8, 10, 13, 14]
        );
    }

    #[test]
    /// Checks that repeatedly taking the maximum updates the tree and its length.
    fn take_max_returns_largest_value_and_updates_tree() {
        let mut tree = BinarySearchTree::new();

        assert_eq!(tree.take_max(), None);

        for value in [8, 3, 10, 1, 6, 14, 13] {
            tree.insert(value);
        }

        assert_eq!(tree.take_max(), Some(14));
        assert_eq!(tree.len(), 6);
        assert_eq!(
            tree.iter().copied().collect::<Vec<_>>(),
            vec![1, 3, 6, 8, 10, 13]
        );
        assert_eq!(tree.take_max(), Some(13));
        assert_eq!(tree.take_max(), Some(10));
        assert_eq!(tree.take_max(), Some(8));
        assert_eq!(tree.take_max(), Some(6));
        assert_eq!(tree.take_max(), Some(3));
        assert_eq!(tree.take_max(), Some(1));
        assert_eq!(tree.take_max(), None);
        assert!(tree.is_empty());
    }

    #[test]
    /// Checks that repeatedly taking the minimum preserves the remaining values.
    fn take_min_returns_smallest_value_and_preserves_right_subtree() {
        let mut tree = BinarySearchTree::new();

        assert_eq!(tree.take_min(), None);

        for value in [8, 4, 12, 1, 3, 2, 6] {
            tree.insert(value);
        }

        assert_eq!(tree.take_min(), Some(1));
        assert_eq!(tree.len(), 6);
        assert_eq!(
            tree.iter().copied().collect::<Vec<_>>(),
            vec![2, 3, 4, 6, 8, 12]
        );
        assert_eq!(tree.take_min(), Some(2));
        assert_eq!(tree.take_min(), Some(3));
        assert_eq!(tree.take_min(), Some(4));
        assert_eq!(tree.take_min(), Some(6));
        assert_eq!(tree.take_min(), Some(8));
        assert_eq!(tree.take_min(), Some(12));
        assert_eq!(tree.take_min(), None);
        assert!(tree.is_empty());
    }

    #[test]
    /// Checks removal of leaf, one-child, and two-child nodes.
    fn remove_handles_leaf_one_child_and_two_child_nodes() {
        let mut tree = BinarySearchTree::new();
        for value in [20, 10, 30, 25, 27, 40] {
            tree.insert(value);
        }

        assert!(tree.remove(&20)); // Two children; successor 25 has right child 27.
        assert!(tree.remove(&10)); // Leaf.
        assert!(tree.remove(&40)); // Leaf.
        assert!(tree.remove(&30)); // One child after removing 40.
        assert!(!tree.remove(&99));

        assert_eq!(tree.iter().copied().collect::<Vec<_>>(), vec![25, 27]);
        assert_eq!(tree.len(), 2);
    }

    #[derive(Clone)]
    struct PanicOnCompare {
        key: i32,
        panic_next_compare: Rc<Cell<bool>>,
    }

    impl PartialEq for PanicOnCompare {
        /// Compares test values by their keys.
        fn eq(&self, other: &Self) -> bool {
            self.key == other.key
        }
    }

    impl Eq for PanicOnCompare {}

    impl PartialOrd for PanicOnCompare {
        /// Returns the ordering of the values' keys.
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    impl Ord for PanicOnCompare {
        /// Compares keys, optionally panicking once when the test requests it.
        fn cmp(&self, other: &Self) -> Ordering {
            if self.panic_next_compare.replace(false) {
                panic!("comparison panic requested by test");
            }
            self.key.cmp(&other.key)
        }
    }

    #[test]
    /// Checks that a comparison panic during removal leaves the tree unchanged.
    fn remove_preserves_tree_if_comparison_panics() {
        let panic_next_compare = Rc::new(Cell::new(false));
        let mut tree = BinarySearchTree::new();
        for key in [1, 2, 3] {
            tree.insert(PanicOnCompare {
                key,
                panic_next_compare: Rc::clone(&panic_next_compare),
            });
        }

        panic_next_compare.set(true);
        let probe = PanicOnCompare {
            key: 2,
            panic_next_compare: Rc::clone(&panic_next_compare),
        };
        let result = catch_unwind(AssertUnwindSafe(|| tree.remove(&probe)));

        assert!(result.is_err());
        assert_eq!(tree.len(), 3);
        assert_eq!(
            tree.iter().map(|value| value.key).collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
    }

    #[test]
    /// Checks searching, maximum removal, and iterative destruction on a deep tree.
    fn deeply_skewed_tree_can_be_searched_removed_and_dropped() {
        const DEPTH: i32 = 50_000;

        let mut root: Link<i32> = None;
        let mut link = &mut root;
        for value in 0..DEPTH {
            *link = Some(Box::new(Node::new(value, Color::Black)));
            link = &mut link.as_mut().unwrap().right;
        }

        let mut tree = BinarySearchTree {
            root,
            len: DEPTH as usize,
        };
        assert!(tree.contains(&(DEPTH - 1)));
        assert_eq!(tree.take_max(), Some(DEPTH - 1));
        assert_eq!(tree.len(), DEPTH as usize - 1);
        drop(tree);
    }
}
