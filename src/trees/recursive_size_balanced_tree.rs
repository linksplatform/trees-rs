use super::{balance, recursive_edit};
use platform_num::LinkReference;

/// Base trait for a size-balanced binary search tree (SBT).
///
/// Provides node accessors, tree rotations (`left_rotate`, `right_rotate`),
/// navigation (`get_leftest`, `get_rightest`, `get_next`, `get_previous`),
/// recursive insertion and removal, and queries (`contains`).
///
/// Implementors supply the storage-level operations (the first 12 methods);
/// all other methods have default implementations built on those primitives.
///
/// For iterative `attach`/`detach`, see
/// [`IterativeSizeBalancedTree`](super::IterativeSizeBalancedTree).
///
/// # Safety
///
/// All methods are `unsafe` because they operate on raw node indices
/// without bounds checking — the caller must ensure that every index
/// passed to these methods refers to a valid, allocated node.
pub trait RecursiveSizeBalancedTree<T: LinkReference> {
    /// Returns a mutable raw pointer to the left-child field of `node`.
    unsafe fn get_mut_left_reference(&mut self, node: T) -> *mut T;

    /// Returns a mutable raw pointer to the right-child field of `node`.
    unsafe fn get_mut_right_reference(&mut self, node: T) -> *mut T;

    /// Returns a const raw pointer to the left-child field of `node`.
    unsafe fn get_left_reference(&self, node: T) -> *const T;

    /// Returns a const raw pointer to the right-child field of `node`.
    unsafe fn get_right_reference(&self, node: T) -> *const T;

    /// Returns the left child of `node`.
    unsafe fn get_left(&self, node: T) -> T;

    /// Returns the right child of `node`.
    unsafe fn get_right(&self, node: T) -> T;

    /// Returns the subtree size stored at `node`.
    unsafe fn get_size(&self, node: T) -> T;

    /// Sets the left child of `node`.
    unsafe fn set_left(&mut self, node: T, left: T);

    /// Sets the right child of `node`.
    unsafe fn set_right(&mut self, node: T, right: T);

    /// Sets the subtree size of `node`.
    unsafe fn set_size(&mut self, node: T, size: T);

    /// Returns `true` if `first` should be placed to the left of `second`.
    unsafe fn first_is_to_the_left_of_second(&self, first: T, second: T) -> bool;

    /// Returns `true` if `first` should be placed to the right of `second`.
    unsafe fn first_is_to_the_right_of_second(&self, first: T, second: T) -> bool;

    /// Inserts a detached node with clear child links using Chen's recursive maintenance.
    ///
    /// An existing node or equivalent key leaves the tree unchanged. The new
    /// subtree size must fit in `T`. An overlong path in a legacy tree triggers
    /// a complete rebuild before the insertion, bounding the recursive descent.
    ///
    /// The root pointer must be readable and writable throughout the call.
    unsafe fn attach_recursive(&mut self, root: *mut T, node: T) {
        unsafe {
            balance::edit(self, root, node, true, recursive_edit::attach);
        }
    }

    /// Removes and clears a node using Chen's recursive maintenance.
    ///
    /// An absent node or a different node with an equivalent key leaves the tree
    /// unchanged. A successful removal that finds an overlong path in a legacy
    /// tree rebuilds the tree before retrying.
    ///
    /// The root pointer must be readable and writable throughout the call.
    unsafe fn detach_recursive(&mut self, root: *mut T, node: T) {
        unsafe {
            balance::edit(self, root, node, false, recursive_edit::detach);
        }
    }

    /// Rebuilds the subtree into a complete size-balanced tree in linear time
    /// and constant extra memory using Day–Stout–Warren rotations.
    ///
    /// Use for trees persisted by an older implementation, including trees
    /// that violate Chen's invariant below the height bound. The input must
    /// be an acyclic search tree with accurate stored subtree sizes.
    /// The root pointer must be readable and writable throughout the call.
    unsafe fn rebuild_complete(&mut self, root: *mut T) {
        unsafe { *root = balance::rebuild(self, *root) };
    }

    /// Returns the left child of `node`, or `T::from_byte(0)` if `node` is zero.
    unsafe fn get_left_or_default(&self, node: T) -> T {
        unsafe {
            if node == T::from_byte(0) {
                T::from_byte(0)
            } else {
                self.get_left(node)
            }
        }
    }

    /// Returns the right child of `node`, or `T::from_byte(0)` if `node` is zero.
    unsafe fn get_right_or_default(&self, node: T) -> T {
        unsafe {
            if node == T::from_byte(0) {
                T::from_byte(0)
            } else {
                self.get_right(node)
            }
        }
    }

    /// Returns the size of `node`, or zero if `node` is zero.
    unsafe fn get_size_or_zero(&self, node: T) -> T {
        unsafe {
            if node == T::from_byte(0) {
                T::from_byte(0)
            } else {
                self.get_size(node)
            }
        }
    }

    /// Increments the subtree size of `node` by one.
    unsafe fn inc_size(&mut self, node: T) {
        unsafe {
            self.set_size(node, self.get_size(node) + T::from_byte(1));
        }
    }

