
use std::collections::{ HashMap };
use std::cell::{ Cell, RefCell };
use std::rc::{ Rc };

use log::*;

use slint::{ Model, ModelTracker, ModelNotify };

use adi::{ EA, SegId };

use crate::ui::{ CodeViewData };
use crate::dummy_spanmap::{ SpanIndex, SegOffset };
use crate::backend::{ Backend };

// ------------------------------------------------------------------------------------------------
// CodeViewModel
// ------------------------------------------------------------------------------------------------

// TODO: this a good value??
/// how many rows can be cached at a time
const CACHE_CAPACITY: usize = 100;

/// when a row is requested, how many items before/after that row will be prefetched
const CACHE_PREFETCH_DISTANCE: usize = 15;

pub struct CodeViewModel {
	backend:     Rc<Backend>,
	seg:         SegId,
	spanmap_len: Cell<usize>,

	/// cache maps from [`SpanIndex`] to [`SegOffset`].
	cache: RefCell<HashMap<SpanIndex, SegOffset>>,

	notify: ModelNotify,
}

impl CodeViewModel {
	pub fn new(seg: SegId, backend: Rc<Backend>) -> Self {
		let spanmap_len = Cell::new(backend.get_num_spans(seg));
		Self {
			backend,
			seg,
			spanmap_len,
			cache: RefCell::new(HashMap::with_capacity(CACHE_CAPACITY)),
			notify: ModelNotify::default(),
		}
	}

	fn evict_row(&self, row: SpanIndex) {
		if self.cache.borrow_mut().remove(&row).is_some() {
			debug!("  evicting row {}", row.0);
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
		let new_end_idx   = self.spanmap_len.get().min(idx.0 + CACHE_PREFETCH_DISTANCE + 1);

		debug!("  caching indexes [{} .. {})", new_start_idx, new_end_idx);

		// get an iterator that brackets the items [new_start_idx, new_end_idx)

		let eas = self.backend.get_span_range_eas(self.seg, new_start_idx, new_end_idx);

		// now we need to find the offsets and put them in the cache
		let num_spans = eas.len();
		assert!(num_spans > 0);

		// this over-evicts when scrolling; many of the items within the range are already in the
		// cache. this results in the cache being (empirically) ~CACHE_PREFETCH_DISTANCE items
		// short of full while scrolling. however when jumping, the cache can fill completely.
		self.ensure_cache_has_space_for(num_spans, idx);

		let mut cache = self.cache.borrow_mut();

		for i in 0 .. num_spans {
			cache.insert(SpanIndex(new_start_idx + i), SegOffset(eas[i].offs()));
		}

		drop(cache); // no more mut
		debug!("  =========> cache size {}", self.cache.borrow().len());
		*self.cache.borrow().get(&idx).unwrap()
	}

	fn render_nth_span(&self, n: SpanIndex) -> (SegOffset, String) {
		let segoffs = self.ensure_cached(n);
		let ea = EA::new(self.seg, segoffs.0);
		let rendered = self.backend.get_rendered_span(ea);
		(segoffs, rendered)
	}

	pub fn span_changed(&self, row: SpanIndex) {
		// if the row is currently cached, evict it.
		self.evict_row(row);
		// this will trigger `row_data` to be called which will pull it back in.
		self.notify.row_changed(row.0);
	}

	pub fn span_added(&self, row: SpanIndex, new_num_spans: usize) {
		// update the cached spanmap length
		self.spanmap_len.set(new_num_spans);

		// and let everyone else know.
		self.notify.row_added(row.0, 1);
	}

	pub fn span_removed(&self, row: SpanIndex, new_num_spans: usize) {
		// if the row is currently cached, evict it.
		self.evict_row(row);
		// update the cached spanmap length
		self.spanmap_len.set(new_num_spans);
		// and let everyone else know.
		self.notify.row_removed(row.0, 1);
	}
}

impl Model for CodeViewModel {
	type Data = CodeViewData;

	fn row_count(&self) -> usize {
		self.spanmap_len.get()
	}

	fn row_data(&self, row: usize) -> Option<Self::Data> {
		if row >= self.row_count() {
			// docs say "This function should ***normally*** be called with row < row_count"
			// so I'm guessing there are cases where it might not be?
			return None;
		}

		let (segoffs, text) = self.render_nth_span(SpanIndex(row));
		Some(CodeViewData {
			text: format!("[{}]\n{}", row, text).into(),
			seg: 0,
			offs: segoffs.into(),
		})
	}

	fn set_row_data(&self, row: usize, _data: Self::Data) {
		// ignoring _data here because the only time data would be passed in is if the UI changes
		// the model's data fields, which... makes no sense in this case. this model just reflects
		// the actual underlying data.

		self.span_changed(SpanIndex(row));
	}

	fn model_tracker(&self) -> &dyn ModelTracker {
		&self.notify
	}
}