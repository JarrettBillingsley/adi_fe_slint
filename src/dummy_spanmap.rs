
use std::collections::{ BTreeMap, btree_map::Iter as BTreeIter };

// ------------------------------------------------------------------------------------------------
// SpanIndex, SegOffset (to keep myself sane)
// ------------------------------------------------------------------------------------------------

/// 0-based index of a span in a [`SpanMap`]. exists to make sure I don't fuck up
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SpanIndex(pub usize);

impl SpanIndex {
	pub fn is_within_delta_inclusive(&self, other: SpanIndex, delta: usize) -> bool {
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
pub struct SegOffset(pub usize);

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

impl core::ops::Add<usize> for SegOffset {
	type Output = Self;
	#[inline] fn add(self, other: usize) -> Self {
		SegOffset(self.0 + other)
	}
}

impl core::ops::Sub<SegOffset> for SegOffset {
	type Output = Self;
	#[inline] fn sub(self, other: SegOffset) -> Self {
		SegOffset(self.0 - other.0)
	}
}

// ------------------------------------------------------------------------------------------------
// (fake) SpanMap
// ------------------------------------------------------------------------------------------------

/// Dummy SpanMap, to be replaced by real one eventually
pub struct SpanMap {
	// seg:   u16,
	spans: BTreeMap<SegOffset, String>,
	end:   usize,
}

impl SpanMap {
	pub fn new_dummy() -> Self {
		SpanMap {
			// seg: 0,
			spans: crate::test_data::TEST_DATA
				.iter()
				.map(|&(offs, text)| (SegOffset(offs), String::from(text)))
				.collect(),
			end: 0x10000,
		}
	}

	/// get the index of the given segment offset
	pub fn offset_to_idx(&self, req_offs: SegOffset) -> SpanIndex {
		let mut iter = self.spans.iter();
		// TODO: in the real SpanMap, it'd just be .unwrap()
		SpanIndex(iter.position(|(span_offs, _)| *span_offs == req_offs).unwrap_or(0))
	}

	pub fn len(&self) -> usize {
		self.spans.len()
	}

	pub fn span_at(&self, offs: SegOffset) -> &str {
		self.spans.get(&offs).unwrap()
	}

	pub fn testing_change_code(&mut self, offs: SegOffset) -> SpanIndex {
		self.spans.get_mut(&offs).unwrap().push_str("\nhi");
		self.offset_to_idx(offs)
	}

	pub fn testing_delete_code(&mut self, offs: SegOffset) -> SpanIndex {
		let ret = self.offset_to_idx(offs);
		self.spans.remove(&offs);
		ret
	}

	// returns (old_idx, new_offs, new_idx)
	pub fn testing_split_code(&mut self, old_offs: SegOffset)
	-> Option<(SpanIndex, SegOffset, SpanIndex)> {
		let mut rest = self.spans.range(old_offs ..);
		let (_, old_code) = rest.next().unwrap();

		// get the offset of the span after this one, or the end of the segment if there isn't one
		let next_offs = match rest.next() {
			Some((offs, _)) => *offs,
			None            => SegOffset(self.end),
		};

		// if the difference between this span's offset and the next span's offset is at least 2,
		// and there are at least 2 lines in this span, we can split it.
		let offs_delta = next_offs - old_offs;
		if offs_delta.0 >= 2 {
			let num_lines = old_code.lines().count();

			if num_lines >= 2 {
				// eyyyyyyy splitting time
				let old_num_lines = num_lines / 2;

				let old_size = offs_delta.0 / 2;
				let new_offs = old_offs + old_size;

				// I don't care if this is efficient.
				let mut lines_iter = old_code.lines();
				let old_code = (&mut lines_iter).take(old_num_lines).collect::<Vec<_>>().join("\n");
				let new_code = lines_iter.collect::<Vec<_>>().join("\n");

				*self.spans.get_mut(&old_offs).unwrap() = old_code;
				self.spans.insert(new_offs, new_code);

				return Some((self.offset_to_idx(old_offs), new_offs, self.offset_to_idx(new_offs)));
			}
		}

		None
	}

	// pub fn iter(&self) -> BTreeIter<'_, SegOffset, String> {
	// 	self.spans.iter()
	// }

	/// takes a start and end index. returns an iterator whose first item is the `start_idx`th item
	/// in the spanmap and whose last item is the `end_idx-1`th item
	///
	/// WARNING: O(n) operation
	pub fn bracket(&self, start_idx: usize, end_idx: usize) -> BTreeIter<'_, SegOffset, String> {
		let mut ret = self.spans.iter();

		for _ in 0 .. start_idx {
			// .unwrap() okay because row_data() ensures the row < spans.len(), and start_idx
			// is derived from that
			ret.next().unwrap();
		}

		for _ in 0 .. (self.spans.len() - end_idx) {
			// again saaaaaafe
			ret.next_back().unwrap();
		}

		ret
	}
}