    /// Decrements the subtree size of `node` by one.
    unsafe fn dec_size(&mut self, node: T) {
        unsafe {
            self.set_size(node, self.get_size(node) - T::from_byte(1));
        }
    }

    /// Returns the size of the left subtree of `node`.
    unsafe fn get_left_size(&self, node: T) -> T {
        unsafe { self.get_size_or_zero(self.get_left_or_default(node)) }
    }

    /// Returns the size of the right subtree of `node`.
    unsafe fn get_right_size(&self, node: T) -> T {
        unsafe { self.get_size_or_zero(self.get_right_or_default(node)) }
    }

    /// Recalculates the size of `node` from its children:
    /// `size = left_size + right_size + 1`.
    unsafe fn fix_size(&mut self, node: T) {
        unsafe {
            self.set_size(
                node,
                (self.get_left_size(node) + self.get_right_size(node)) + T::from_byte(1),
            );
        }
    }

    /// Performs a left rotation at the subtree rooted at `*root`,
    /// updating `*root` in place.
    unsafe fn left_rotate(&mut self, root: *mut T) {
        unsafe {
            *root = self.left_rotate_core(*root);
        }
    }

    /// Performs a left rotation and returns the new root.
    ///
    /// The caller must update the subtree root with the returned node, or use
    /// [`left_rotate`](Self::left_rotate) to update it in place. Ignoring the
    /// return value leaves the old root pointing at only part of the tree.
    ///
    /// ```compile_fail
    /// #![deny(unused_must_use)]
    /// use platform_trees::RecursiveSizeBalancedTree;
    ///
    /// unsafe fn rotate(tree: &mut impl RecursiveSizeBalancedTree<usize>, root: usize) {
    ///     unsafe { tree.left_rotate_core(root); }
    /// }
    /// ```
    #[must_use = "use the returned node to update the subtree root"]
    unsafe fn left_rotate_core(&mut self, root: T) -> T {
        unsafe {
            let right = self.get_right(root);
            self.set_right(root, self.get_left(right));
            self.set_left(right, root);
            self.set_size(right, self.get_size(root));
            self.fix_size(root);
            right
        }
    }

    /// Performs a right rotation at the subtree rooted at `*root`,
    /// updating `*root` in place.
    unsafe fn right_rotate(&mut self, root: *mut T) {
        unsafe {
            *root = self.right_rotate_core(*root);
        }
    }

    /// Performs a right rotation and returns the new root.
    ///
    /// The caller must update the subtree root with the returned node, or use
    /// [`right_rotate`](Self::right_rotate) to update it in place. Ignoring the
    /// return value leaves the old root pointing at only part of the tree.
    ///
    /// ```compile_fail
    /// #![deny(unused_must_use)]
    /// use platform_trees::RecursiveSizeBalancedTree;
    ///
    /// unsafe fn rotate(tree: &mut impl RecursiveSizeBalancedTree<usize>, root: usize) {
    ///     unsafe { tree.right_rotate_core(root); }
    /// }
    /// ```
    #[must_use = "use the returned node to update the subtree root"]
    unsafe fn right_rotate_core(&mut self, root: T) -> T {
        unsafe {
            let left = self.get_left(root);
            self.set_left(root, self.get_right(left));
            self.set_right(left, root);
            self.set_size(left, self.get_size(root));
            self.fix_size(root);
            left
        }
    }

    /// Returns the rightmost (maximum) node in the subtree, or zero for an empty subtree.
    unsafe fn get_rightest(&self, mut current: T) -> T {
        unsafe {
            let zero = T::from_byte(0);
            while current != zero {
                let child = self.get_right(current);
                if child == zero {
                    break;
                }
                current = child;
            }
            current
        }
    }

    /// Returns the leftmost (minimum) node in the subtree, or zero for an empty subtree.
    unsafe fn get_leftest(&self, mut current: T) -> T {
        unsafe {
            let zero = T::from_byte(0);
            while current != zero {
                let child = self.get_left(current);
                if child == zero {
                    break;
                }
                current = child;
            }
            current
        }
    }

    /// Returns the smallest node in the right subtree, or zero if it is empty.
    unsafe fn get_next(&self, node: T) -> T {
        unsafe { self.get_leftest(self.get_right(node)) }
    }

    /// Returns the largest node in the left subtree, or zero if it is empty.
    unsafe fn get_previous(&self, node: T) -> T {
        unsafe { self.get_rightest(self.get_left(node)) }
    }

    /// Returns `true` if `node` exists in the tree rooted at `root`.
    unsafe fn contains(&self, node: T, mut root: T) -> bool {
        unsafe {
            while root != T::from_byte(0) {
                if self.first_is_to_the_left_of_second(node, root) {
                    root = self.get_left(root);
                } else if self.first_is_to_the_right_of_second(node, root) {
                    root = self.get_right(root);
                } else {
                    return true;
                }
            }
            false
        }
    }

    /// Resets `node`'s left, right, and size fields to zero.
    unsafe fn clear_node(&mut self, node: T) {
        unsafe {
            self.set_left(node, T::from_byte(0));
            self.set_right(node, T::from_byte(0));
            self.set_size(node, T::from_byte(0));
        }
    }
}
