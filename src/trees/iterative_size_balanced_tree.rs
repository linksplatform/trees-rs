use super::RecursiveSizeBalancedTree;
use super::balance::{
    self, EditError, Position, Side, direction, replacement_side, rotate_if_needed,
};
use platform_num::LinkReference;
use std::mem::MaybeUninit;

/// Extends [`RecursiveSizeBalancedTree`] with non-recursive mutations.
///
/// Implement the storage accessors in [`RecursiveSizeBalancedTree`], then
/// implement this trait for your storage. Both variants perform the same
/// balancing rotations. Iterative insertion remembers its path to skip
/// grandchild size reads when possible.
///
/// # Safety
///
/// The root pointer must be valid for reading and writing throughout the
/// operation. All reachable nodes must be valid, with accurate subtree sizes
/// and an acyclic search-tree ordering. Zero is reserved for empty links.
pub trait IterativeSizeBalancedTree<T: LinkReference>: RecursiveSizeBalancedTree<T> {
    /// Inserts a detached node with clear child links.
    ///
    /// An existing node or equivalent key leaves the tree unchanged. The new
    /// subtree size must fit in `T`. An edit that finds an overlong path in a
    /// legacy tree rebuilds the tree before retrying.
    unsafe fn attach(&mut self, root: *mut T, node: T) {
        unsafe {
            if *root == T::from_byte(0) {
                self.set_size(node, T::from_byte(1));
                *root = node;
            } else {
                self.attach_core(root, node);
            }
        }
    }

    /// Removes and clears a node. An absent node leaves the tree unchanged.
    ///
    /// Both the key and the node index must match. A successful removal that
    /// finds an overlong path in a legacy tree rebuilds the tree before retrying.
    unsafe fn detach(&mut self, root: *mut T, node: T) {
        unsafe { self.detach_core(root, node) };
    }

    /// Implements iterative insertion for a subtree. See [`Self::attach`].
    unsafe fn attach_core(&mut self, root: *mut T, node: T) {
        unsafe {
            balance::edit(self, root, node, true, attach);
        }
    }

    /// Implements iterative removal for a subtree. See [`Self::detach`].
    unsafe fn detach_core(&mut self, root: *mut T, node: T) {
        unsafe {
            balance::edit(self, root, node, false, detach);
        }
    }
}

#[derive(Clone, Copy)]
struct Step<T> {
    node: T,
    side: Side,
}

#[derive(Clone, Copy)]
struct Repair<T> {
    position: Position<T>,
    heavy: Side,
}

// Keep ordinary operations allocation-free, with room to grow for particularly
// deep paths or long chains of rotation repairs. Only initialized slots are read.
struct Stack<T: Copy> {
    inline: [MaybeUninit<T>; 32],
    overflow: Vec<T>,
    len: usize,
}

impl<T: Copy> Stack<T> {
    const fn new() -> Self {
        Self {
            inline: [MaybeUninit::uninit(); 32],
            overflow: Vec::new(),
            len: 0,
        }
    }

    fn push(&mut self, step: T) {
        if self.len < self.inline.len() {
            self.inline[self.len].write(step);
        } else {
            self.overflow.push(step);
        }
        self.len += 1;
    }

    fn pop(&mut self) -> Option<T> {
        self.len = self.len.checked_sub(1)?;
        if self.len < self.inline.len() {
            // push initialized this slot, and Copy values need no drop.
            Some(unsafe { self.inline[self.len].assume_init_read() })
        } else {
            self.overflow.pop()
        }
    }
}

unsafe fn maintain<T: LinkReference>(
    tree: &mut (impl RecursiveSizeBalancedTree<T> + ?Sized),
    root: T,
    heavy: Side,
    grown: Option<Side>,
    repairs: &mut Stack<Repair<T>>,
) -> (T, bool) {
    unsafe {
        let Some(mut root) = rotate_if_needed(tree, root, heavy, grown) else {
            return (root, false);
        };

        let mut position = Position::Root;
        let mut top = root;
        loop {
            // Push in reverse order to match the recursive Maintain.
            for (position, heavy) in [
                (position, Side::Left),
                (position, Side::Right),
                (Position::Child(top, Side::Right), Side::Right),
                (Position::Child(top, Side::Left), Side::Left),
            ] {
                repairs.push(Repair { position, heavy });
            }
            loop {
                let Some(repair) = repairs.pop() else {
                    return (root, true);
                };
                let current = repair.position.get(tree, root);
                if let Some(rotated) = rotate_if_needed(tree, current, repair.heavy, None) {
                    position = repair.position;
                    position.set(tree, &mut root, rotated);
                    top = rotated;
                    break;
                }
            }
        }
    }
}

