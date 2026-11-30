use super::RecursiveSizeBalancedTree;
use platform_num::LinkReference;

// A tree of height h needs at least Fibonacci(h + 2) - 1 nodes. At
// height 185 that count exceeds u128, the widest supported node index.
const MIN_NODES: [u128; 185] = {
    let mut bounds = [0; 185];
    bounds[1] = 1;
    let mut height = 2;
    while height < bounds.len() {
        bounds[height] = bounds[height - 1] + bounds[height - 2] + 1;
        height += 1;
    }
    bounds
};

/// Returns the maximum height (in levels) of a size-balanced tree of `size` nodes.
///
/// The empty tree has height zero. The bound follows the same recurrence as
/// the minimum node count of an AVL tree.
#[must_use]
pub fn maximum_balanced_height(size: u128) -> usize {
    MIN_NODES.partition_point(|&minimum| minimum <= size) - 1
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Right,
}

impl Side {
    pub(super) const fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    pub(super) unsafe fn get<T: LinkReference>(
        self,
        tree: &(impl RecursiveSizeBalancedTree<T> + ?Sized),
        parent: T,
    ) -> T {
        unsafe {
            match self {
                Self::Left => tree.get_left(parent),
                Self::Right => tree.get_right(parent),
            }
        }
    }

    pub(super) unsafe fn set<T: LinkReference>(
        self,
        tree: &mut (impl RecursiveSizeBalancedTree<T> + ?Sized),
        parent: T,
        child: T,
    ) {
        unsafe {
            match self {
                Self::Left => tree.set_left(parent, child),
                Self::Right => tree.set_right(parent, child),
            }
        }
    }

    pub(super) unsafe fn promote<T: LinkReference>(
        self,
        tree: &mut (impl RecursiveSizeBalancedTree<T> + ?Sized),
        mut root: T,
    ) -> T {
        unsafe {
            match self {
                Self::Left => tree.right_rotate(&raw mut root),
                Self::Right => tree.left_rotate(&raw mut root),
            }
        }
        root
    }
}

pub(super) unsafe fn direction<T: LinkReference>(
    tree: &(impl RecursiveSizeBalancedTree<T> + ?Sized),
    node: T,
    current: T,
) -> Option<Side> {
    unsafe {
        if node == current {
            None
        } else if tree.first_is_to_the_left_of_second(node, current) {
            Some(Side::Left)
        } else if tree.first_is_to_the_right_of_second(node, current) {
            Some(Side::Right)
        } else {
            None
        }
    }
}

// Runs the rotation part of Chen's Maintain. If the path to the inserted
// node identifies the only grandchild that could have grown, only check it.
pub(super) unsafe fn rotate_if_needed<T: LinkReference>(
    tree: &mut (impl RecursiveSizeBalancedTree<T> + ?Sized),
    root: T,
    heavy: Side,
    grown: Option<Side>,
) -> Option<T> {
    unsafe {
        // Edit-path nodes are nonempty. A node promoted by a rotation has
        // two children, so its follow-up repairs also have nonempty roots.
        let child = heavy.get(tree, root);
        if child == T::from_byte(0) {
            return None;
        }
        let other_size = tree.get_size_or_zero(heavy.opposite().get(tree, root));
        if !matches!(grown, Some(side) if side != heavy)
            && tree.get_size_or_zero(heavy.get(tree, child)) > other_size
        {
            return Some(heavy.promote(tree, root));
        }
        let inner = heavy.opposite();
        if !matches!(grown, Some(side) if side != inner)
            && tree.get_size_or_zero(inner.get(tree, child)) > other_size
        {
            let child = inner.promote(tree, child);
            heavy.set(tree, root, child);
            return Some(heavy.promote(tree, root));
        }
        None
    }
}

pub(super) unsafe fn replacement_side<T: LinkReference>(
    tree: &(impl RecursiveSizeBalancedTree<T> + ?Sized),
    left: T,
    right: T,
) -> Side {
    unsafe {
        if tree.get_size(left) > tree.get_size(right) {
            Side::Left
        } else {
            Side::Right
        }
    }
}

