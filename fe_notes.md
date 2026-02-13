
---

## CodeView model caching scheme

Currently it caches a number of blocks around the requested SpanIndex, and they all have to be contiguous, This is mostly fine for scrolling up and down (except for the fact that I don't handle incremental updates i.e. remove the last n and insert n new ones at start), but I can imagine ni practice having to bounce around a lot (go to a label, then hit back, etc.) which would invalidate the cache constantly.

What if instead, it just keeps a set of (SpanIndex => SegOffset) where each one can be evicted individually?

On a cache miss we can efficiently prefetch items around the miss row, like we do now, but it doesn't have to evict *everything* from the cache

This also handles scrolling since anything around the new scrolled-to row will either already be in the cache or get brought in.

And when the underlying spanmap changes, we evict anything whose SegOffset is >= the location of the change, and call `row_changed` to indicate they were changed.

Eviction policy?

- LRU is good when misses are costly. but it's not *that* costly to do this translation... we're just trying to avoid keeping a gigantic mapping vec where half of it needs to be rewritten on every change to the spanmap
- random replacement comes within 10% of LRU, BUUUUUUT
	- the things within a certain delta of the last-requested row should NOT be evicted

---

## Slint ListView jump-to-item implementation/PR

- `slint::internal::core::model::Repeater::ensure_updated_listview`
	- right now it tries to *figure out* the new virtual offset (index) and its Y position relative to the top of the view from the scroll value
	- but since that's the case, what would stop us from just... passing that in?
		- pass in (i, 0) to put it at the top
		- pass in (i, height / 2) to put it in the middle)
	- or maybe not pass it into the function, but have a field that's like "hey you should really seek to this"
		- and setting that field forces `ensure_updated_listview` to get called
		- hmmmmmmm

---

PROBLEM: currently the coupling between UI and SpanMap is too tight.
this "works" for a read-only SpanMap, but in reality SpanMap is going to be read-write.

in a real app, you'll have:

	model = SpanMapModel::new(&prog.spanmap); // ok...
	main loop {
		prog.do_shit_that_changes_spanmap(); // oh shit!!!
		update_ui_in_response();
	}

since the model holds an immutable reference to the program's SpanMap, you can't do anything
that changes it as long as the model exists! it also makes it impossible to be multithreaded

so the model needs to be decoupled - and I think channels could work here.

we'll have two parts to the app:

- the frontend (UI) which runs on the **main thread** cause slint wants that
- the backend (has a Program, etc.) which runs on a **second thread**

they will only be connected to each other through channels, no refs or ownership.

- the backend can have:
	- an output channel to notify of span changes
		- when spans are split/coalesced
		- when they change type
	- an input channel to receive (index range, response channel)
		- and it responds on the response channel with Vec<EA>
- then the CodeListing model in the frontend can have
	- an output channel to send (index range, own response channel)
		- so it can query the SpanMap indirectly
	- an input channel to receive changes
		- from the SpanMap
		- and from other things! like, changing the name of a label would force a rebuild of one
		  or more items in the code listing view

- events the backend could send:
	- spanmap changed
		- span created
		- spans merged
		- span type changed
	- name added/changed/removed
	- ref added/removed
	- memory map changed?
		- rn the mem config doesn't really change but...
	- function added/removed
	- analysis pass started/ended
	- auto-analysis started/ended

- query channels the backend could provide
	- EA <-> VA <-> SpanMap index translation
		- probably ranges at a time
	- EA <-> VA <-> Name translation
	- span rendering (to structured text, for code listing display)
	- type shit

---

## Slint

- `ListView` is very fast *for certain children*
	- e.g. if you fill it with `Button` then it's super fast
- **BUT** anything custom makes it dead slow
	- it seems like there is native-code magic to make `ListView` work and it's special-cased for *some* widgets but not all (probably for those with native implementations)
	- maybe????????????????? idk
- **WELL** I tested it with some real data with 2703 custom items and it still worked fine

---

## Custom listing view idea

Basically it seems like every toolkit which has a "virtual list" or equivalent wants the underlying data to fit into a nice neat mold of basically "an array"

