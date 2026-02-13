
use std::collections::{ BTreeMap, btree_map::Iter as BTreeIter };
use slint::{ ModelRc, VecModel, Model, ModelTracker };

slint::include_modules!();

mod test_data;
use test_data::TEST_DATA;

fn main() {
	let window = AdiFE::new().unwrap();
	window.global::<Host>().set_namelist_model(ModelRc::new(VecModel::from(generate_test_names())));

	let sm = SpanMap::new_dummy();
	let rsm: &SpanMap = unsafe { make_static(&sm) }; // oh shut up
	let smm: SpanMapModel = SpanMapModel::new(rsm);
	let mrc: ModelRc<CodeViewData> = ModelRc::new(smm);
	window.global::<Host>().set_codeview_model(mrc);

	window.global::<Host>().on_offset_to_idx(move |offset| {
		let idx = sm.offset_to_idx(offset.into());
		println!("offset-to-idx: EA 0:{:04X} => {}", offset, idx.0);
		idx.into()
	});

	window.run().unwrap();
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

/// 0-based index of a span in a [`SpanMap`]. exists to make sure I don't fuck up
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct SpanIndex(usize);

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
}

// TODO: this a good value??
// /// how many rows can be cached at a time
// const CACHE_CAPACITY: usize = 100;

/// when a row is requested, how many items before/after that row will be prefetched
const CACHE_PREFETCH_DISTANCE: usize = 15;

/// size of the cache
const CACHE_LEN: usize = CACHE_PREFETCH_DISTANCE * 2;

// use std::collections::{ HashMap };
use std::cell::{ Cell, RefCell };

struct SpanMapModel<'s> {
	spanmap:    &'s SpanMap,

	/// range of cached segment offsets. when the underlying spanmap changes, we can use this to
	/// determine which items in the cache are invalid
	cache_offs: Cell<(SegOffset, SegOffset)>,

	/// range of cached span indexes (model rows). any requested row in this range is in the cache
	cache_idx:  Cell<(SpanIndex, SpanIndex)>,

	/// maps from span index/model row to segment offset; item i is cache_idx.0 + i
	cache:      RefCell<Vec<SegOffset>>,
}

impl<'s> SpanMapModel<'s> {
	fn new(spanmap: &'s SpanMap) -> Self {
		Self {
			spanmap,
			cache_offs: Cell::new((SegOffset(0), SegOffset(0))),
			cache_idx:  Cell::new((SpanIndex(0), SpanIndex(0))),
			cache:      RefCell::new(vec![SegOffset(0); CACHE_LEN]),
		}
	}

	fn ensure_cached(&self, idx: SpanIndex) {
		let (start_idx, end_idx) = self.cache_idx.get();

		if idx >= start_idx && idx < end_idx {
			// yay!
			println!("cache hit! {} in [{} .. {})", idx.0, start_idx.0, end_idx.0);
			return;
		}

		// TODO: I think it should be possible to save some work if idx is just out-of-bounds,
		// rather than rebuilding the entire cache

		println!("cache miss!");
		// cache is empty; gotta refill
		let new_start_idx = idx.0.saturating_sub(CACHE_PREFETCH_DISTANCE);
		let new_end_idx   = self.spanmap.spans.len().min(idx.0 + CACHE_PREFETCH_DISTANCE);

		println!("  caching indexes [{} .. {})", new_start_idx, new_end_idx);

		// get an iterator that brackets the items [new_start_idx, new_end_idx)
		let mut iter = self.bracket(new_start_idx, new_end_idx);

		// now we need to find the offsets and put them in the cache
		let num_spans = iter.len();
		assert!(num_spans > 0);
		assert!(num_spans <= CACHE_LEN);

		let mut cache = self.cache.borrow_mut();

		for i in 0 .. num_spans {
			cache[i] = *iter.next().unwrap().0;
		}

		// and finally update our cached ranges
		let new_start_offs = cache[0];
		let new_end_offs = cache[num_spans - 1];

		println!("  cached segoffsets [{:04X} .. {:04X}]", new_start_offs.0, new_end_offs.0);

		self.cache_idx.set((SpanIndex(new_start_idx), SpanIndex(new_end_idx)));
		self.cache_offs.set((new_start_offs, new_end_offs));
	}

	// takes the new start and end index. returns an iterator whose first item is the start_idx'th
	// item in the spanmap and whose last item is the `end_idx-1`th item
	//
	// WARNING: O(n) operation
	fn bracket(&self, start_idx: usize, end_idx: usize) -> BTreeIter<'_, SegOffset, String> {
		let mut ret = self.spanmap.spans.iter();

		for _ in 0 .. start_idx {
			// .unwrap() okay because row_data() ensures the row < spans.len(), and start_idx
			// is derived from that
			ret.next().unwrap();
		}

		for _ in 0 .. (self.spanmap.spans.len() - end_idx) {
			// again saaaaaafe
			ret.next_back().unwrap();
		}

		ret
	}

	fn get_nth_span(&self, n: SpanIndex) -> (SegOffset, &str) {
		self.ensure_cached(n);
		let (start_idx, end_idx) = self.cache_idx.get();
		let cache = self.cache.borrow();

		assert!(n >= start_idx);
		assert!(n < end_idx);
		let segoffs = cache[(n - start_idx).0];
		(segoffs, self.spanmap.spans.get(&segoffs).unwrap())
	}
}

impl<'s> Model for SpanMapModel<'s> {
	type Data = CodeViewData;

	fn row_count(&self) -> usize {
		self.spanmap.spans.len()
	}

	fn row_data(&self, row: usize) -> Option<Self::Data> {
		if row >= self.row_count() {
			// docs say "This function should ***normally*** be called with row < row_count"
			// so I'm guessing there are cases where it might not be?
			return None;
		}

		println!("row_data {}/{}", row, self.row_count());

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