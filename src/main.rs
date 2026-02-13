
use std::collections::{ BTreeMap, btree_map::Iter as BTreeIter };

use simplelog::*;
use log::*;

use slint::{ ModelRc, VecModel, Model, ModelTracker };

slint::include_modules!();

mod test_data;
use test_data::TEST_DATA;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	setup_logging(LevelFilter::Trace)?;

	let window = AdiFE::new().unwrap();
	window.global::<Host>().set_namelist_model(ModelRc::new(VecModel::from(generate_test_names())));

	let sm = SpanMap::new_dummy();
	window.global::<Host>().set_codeview_model(
		ModelRc::new(CodeViewModel::new(unsafe { make_static(&sm) })));

	window.global::<Host>().on_offset_to_idx(move |offset| {
		let idx = sm.offset_to_idx(offset.into());
		debug!("offset-to-idx: EA 0:{:04X} => {}", offset, idx.0);
		idx.into()
	});

	window.run()?;
	Ok(())
}

fn setup_logging(max_level: LevelFilter) -> Result<(), SetLoggerError> {
	let log_config = ConfigBuilder::new()
		.set_level_color(Level::Info, Some(simplelog::Color::Green))
		.set_level_color(Level::Debug, Some(simplelog::Color::Cyan))
		.set_level_color(Level::Trace, Some(simplelog::Color::White))
		.set_time_level(LevelFilter::Off)
		.set_thread_level(LevelFilter::Off)
		.set_target_level(LevelFilter::Off)
		// .set_location_level(LevelFilter::Error)
		.set_location_level(LevelFilter::Off)
		.set_level_padding(LevelPadding::Right)
		.build();
	TermLogger::init(max_level, log_config, TerminalMode::Mixed, ColorChoice::Always)
}

unsafe fn make_static<'a, T: ?Sized>(t: &'a T) -> &'static T {
	unsafe { core::mem::transmute(t) }
}

fn generate_test_names() -> Vec<NameListData> {
	TEST_DATA.iter().map(|&(offs, _)| {
		NameListData {
			name: format!("PRG0_loc_{:04X}", offs).into(),
			seg:  0,
			// I doubt any offset is ever gonna be > i32::MAX buuuuut...
			offs: SegOffset(offs).into()
		}
	}).collect()
}

// ------------------------------------------------------------------------------------------------
// SpanIndex, SegOffset (to keep myself sane)
// ------------------------------------------------------------------------------------------------

/// 0-based index of a span in a [`SpanMap`]. exists to make sure I don't fuck up
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct SpanIndex(usize);

impl SpanIndex {
	fn is_within_delta_inclusive(&self, other: SpanIndex, delta: usize) -> bool {
		if      self.0 == other.0 { true }
		else if self.0  < other.0 { other.0 <= self.0 + delta }
		else                      { self.0 <= other.0 + delta }
	}
}

impl From<SpanIndex> for i32 {
	fn from(value: SpanIndex) -> Self {
		TryInto::<u32>::try_into(value.0).unwrap().try_into().unwrap()
	}
}

impl core::ops::Sub<SpanIndex> for SpanIndex {
	type Output = Self;
	#[inline] fn sub(self, other: SpanIndex) -> Self {
		SpanIndex(self.0 - other.0)
	}
}

/// 0-based index of an offset into a [`Segment`]. exists to make sure I don't fuck up
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct SegOffset(usize);

impl From<i32> for SegOffset {
	fn from(value: i32) -> Self {
		Self(TryInto::<usize>::try_into(value).unwrap())
	}
}

impl From<SegOffset> for i32 {
	fn from(value: SegOffset) -> Self {
		TryInto::<u32>::try_into(value.0).unwrap().try_into().unwrap()
	}
}

// ------------------------------------------------------------------------------------------------
// (fake) SpanMap
// ------------------------------------------------------------------------------------------------

/// Dummy SpanMap, to be replaced by real one eventually
struct SpanMap {
	// seg:   u16,
	spans: BTreeMap<SegOffset, String>,
	// end:   usize,
}

impl SpanMap {
	fn new_dummy() -> Self {
		SpanMap {
			// seg: 0,
			spans: TEST_DATA
				.iter()
				.map(|&(offs, text)| (SegOffset(offs), String::from(text)))
				.collect(),
			// end: 0x10000,
		}
	}

	/// get the index of the given segment offset
	fn offset_to_idx(&self, req_offs: SegOffset) -> SpanIndex {
		let mut iter = self.spans.iter();
		// TODO: in the real SpanMap, it'd just be .unwrap()
		SpanIndex(iter.position(|(span_offs, _)| *span_offs == req_offs).unwrap_or(0))
	}

	fn len(&self) -> usize {
		self.spans.len()
	}

	fn span_at(&self, offs: usize) -> &str {
		self.spans.get(&SegOffset(offs)).unwrap()
	}

	fn iter(&self) -> BTreeIter<'_, SegOffset, String> {
		self.spans.iter()
	}
}

// ------------------------------------------------------------------------------------------------
// CodeViewModel
// ------------------------------------------------------------------------------------------------

// TODO: this a good value??
/// how many rows can be cached at a time
const CACHE_CAPACITY: usize = 100;

/// when a row is requested, how many items before/after that row will be prefetched
const CACHE_PREFETCH_DISTANCE: usize = 15;

use std::collections::{ HashMap };
use std::cell::{ RefCell };

struct CodeViewModel<'s> {
	spanmap: &'s SpanMap,

	/// cache maps from [`SpanIndex`] to [`SegOffset`].
	cache: RefCell<HashMap<SpanIndex, SegOffset>>,
}

impl<'s> CodeViewModel<'s> {
	fn new(spanmap: &'s SpanMap) -> Self {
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