unsafe fn attach<T: LinkReference>(
    tree: &mut (impl RecursiveSizeBalancedTree<T> + ?Sized),
    mut root: T,
    node: T,
    limit: usize,
) -> Result<T, EditError> {
    unsafe {
        let mut path = Stack::new();
        while root != T::from_byte(0) {
            if path.len == limit {
                return Err(EditError::OverlongPath);
            }
            let side = direction(tree, node, root).ok_or(EditError::Unchanged)?;
            path.push(Step { node: root, side });
            root = side.get(tree, root);
        }

        tree.set_size(node, T::from_byte(1));
        let Some(parent) = path.pop() else {
            return Ok(node);
        };
        // The new leaf has no children, so its parent cannot need a rotation.
        parent.side.set(tree, parent.node, node);
        tree.inc_size(parent.node);
        let mut root = parent.node;
        let mut grown = Some(parent.side);
        let mut repairs = Stack::new();
        while let Some(step) = path.pop() {
            step.side.set(tree, step.node, root);
            tree.inc_size(step.node);
            let (updated, rotated) = maintain(tree, step.node, step.side, grown, &mut repairs);
            root = updated;
            // A rotation may have changed both grandchildren at the next level.
            grown = if rotated { None } else { Some(step.side) };
        }
        Ok(root)
    }
}

unsafe fn detach<T: LinkReference>(
    tree: &mut (impl RecursiveSizeBalancedTree<T> + ?Sized),
    mut root: T,
    node: T,
    limit: usize,
) -> Result<T, EditError> {
    unsafe {
        let zero = T::from_byte(0);
        let mut path = Stack::new();
        loop {
            if root == zero {
                return Err(EditError::Unchanged);
            }
            if path.len == limit {
                return Err(EditError::OverlongPath);
            }
            let Some(side) = direction(tree, node, root) else {
                break;
            };
            path.push(Step { node: root, side });
            root = side.get(tree, root);
        }
        if root != node {
            return Err(EditError::Unchanged);
        }

        let left = tree.get_left(node);
        let right = tree.get_right(node);
        let mut repairs = Stack::new();
        let updated = if left == zero {
            right
        } else if right == zero {
            left
        } else {
            let ancestors = path.len;
            let from = replacement_side(tree, left, right);
            let toward = from.opposite();
            let mut replacement = from.get(tree, node);
            loop {
                if path.len + 1 == limit {
                    return Err(EditError::OverlongPath);
                }
                let next = toward.get(tree, replacement);
                if next == zero {
                    break;
                }
                path.push(Step {
                    node: replacement,
                    side: toward,
                });
                replacement = next;
            }

            let child = from.get(tree, replacement);
            let child = repair_removal(tree, child, &mut path, ancestors, &mut repairs);
            from.set(tree, replacement, child);
            toward.set(tree, replacement, toward.get(tree, node));
            tree.set_size(replacement, tree.get_size(node) - T::from_byte(1));
            maintain(tree, replacement, toward, None, &mut repairs).0
        };
        tree.clear_node(node);
        Ok(repair_removal(tree, updated, &mut path, 0, &mut repairs))
    }
}

unsafe fn repair_removal<T: LinkReference>(
    tree: &mut (impl RecursiveSizeBalancedTree<T> + ?Sized),
    mut root: T,
    path: &mut Stack<Step<T>>,
    remaining: usize,
    repairs: &mut Stack<Repair<T>>,
) -> T {
    unsafe {
        while path.len > remaining {
            let step = path.pop().expect("a path step remains");
            step.side.set(tree, step.node, root);
            tree.dec_size(step.node);
            root = maintain(tree, step.node, step.side.opposite(), None, repairs).0;
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::Stack;

    #[test]
    fn scratch_stack_spills_and_reuses_its_capacity() {
        let mut stack = Stack::new();
        for _ in 0..2 {
            for value in 0..40 {
                stack.push(value);
            }
            for value in (0..40).rev() {
                assert_eq!(stack.pop(), Some(value));
            }
            assert_eq!(stack.pop(), None);
        }
    }
}
