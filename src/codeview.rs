
use std::collections::{ HashMap, btree_map::Iter as BTreeIter };
use std::cell::{ RefCell };

use log::*;

use slint::{ Model, ModelTracker };

use crate::ui::{ CodeViewData };
use crate::dummy_spanmap::{ SpanMap, SpanIndex, SegOffset };

// ------------------------------------------------------------------------------------------------
// CodeViewModel
// ------------------------------------------------------------------------------------------------

// TODO: this a good value??
/// how many rows can be cached at a time
const CACHE_CAPACITY: usize = 100;

/// when a row is requested, how many items before/after that row will be prefetched
const CACHE_PREFETCH_DISTANCE: usize = 15;

pub struct CodeViewModel<'s> {
	spanmap: &'s SpanMap,

	/// cache maps from [`SpanIndex`] to [`SegOffset`].
	cache: RefCell<HashMap<SpanIndex, SegOffset>>,
}

impl<'s> CodeViewModel<'s> {
	pub fn new(spanmap: &'s SpanMap) -> Self {
		Self {
			spanmap,
			cache: RefCell::new(HashMap::with_capacity(CACHE_CAPACITY)),
		}
	}

	/// ensure that the cache has enough space to insert `num_spans` items, by evicting old items,
	/// but do not evict any items within `CACHE_PREFETCH_DISTANCE` of `keep_around`.
	fn ensure_cache_has_space_for(&self, num_spans: usize, keep_around: SpanIndex) {
		let cache_size = self.cache.borrow().len();

		if cache_size + num_spans > CACHE_CAPACITY {
			debug!("  cache eviction starting: have {} items, need space for {}",
				cache_size, num_spans);

			let mut to_remove = cache_size - (CACHE_CAPACITY - num_spans);

			// since this is a HashMap, a random selection of to_remove items will be removed.
			// random gets you within 10% of LRU, and is much easier to implement.

			// TODO: is it possible to implement this without .retain() which visits every item
			// in the cache? shame it doesn't accept a `std::ops::ControlFlow` for early exit
			self.cache.borrow_mut().retain(|&idx, _| {
				if idx.is_within_delta_inclusive(keep_around, CACHE_PREFETCH_DISTANCE) {
					true
				} else if to_remove != 0 {
					debug!("    evicting row {}", idx.0);
					to_remove -= 1;
					false
				} else {
					true
				}
			});

			// debug!("  cache eviction done: now have {} items", self.cache.borrow().len());
		}
	}

	/// ensures the given [`SpanIndex`] is cached, and returns its [`SegOffset`].
	fn ensure_cached(&self, idx: SpanIndex) -> SegOffset {
		match self.cache.borrow().get(&idx) {
			Some(&offs) => {
				// debug!("cache hit! {} => {:04X}", idx.0, offs.0);
				return offs;
			}
			None => {
				debug!("cache miss! {}", idx.0);
			}
		}

		// cache is empty; gotta refill
		let new_start_idx = idx.0.saturating_sub(CACHE_PREFETCH_DISTANCE);
		let new_end_idx   = self.spanmap.len().min(idx.0 + CACHE_PREFETCH_DISTANCE + 1);

		debug!("  caching indexes [{} .. {})", new_start_idx, new_end_idx);

		// get an iterator that brackets the items [new_start_idx, new_end_idx)
		let mut iter = self.bracket(new_start_idx, new_end_idx);

		// now we need to find the offsets and put them in the cache
		let num_spans = iter.len();
		assert!(num_spans > 0);

		// this over-evicts when scrolling; many of the items within the range are already in the
		// cache. this results in the cache being (empirically) ~CACHE_PREFETCH_DISTANCE items
		// short of full while scrolling. however when jumping, the cache can fill completely.
		self.ensure_cache_has_space_for(num_spans, idx);

		let mut cache = self.cache.borrow_mut();

		for i in 0 .. num_spans {
			cache.insert(SpanIndex(new_start_idx + i), *iter.next().unwrap().0);
		}

		drop(cache); // no more mut
		debug!("  =========> cache size {}", self.cache.borrow().len());
		*self.cache.borrow().get(&idx).unwrap()
	}

	/// takes a start and end index. returns an iterator whose first item is the `start_idx`th item
	/// in the spanmap and whose last item is the `end_idx-1`th item
	///
	/// WARNING: O(n) operation
	fn bracket(&self, start_idx: usize, end_idx: usize) -> BTreeIter<'_, SegOffset, String> {
		let mut ret = self.spanmap.iter();

		for _ in 0 .. start_idx {
			// .unwrap() okay because row_data() ensures the row < spans.len(), and start_idx
			// is derived from that
			ret.next().unwrap();
		}

		for _ in 0 .. (self.spanmap.len() - end_idx) {
			// again saaaaaafe
			ret.next_back().unwrap();
		}

		ret
	}

	fn get_nth_span(&self, n: SpanIndex) -> (SegOffset, &str) {
		let segoffs = self.ensure_cached(n);
		(segoffs, self.spanmap.span_at(segoffs.0))
	}
}

impl<'s> Model for CodeViewModel<'s> {
	type Data = CodeViewData;

	fn row_count(&self) -> usize {
		self.spanmap.len()
	}

	fn row_data(&self, row: usize) -> Option<Self::Data> {
		if row >= self.row_count() {
			// docs say "This function should ***normally*** be called with row < row_count"
			// so I'm guessing there are cases where it might not be?
			return None;
		}

		let (segoffs, text) = self.get_nth_span(SpanIndex(row));
		Some(CodeViewData {
			text: format!("[{}]\n{}", row, text).into(),
			seg: 0,
			offs: segoffs.into(),
		})
	}

	fn model_tracker(&self) -> &dyn ModelTracker {
		// TODO
		&()
	}
}