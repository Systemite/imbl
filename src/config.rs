// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

/// The branching factor of RRB-trees
#[cfg(feature = "small-chunks")]
pub(crate) const VECTOR_CHUNK_SIZE: usize = 4;
#[cfg(not(feature = "small-chunks"))]
pub(crate) const VECTOR_CHUNK_SIZE: usize = 64;

/// The default B-tree node size for `GenericOrdMap` and `GenericOrdSet`.
///
/// The usual default is 16, which balances lookup and bulk operation costs
/// against the cost of copying nodes for persistent updates. The `small-chunks`
/// feature uses 6 to exercise both merging and rebalancing during deletion tests.
///
/// Node sizes must be even and at least 4, as enforced by
/// [`check_node_size`](crate::nodes::btree::check_node_size).
pub(crate) const ORD_CHUNK_SIZE: usize = if cfg!(feature = "small-chunks") {
    6
} else {
    16
};

/// The level size of HAMTs, in bits
/// Branching factor is 2 ^ HashLevelSize.
// The smallest supported value is 3 currently, as the small node
// (half the size of a full node) requires at least 4 slots.
#[cfg(feature = "small-chunks")]
pub(crate) const HASH_LEVEL_SIZE: usize = 3;
// Value of 5 (branching factor 32) chosen based on performance analysis. Smaller value 4
// (branching factor 16) improves immutable inserts by 16-25% but suffers severe lookup
// regressions. Under typical workloads (e.g. 70% lookup, 25% small mutation, 5% bulk mutation),
// 5 is arguably better overall.
#[cfg(not(feature = "small-chunks"))]
pub(crate) const HASH_LEVEL_SIZE: usize = 5;
