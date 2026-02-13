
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
		let idx = sm.offset_to_idx(TryInto::<usize>::try_into(offset).unwrap());
		println!("offset-to-idx: EA 0:{:04X} => {}", offset, idx);
		TryInto::<u32>::try_into(idx).unwrap().try_into().unwrap()
	});

	window.run().unwrap();
}

unsafe fn make_static<'a, T: ?Sized>(t: &'a T) -> &'static T {
	unsafe { core::mem::transmute(t) }
}

fn generate_test_names() -> Vec<NameListData> {
	let mut names: Vec<NameListData> = vec![];

	names.extend(TEST_DATA.iter().map(|(offs, _)| {
		NameListData {
			name: format!("PRG0_loc_{:04X}", offs).into(),
			seg:  0,
			// I doubt any offset is ever gonna be > i32::MAX buuuuut...
			offs: TryInto::<u32>::try_into(*offs).unwrap().try_into().unwrap(),
		}
	}));

	names.extend((0 .. 1000).map(|n| {
		NameListData {
			name: format!("loc_{:04X}", n * 4).into(),
			seg:  0,
			offs: n * 4,
		}
	}));

	names
}

struct SpanMap {
	// seg:   u16,
	spans: BTreeMap<usize, &'static str>,
	// end:   usize,
}

impl SpanMap {
	fn new_dummy() -> Self {
		SpanMap {
			// seg: 0,
			spans: TEST_DATA.iter().copied().collect(),
			// end: 0x10000,
		}
	}

	/// get the index of the given segment offset
	fn offset_to_idx(&self, offs: usize) -> usize {
		let mut iter = self.spans.iter();
		// TODO: in the real SpanMap, it'd just be .unwrap()
		iter.position(|(myoffs, _)| *myoffs == offs).unwrap_or(0)
	}
}

const CACHE_DISTANCE: usize = 15;
const CACHE_LEN: usize = 2 * CACHE_DISTANCE;

use std::cell::{ Cell, RefCell };
// use std::ops::{ Bound, RangeBounds };

struct SpanMapModel<'s> {
	spanmap:   &'s SpanMap,
	cache_ea:  Cell<(usize, usize)>, // the offset, not the ea, but I'm just keeping it straight
	cache_idx: Cell<(usize, usize)>,
	cache:     RefCell<Vec<usize>>,  // maps from index to EA; item i is cache_idx.0 + i
}

impl<'s> SpanMapModel<'s> {
	fn new(spanmap: &'s SpanMap) -> Self {
		Self {
			spanmap,
			cache_ea:  Cell::new((0, 0)),
			cache_idx: Cell::new((0, 0)),
			cache:     RefCell::new(vec![0; CACHE_LEN]),
		}
	}

	fn ensure_cached(&self, idx: usize) {
		let (start_idx, end_idx) = self.cache_idx.get();

		if idx >= start_idx && idx < end_idx {
			// yay!
			println!("cache hit! {} in [{} .. {})", idx, start_idx, end_idx);
			return;
		}

		// TODO: I think it should be possible to save some work if idx is just out-of-bounds,
		// rather than rebuilding the entire cache

		println!("cache miss!");
		// cache is empty; gotta refill
		let new_start_idx = idx.saturating_sub(CACHE_DISTANCE);
		let new_end_idx   = self.spanmap.spans.len().min(idx + CACHE_DISTANCE);

		println!("  caching indexes [{} .. {})", new_start_idx, new_end_idx);

		// get an iterator that brackets the items [new_start_idx, new_end_idx)
		let mut iter = self.bracket(new_start_idx, new_end_idx);

		// now we need to find the EAs and put them in the cache
		let num_spans = iter.len();
		assert!(num_spans > 0);
		assert!(num_spans <= CACHE_LEN);

		let mut cache = self.cache.borrow_mut();

		for i in 0 .. num_spans {
			cache[i] = *iter.next().unwrap().0;
		}

		// and finally update our cached ranges
		let new_start_ea = cache[0];
		let new_end_ea = cache[num_spans - 1];

		println!("  cached EAs [{:04X} .. {:04X}]", new_start_ea, new_end_ea);

		self.cache_idx.set((new_start_idx, new_end_idx));
		self.cache_ea.set((new_start_ea, new_end_ea));
	}

	// takes the new start and end index. returns an iterator whose first item is the start_idx'th
	// item in the spanmap and whose last item is the `end_idx-1`th item
	//
	// WARNING: O(n) operation
	fn bracket(&self, start_idx: usize, end_idx: usize) -> BTreeIter<'_, usize, &'static str> {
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

	fn get_nth_span(&self, n: usize) -> (usize, &'static str) {
		self.ensure_cached(n);
		let (start_idx, end_idx) = self.cache_idx.get();
		let cache = self.cache.borrow();

		assert!(n >= start_idx);
		assert!(n < end_idx);
		let ea = cache[n - start_idx];
		(ea, self.spanmap.spans.get(&ea).unwrap())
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

		let (ea, text) = self.get_nth_span(row);
		Some(CodeViewData {
			text: format!("[{}] loc_{:04X}:\n{}", row, ea, text).into(),
			seg: 0,
			offs: TryInto::<u32>::try_into(ea).unwrap().try_into().unwrap(),
		})
	}

	fn model_tracker(&self) -> &dyn ModelTracker {
		// TODO
		&()
	}
}