But what I have doesn't fit that mold.

Also it feels silly to have to maintain this auxiliary model on top of the spanmap just to make the UI happy when the spanmap *is already there* and *already has all the info needed*

So:

- if you know the EA of one span, you can quickly (amortized O(1)) get the adjacent spans
- the listing view is unlikely to have very many spans visible at a time (n < 100) and they are a contiguous range
- as you scroll, you are only going to be going to adjacent spans
- `BTreeMap` supports all of this natively with the `.range()` method and its returned iterator
- if you jump to a new location, you can again use the above to get the adjacent spans to re-layout the listing view
- if you scroll past the end, the iterator's `.next()` or `.next_back()` gives `None`

basic idea for "go to EA":

1. get a range of just that EA
2. generate the widget for that, and put it in view (either aligned to top or middle or something)
	- current top = that position
	- current bottom = bottom of that widget
3. while current top is > view top,
	1. get previous span
	2. generate its widget and lay it out above
	3. current top -= widget height
	- *also it'd be possible to "overshoot" to give a "safe zone" above the view so scrolling upwards has some time to generate new widgets*
4. while current bottom < view bottom, *same as above*
5. **remember range of EAs of first and last widgets**

when scrolling up:

1. check if the topmost widget's top is below the "safe zone" boundary. if not, do nothing
2. loop getting previous spans until top is above safe zone boundary or we hit top end
3. remove as bottom widgets as needed until only one's bottom is below safe zone

same thing when scrolling down

**then the one additional complication is when the span map changes...** or really *any* change to the program can cause this. a change to any span, *in-view or not* can cause one or more visible spans to need to be rebuilt, which might cause the entire view to be re-laid-out

so: re-get the range of visible widgets from the span map. **if that range changed,** relayout

*though it gets really tricky to know where to keep the scroll* so that when you change something, the view doesn't jump around. ideally, whatever is at the top line *stays in place* if possible.

---

## Floem

mmmmmmehhhhhhhhhhhhhhhhhhh

---

## Xilem

- `VirtualScroll` needs indexes to be **dense** and **in the same order as the items**
	- segment span map is "dense" in the sense of "no gaps" but...
		- spans do not have indexes
		- spanmap can be *iterated* in amortized linear time, but not *indexed* randomly
	- spans have have a **start ea** which is in the same order as the items and can be queried in logarithmic time
		- but they are not **dense**
	- **nonstarter idea: using BBId/DataId**
		- these are neither dense nor in the same order as the EAs
		- it *also* doesn't handle unknown spans
		- so no.
	- **first idea: dummy items**
		- the `virtual_item` function either returns a real widget for a start EA, or a **zero-height dummy item** for any other EA
		- pros and cons:
			- *pro:* straightforward, no additional work needed to come up with an index mapping
			- *pro:* `VirtualScroll` seems to be okay with it, no breakage
			- **con:** `VirtualScroll` becomes *noticeably* choppy at high scrolling speeds in a way that doesn't happen if all items are nonzero height
	- **second idea: index mapping**
		- produce a `Vec<EA>` of all span start addresses. then it's just a matter of indexing that array, ezpz
		- pros and cons:
			- *pro:* no more zero-height items, scrolling (should be) smooth
			- **con:** would work fine *if the listing never changed,* but **every time the spanmap changes:**
				- you have to rebuild the entire index, which *is* amortized linear time *but* I could see worst-case `n` in the tens of thousands which........... eugh
				- this also changes **the valid range** of the `VirtualScroll` items whichhhhh it seems like the underlying masonry `VirtualScroll` lets you set but
				- as well as **the indexes of potentially every item**
				- so how would you ensure that the scroll position stays the same???
					- you'd have to like. find the EA and scroll offset of the top thing in the `VirtualScroll` (it keeps track of this, but it's not public)
					- then renumber everything
					- then force the `VirtualScroll` to restore that position
						- but what if that's the one that got changed?? aaaaaaaaaaa
	- **third idea: one widget per EA**
		- original idea is to have variable-height blocks, one per span
		- but if we have one widget per EA... that kinda solves everything right?
		- **wellllllllll**
			- some EAs have multiple lines of stuff associated with them (multiple xrefs, comments, labels, etc.) which isn't really a *problem* but
			- `BasicBlock::instruction_at_ea` is linear time
				- would need some kind of intermediate index to speed that up
			- data items might be displayed as *multiple EAs on one line* like `array: 1, 2, 3, 4`
				- and now you're back to maybe putting zero-height dummy items in the list...
				**WAIT SHIT NO** each instruction can be multiple bytes too, fuck.