pub(super) fn node_count<T: LinkReference>(size: T) -> u128 {
    size.try_into().expect("a subtree size must fit in u128")
}

pub(super) enum EditError {
    Unchanged,
    OverlongPath,
}

#[inline]
pub(super) unsafe fn edit<T: LinkReference, Tree: RecursiveSizeBalancedTree<T> + ?Sized>(
    tree: &mut Tree,
    root: *mut T,
    node: T,
    inserting: bool,
    attempt: unsafe fn(&mut Tree, T, T, usize) -> Result<T, EditError>,
) {
    unsafe {
        let mut current = *root;
        loop {
            let limit = maximum_balanced_height(node_count(tree.get_size_or_zero(current)));
            match attempt(tree, current, node, limit) {
                Ok(updated) => {
                    *root = updated;
                    return;
                }
                Err(EditError::Unchanged) => return,
                Err(EditError::OverlongPath) => {
                    // An unsuccessful edit also leaves an old tree untouched.
                    let mut equal = current;
                    while equal != T::from_byte(0) {
                        let Some(side) = direction(tree, node, equal) else {
                            break;
                        };
                        equal = side.get(tree, equal);
                    }
                    if if inserting {
                        equal != T::from_byte(0)
                    } else {
                        equal != node
                    } {
                        return;
                    }
                    current = rebuild(tree, current);
                    *root = current;
                }
            }
        }
    }
}

// A position is a root or a child slot identified by its parent. Passing IDs
// through rotations avoids keeping raw pointers into the caller's storage.
#[derive(Clone, Copy)]
pub(super) enum Position<T> {
    Root,
    Child(T, Side),
}

impl<T: LinkReference> Position<T> {
    pub(super) unsafe fn get(
        self,
        tree: &(impl RecursiveSizeBalancedTree<T> + ?Sized),
        root: T,
    ) -> T {
        unsafe {
            match self {
                Self::Root => root,
                Self::Child(parent, side) => side.get(tree, parent),
            }
        }
    }

    pub(super) unsafe fn set(
        self,
        tree: &mut (impl RecursiveSizeBalancedTree<T> + ?Sized),
        root: &mut T,
        value: T,
    ) {
        unsafe {
            match self {
                Self::Root => *root = value,
                Self::Child(parent, side) => side.set(tree, parent, value),
            }
        }
    }
}

pub(super) unsafe fn rebuild<T: LinkReference>(
    tree: &mut (impl RecursiveSizeBalancedTree<T> + ?Sized),
    mut root: T,
) -> T {
    unsafe {
        let zero = T::from_byte(0);
        let count = node_count(tree.get_size_or_zero(root));
        if count < 2 {
            return root;
        }

        // Day–Stout–Warren. First rotate away every left link to form a vine.
        let mut position = Position::Root;
        let mut node = root;
        while node != zero {
            if tree.get_left(node) == zero {
                position = Position::Child(node, Side::Right);
                node = tree.get_right(node);
            } else {
                node = Side::Left.promote(tree, node);
                position.set(tree, &mut root, node);
            }
        }

        // Fold the excess nodes into the bottom level, then halve the spine
        // on each pass. The perfect portion has 2^k - 1 nodes.
        let mut perfect = count
            .checked_add(1)
            .map_or(u128::MAX, |next| (1 << next.ilog2()) - 1);
        let mut rotations = count - perfect;
        loop {
            position = Position::Root;
            node = root;
            for _ in 0..rotations {
                let promoted = Side::Right.promote(tree, node);
                position.set(tree, &mut root, promoted);
                position = Position::Child(promoted, Side::Right);
                node = tree.get_right(promoted);
            }
            perfect /= 2;
            if perfect == 0 {
                return root;
            }
            rotations = perfect;
        }
    }
}
