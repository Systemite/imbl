// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use std::iter::FromIterator;
use std::ops::{Deref, DerefMut};

use imbl_sized_chunks::InlineArray;

/// Inline storage for at most `N + 1` child pointers.
///
/// `InlineArray` derives its capacity from the byte size of its backing type.
/// Alignment padding can provide room for additional elements, so `ChildBuffer`
/// enforces a logical capacity of `N + 1`.
#[derive(Debug)]
pub(crate) struct ChildBuffer<T, const N: usize>(InlineArray<T, ([T; N], T, usize)>);

impl<T, const N: usize> ChildBuffer<T, N> {
    fn new() -> Self {
        Self(InlineArray::new())
    }

    /// Insert a child at `index`.
    ///
    /// # Panics
    ///
    /// Panics if `index` is greater than the length or the buffer is full.
    pub(super) fn insert(&mut self, index: usize, value: T) {
        assert!(self.len() < N + 1, "child buffer is full");
        self.0.insert(index, value);
    }

    /// Remove and return the child at `index`.
    ///
    /// # Panics
    ///
    /// Panics if `index` is greater than or equal to the length.
    pub(super) fn remove(&mut self, index: usize) -> T {
        self.0.remove(index).expect("child index out of bounds")
    }

    /// Remove and return the last child.
    ///
    /// # Panics
    ///
    /// Panics if the buffer is empty.
    pub(super) fn pop_back(&mut self) -> T {
        self.0.pop().expect("child buffer is empty")
    }

    /// Move the children from `at` onwards into a new buffer.
    ///
    /// # Panics
    ///
    /// Panics if `at` is greater than the length.
    pub(super) fn split_off(&mut self, at: usize) -> Self {
        Self(self.0.split_off(at))
    }

    /// Insert children at `index` in the order yielded by `values`.
    ///
    /// # Panics
    ///
    /// Panics if `index` is greater than the length or the values exceed the
    /// remaining capacity.
    pub(super) fn insert_from(&mut self, index: usize, values: impl IntoIterator<Item = T>) {
        let old_len = self.len();
        assert!(index <= old_len, "child insertion index out of bounds");
        self.extend(values);
        let count = self.len() - old_len;
        self.0[index..].rotate_right(count);
    }

    /// Move `count` children from the front of `other` to the back of `self`,
    /// preserving their order.
    ///
    /// # Panics
    ///
    /// Panics if `other` has fewer than `count` children or `self` has fewer
    /// than `count` free slots.
    pub(super) fn drain_from_front(&mut self, other: &mut Self, count: usize) {
        assert!(count <= other.len(), "not enough children to drain");
        assert!(self.len() + count <= N + 1, "not enough free child slots");
        let old_len = self.len();
        // Move the prefix to the back so each removal is O(1), then restore
        // its order in the destination. No pointer cloning is needed.
        other.0.rotate_left(count);
        for _ in 0..count {
            self.0.push(other.pop_back());
        }
        self.0[old_len..].reverse();
    }

    /// Move `count` children from the back of `other` to the front of `self`,
    /// preserving their order.
    ///
    /// # Panics
    ///
    /// Panics if `other` has fewer than `count` children or `self` has fewer
    /// than `count` free slots.
    pub(super) fn drain_from_back(&mut self, other: &mut Self, count: usize) {
        assert!(count <= other.len(), "not enough children to drain");
        assert!(self.len() + count <= N + 1, "not enough free child slots");
        let old_len = self.len();
        for _ in 0..count {
            self.0.push(other.pop_back());
        }
        self.0[old_len..].reverse();
        self.0.rotate_right(count);
    }
}

impl<T, const N: usize> Deref for ChildBuffer<T, N> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.0
    }
}

impl<T, const N: usize> DerefMut for ChildBuffer<T, N> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.0
    }
}

impl<T, const N: usize> Extend<T> for ChildBuffer<T, N> {
    /// # Panics
    ///
    /// Panics if the values exceed the remaining capacity.
    fn extend<I: IntoIterator<Item = T>>(&mut self, values: I) {
        for value in values {
            assert!(self.len() < N + 1, "child buffer is full");
            self.0.push(value);
        }
    }
}

impl<T, const N: usize> FromIterator<T> for ChildBuffer<T, N> {
    /// # Panics
    ///
    /// Panics if the iterator yields more than `N + 1` children.
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        let mut out = Self::new();
        out.extend(values);
        out
    }
}

impl<T: Clone, const N: usize> Clone for ChildBuffer<T, N> {
    fn clone(&self) -> Self {
        // InlineArray's clone avoids a capacity check for each child. Archery's
        // built-in pointer kinds clone without panicking. If a custom pointer
        // kind panics while cloning, InlineArray leaks the children cloned so far.
        Self(self.0.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfers_preserve_order() {
        const N: usize = 6;
        for src_len in 0..=N + 1 {
            for dst_len in 0..=N + 1 {
                for count in 0..=src_len.min(N + 1 - dst_len) {
                    let src: Vec<_> = (0..src_len).collect();
                    let dst: Vec<_> = (100..100 + dst_len).collect();
                    let mut a: ChildBuffer<_, N> = src.iter().copied().collect();
                    let mut b: ChildBuffer<_, N> = dst.iter().copied().collect();
                    b.drain_from_front(&mut a, count);
                    assert_eq!(&*a, &src[count..]);
                    assert!(b.iter().eq(dst.iter().chain(&src[..count])));

                    let mut a: ChildBuffer<_, N> = src.iter().copied().collect();
                    let mut b: ChildBuffer<_, N> = dst.iter().copied().collect();
                    b.drain_from_back(&mut a, count);
                    assert_eq!(&*a, &src[..src_len - count]);
                    assert!(b.iter().eq(src[src_len - count..].iter().chain(&dst)));
                }
            }
        }
    }

    #[test]
    fn split_and_insert_at_every_boundary() {
        let original: ChildBuffer<_, 6> = (0..7).map(|n| n.to_string()).collect();
        for at in 0..=7 {
            let mut left = original.clone();
            let right = left.split_off(at);
            assert_eq!(&*left, &original[..at]);
            assert_eq!(&*right, &original[at..]);
            left.insert_from(at, right.iter().cloned());
            assert_eq!(&*left, &*original);
        }
        for at in 0..7 {
            let mut buffer = original.clone();
            let removed = buffer.remove(at);
            buffer.insert(at, removed);
            assert_eq!(&*buffer, &*original);
        }
        let mut buffer: ChildBuffer<_, 6> = [0, 3, 4].iter().copied().collect();
        buffer.insert_from(1, [1, 2]);
        assert_eq!(&*buffer, &[0, 1, 2, 3, 4]);
    }

    #[test]
    #[should_panic]
    fn padding_does_not_increase_logical_capacity() {
        let _: ChildBuffer<u8, 6> = (0..8).collect();
    }
}
