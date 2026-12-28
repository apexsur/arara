//! Filling runs of cells two at a time. Run under [`crate::cpu::V3::run`],
//! a fill of cell pairs becomes one 32-byte store per pair; baseline
//! x86-64 code splits each cell into two 8-byte stores.
use super::Cell;

/// Sets every cell of `cells` to `cell`, a pair of cells per store.
// Where the whole build may use AVX2 (`make install`), a function of its own
// keeps the pairs whole: inlined, they are stored field by field again.
#[cfg_attr(target_feature = "avx2", inline(never))]
#[cfg_attr(not(target_feature = "avx2"), inline(always))]
pub(super) fn pairs(cells: &mut [Cell], cell: Cell) {
	let (pairs, rest) = cells.as_chunks_mut::<2>();
	pairs.fill([cell; 2]);
	rest.fill(cell);
}
