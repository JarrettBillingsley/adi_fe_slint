// #![allow(unused)]
// #![allow(dead_code)]

use std::collections::{ BTreeMap, btree_map::Iter as BTreeIter };
use slint::{ ModelRc, VecModel, Model, ModelTracker };

slint::include_modules!();

fn main() {
    let window = AdiFE::new().unwrap();
    window.set_namelist_model(ModelRc::new(VecModel::from(generate_test_names())));

    let sm = SpanMap::new_dummy();
    let rsm: &SpanMap = unsafe { make_static(&sm) }; // oh shut up
    let smm: SpanMapModel = SpanMapModel::new(rsm);
    let mrc: ModelRc<CodeBlockData> = ModelRc::new(smm);
    window.set_codelisting_model(mrc);

    window.on_offset_to_idx(move |offset| {
        let idx = sm.offset_to_idx(TryInto::<usize>::try_into(offset).unwrap());
        println!("offset-to-idx: EA 0:{:04X} => {}", offset, idx);
        TryInto::<u32>::try_into(idx).unwrap().try_into().unwrap()
    });

    window.run().unwrap();
}

unsafe fn make_static<'a, T: ?Sized>(t: &'a T) -> &'static T {
    core::mem::transmute(t)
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
    end:   usize,
}

impl SpanMap {
    fn new_dummy() -> Self {
        SpanMap {
            // seg: 0,
            spans: TEST_DATA.iter().copied().collect(),
            end: 0x10000,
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
    type Data = CodeBlockData;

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
        Some(CodeBlockData {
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

const TEST_DATA: &[(usize, &str)] = &[
    (0x82A9, "    li  a, 0
    st  a, [RAM_loc_00FF]
    set i
    clr d
    li  x, 0xFF
    mov s, x
    li  a, 0
    st  a, [PPU_CTRL_REG1]
    st  a, [PPU_CTRL_REG2]"),

    (0x82BA, "    ld  a, [PPU_STATUS]
    bpl PRG0_loc_82BA"),

    (0x82BF, "    ld  a, [PPU_STATUS]
    bpl PRG0_loc_82BF"),

    (0x82C4, "    li  a, 0
    li  x, 0x17"),

    (0x82C8, "    st  a, [SND_PULSE1_CTRL1 + x]
    dec x
    bpl PRG0_loc_82C8"),

    (0x82CE, "    li  x, 0xC0
    st  x, [SND_DMC_CTRL]
    li  x, 0x80
    st  x, [JOYPAD_PORT2]
    li  x, 15
    st  x, [SND_MASTER_CTRL]
    li  a, 0
    mov x, a"),

    (0x82E0, "    cmp x, 0xFD
    bcs PRG0_loc_82E6"),

    (0x82E4, "    st  a, [RAM_loc_0000 + x]"),

    (0x82E6, "    st  a, [RAM_loc_0100 + x]
    st  a, [RAM_loc_0200 + x]
    st  a, [RAM_loc_0300 + x]
    st  a, [RAM_loc_0400 + x]
    st  a, [RAM_loc_0500 + x]
    st  a, [RAM_loc_0600 + x]
    st  a, [RAM_loc_0700 + x]
    inc x
    bne PRG0_loc_82E0"),

    (0x82FE, "    li  a, 0x80
    st  a, [RAM_loc_0014]
    li  a, 0x28
    cmp a, [RAM_loc_00FD]
    bne PRG0_loc_830A"),

    (0x8308, "    st  a, [RAM_loc_00FF]"),

    (0x830A, "    li  a, 3
    st  a, [RAM_loc_000E]
    st  a, [RAM_loc_000F]
    jmp PRG0_loc_E4B4"),

    (0x86EE, "    st  x, [RAM_loc_0023]
    st  y, [RAM_loc_0024]
    ld  a, [RAM_loc_000A]
    or  a, 0x18
    st  a, [RAM_loc_000A]
    li  a, 0
    st  a, [RAM_loc_000B]
    st  a, [RAM_loc_000C]
    ld  a, [PPU_STATUS]
    li  a, 0x90
    bne PRG0_loc_871A"),

    (0x8705, "    inc [RAM_loc_000B]
    ld  a, [RAM_loc_000B]
    and a, 1
    bne PRG0_loc_870F"),

    (0x870D, "    inc [RAM_loc_000C]"),

    (0x870F, "    rts"),

    (0x8710, "    jsr PRG0_loc_8705"),

    (0x8713, "    ld  a, [PPU_STATUS]
    ld  a, [RAM_loc_0009]
    or  a, 0x80"),

    (0x871A, "    st  a, [RAM_loc_0009]
    st  a, [PPU_CTRL_REG1]"),

    (0x871F, "    jsr PRG0_loc_8728"),

    (0x8722, "    jsr PRG0_loc_8743"),

    (0x8725, "    jmp PRG0_loc_871F"),

    (0xE4B4, "    li  x, 12
    li  y, 6
    jsr PRG0_loc_FFCB"),

    (0xE4BB, "    li  x, 0xC6
    li  y, 0xE4
    jmp PRG0_loc_86EE"),

    (0xE57A, "    ld  a, [RAM_loc_0009]
    or  a, 0x80
    st  a, [PPU_CTRL_REG1]
    and a, 0x7F
    st  a, [RAM_loc_0009]
    li  x, 0x1B
    li  y, 3
    jsr PRG0_loc_FFCB"),

    (0xE58C, "    jmp PRG0_loc_8710"),

    (0xFE75, "    st  a, [RAM_loc_002E]
    st  x, [PPU_CTRL_REG2]
    st  x, [PPU_SPR_ADDR]
    li  a, 2
    st  a, [SPR_DMA]
    ld  a, [RAM_loc_0009]
    bpl PRG0_loc_FE93"),

    (0xFE86, "    and a, 0x7F
    st  a, [PPU_CTRL_REG1]
    ld  a, [PPU_STATUS]
    dec x
    mov s, x
    jmp [RAM_loc_0023]"),

    (0xFE93, "    st  y, [RAM_loc_0077]
    ld  y, [RAM_loc_0010]
    bmi PRG0_loc_FEB3"),

    (0xFE99, "    and a, 0x7F
    st  a, [PPU_CTRL_REG1]
    ld  a, [PPU_STATUS]
    li  x, 0xC5
    jsr PRG0_loc_FF65"),

    (0xFEA6, "    jsr PRG0_loc_85B5"),

    (0xFEA9, "    ld  a, [RAM_loc_0009]
    or  a, 0x80
    st  a, [PPU_CTRL_REG1]
    jmp PRG0_loc_FFA6"),

    (0xFEB3, "    cmp y, 0xFE
    beq PRG0_loc_FED0"),

    (0xFEB7, "    ld  a, [PPU_STATUS]
    ld  a, [RAM_loc_0087]
    st  a, [PPU_SCROLL_REG]
    li  a, 0
    jsr PRG0_loc_E54D"),

    (0xFEC4, "    ld  a, [RAM_loc_0040]
    bpl PRG0_loc_FECD"),

    (0xFEC8, "    pul a
    pul a
    jmp PRG0_loc_E57A"),

    (0xFECD, "    jmp PRG0_loc_FEA9"),

    (0xFED0, "    jsr PRG0_loc_E555"),

    (0xFED3, "    li  a, 0
    st  a, [RAM_loc_0040]
    jmp PRG0_loc_FFA6"),

    (0xFF98, "    st  x, [RAM_loc_0076]
    st  a, [RAM_loc_0075]
    li  a, 0
    li  x, 0
    st  x, [PRG0_loc_FFB3]
    jmp PRG0_loc_FE75"),

    (0xFFA6, "    ld  x, [RAM_loc_0076]
    ld  a, [RAM_loc_002E]
    mov y, a
    st  a, [PRG0_loc_FFB3 + y]
    ld  y, [RAM_loc_0077]
    ld  a, [RAM_loc_0075]
    rti"),

    (0xFFCB, "    li  a, 0
    or  a, 0
    st  a, [RAM_loc_002D]
    ld  a, [RAM_loc_0013]
    psh a
    st  x, [RAM_loc_0013]
    ld  a, [PRG0_loc_FFB3 + y]
    st  a, [PRG0_loc_FFB3 + y]
    jsr PRG0_loc_8000"),

    (0xFFDF, "    ld  y, [RAM_loc_002D]
    pul a
    st  a, [RAM_loc_0013]
    ld  a, [PRG0_loc_FFB3 + y]
    st  a, [PRG0_loc_FFB3 + y]
    rts"),

    (0xFFEB, "    dec x
    bne PRG0_loc_FFEB"),

    (0xFFEE, "    dec y
    bne PRG0_loc_FFEB"),

    (0xFFF1, "    rts"),

    (0xFFF2, "    li  a, 0
    st  a, [PRG0_loc_FFB3]
    jmp PRG0_loc_82A9"),
];