so we need a dense, ordered index, and that's what the EA is, but we can't do one item per EA because often multiple EAs can be on one line.

we can use a `Vec<EA>` and have the item numbers just be indexes into it, which is dead simple... but only as long as the span map never changes. once it does, we need to:

- remember what the currently-visible EA is
- rebuild that list (n ~ 50,000)
- find that EA in the list (uH, could find it while building)
- change the valid range of the `VirtualScroll`
- *often,* change the current index of the `VirtualScroll`

and we need to do that on *every* change to the span map. hm.

maybe the coupling is too tight?

what if there is an abstract listing generated behind the scenes, and the view just sees chunks of it? maybe not even necessarily tied to specific addresses?

like let's say the abstract listing is 30,000 lines long. we chunk it up into groups of 10 lines, for 3000 total virtual items.

well... does that really solve anything? you still have the problem that changing something in the middle of the span map is gonna change *everything* after it.

...

so, the "index" used by `VirtualScroll` is *signed* and I realized it doesn't really *need* to correspond to an actual "index into a data structure."

what if I just used the index as a sort of "delta from the initial set of viewable blocks"?

as you scroll down, the index increases, and it's easy/fast to find the "next" block after the previous one. it's fast to iterate over items in the spanmap. as you scroll up, the index decreases (even becoming negative), and you find the previous blocks.

if you seek to a new location, *or if you change the spanmap,* the "currently viewed blocks" can be rebuilt and the **fake index is reset to 0.**

**PROBLEM:** how do you stop the scroll? `VirtualScroll` has the concept of a range of valid indexes, though there is an "endless" variant. It stops scrolling when you hit the end of the range. But if the range is fake... how do you know when to stop?

```
0 =>  1 [1, 2, 3, 4]
1 =>  5 [5, 6]
2 =>  7 [7, 8, 9, 10, 11, 12]
3 => 13 [13]
4 => 14 [14]
5 => 15 [15, 16, 17, 18]
6 => 19 [19, 20, 21, 22, 23, 24, 25]
7 => 26 [26, 27]
8 => 28 [28, 29, 30]
```

---

## Notes from Druid futzing

so, I think you need a height heuristic on the items. *why? I can't remember... maybe to avoid a cyclic dependency between widget creation and layout?*

the heuristic has to be in the range [1 .. real_size] and can be calculated without having to lay them out.

contains:
	clip: ClipBox<T, List>,

"starting pos" is in the middle of the view, halfway down.
	(this is so when we seek to a location, it appears center-screen.)

when LifeCycle::Size happens, we can figure out what items need to be generated.
	from starting pos, get previous items, subtracting height heuristic, until:
		- top is <= 0: that's our first item
			- scroll is set to abs(top)
		- there are no more items and top > 0: current item is our first item
			- scroll is set to 0
	now, starting from first item, get next items, adding height heuristic, until:
		- bottom >= height: that's our last item
		- there are no more items and bottom < height: ok fine
	finally, we can generate the child widgets.

when we seek to a location, the above process happens as well. wipe all children and redo it.

when we scroll, it's a bit different:

```rust
self.clip.with_port(|port| {
	if it's a wheel event {
		if scrolling would go off top {
			if there's an item before the first one {
				// add a new child at the beginning
				// do.... something with the scroll???

				ctx.children_changed();
				ctx.request_paint();
				ctx.set_handled();
			}
		} else if scrolling would go off bottom {
			// ...similar...

			ctx.request_paint();
			ctx.set_handled();
		} else if port.pan_by(delta) {
			// check if top/bottom item is scrolled off and delete it if so?

			ctx.request_paint();
			ctx.set_handled();
		}
	}
});
```