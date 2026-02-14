#![allow(unused)]

use std::sync::mpsc::{ Sender, Receiver, channel, TryIter as ChanTryIter };
use std::thread::{ Builder as ThreadBuilder };

use log::*;
use oneshot::{ Sender as OneshotSender, channel as oneshot_channel };

use adi::{ EA, SegId };

use crate::dummy_spanmap::{ SpanMap, SpanIndex, SegOffset };
use crate::test_data::{ TEST_DATA };

// ------------------------------------------------------------------------------------------------
// BackendEvent
// ------------------------------------------------------------------------------------------------

/// Kinds of changes that occur on a segment's span map.
#[non_exhaustive]
#[derive(Debug, Copy, Clone)]
pub enum SegmentChangedEvent {
	/// This is a new span. `new_num_spans` is how many spans are in the span map now.
	Add { new_num_spans: usize },
	/// The span was deleted. `new_num_spans` is how many spans are in the span map now.
	Remove { new_num_spans: usize },
	/// An existing span was changed in some way.
	Change,
}

/// Kinds of events the backend can notify the frontend of.
#[non_exhaustive]
#[derive(Copy, Clone)]
pub enum BackendEvent {
	/// A segment's span map changed.
	SegmentChanged {
		// TODO: is this EA needed?
		/// The EA of the span which changed.
		ea: EA,
		/// The 0-based index of the span which changed.
		idx: SpanIndex,
		/// What kind of change it was.
		ev: SegmentChangedEvent,
	},

	/// Automatic analysis started (when `true`) or ended (when `false`). It won't respond to
	/// commands until the automatic analysis ends.
	AutoAnalysisStatus(bool),
}

// ------------------------------------------------------------------------------------------------
// BackendCommand
// ------------------------------------------------------------------------------------------------

// TODO: temporary
type RenderedSpan = String;

/// Things the frontend can tell the backend to do.
///
/// `Get___` commands will respond instantly.
///
/// Other commands may take a while, and may generate [`BackendEvent`]s.
#[non_exhaustive]
#[derive(Debug)]
pub enum BackendCommand {
	/// Get all names. Responds with a `Vec<(EA, String)>`.
	GetAllNames { tx: OneshotSender<Vec<(EA, String)>> },

	/// Gets the number of spans in `seg`. Responds with a `usize`.
	GetNumSpans { seg: SegId, tx: OneshotSender<usize> },

	/// Gets the EAs for a range of spans in `seg`, whose 0-based indexes are
	/// `[start_idx, end_idx)`. Responds with a `Vec<EA>`, one for each span.
	GetSpanRangeEAs { seg: SegId, start_idx: usize, end_idx: usize, tx: OneshotSender<Vec<EA>> },

	/// Given an EA, get the index of the span in that segment's span map.
	GetSpanIndexFromEA { ea: EA, tx: OneshotSender<SpanIndex> },

	/// Renders a span at the given EA into a form displayable in the UI.
	GetRenderedSpan { ea: EA, tx: OneshotSender<RenderedSpan> },

	/// FOR TESTING: fake an auto-analysis to test the thread blocking behavior
	TestingFakeAutoAnalysis,

	/// FOR TESTING: "change" some code to test the UI
	TestingChangeCode { ea: EA },

	/// FOR TESTING: split a piece of code (if possible) to test the UI
	TestingSplitCode { ea: EA },

	/// FOR TESTING: delete a piece of code (if possible) to test the UI
	TestingDeleteCode { ea: EA },
}

// ------------------------------------------------------------------------------------------------
// Backend
// ------------------------------------------------------------------------------------------------

pub struct Backend {
	event_rx:   Receiver<BackendEvent>,
	command_tx: Sender<BackendCommand>,
}

impl Backend {
	pub fn on_new_thread() -> Self {
		let (event_tx, event_rx) = channel();
		let (command_tx, command_rx) = channel();

		ThreadBuilder::new().name("backend thread".into()).spawn(move || {
			BackendThread { event_tx, command_rx }.main_loop();
		}).expect("failed to spawn backend thread!");

		Self { event_rx, command_tx }
	}

	pub fn get_all_names(&self) -> Vec<(EA, String)> {
		self.send_and_get(|tx| BackendCommand::GetAllNames { tx })
	}

	pub fn get_num_spans(&self, seg: SegId) -> usize {
		self.send_and_get(|tx| BackendCommand::GetNumSpans { seg, tx })
	}

	pub fn get_span_range_eas(&self, seg: SegId, start_idx: usize, end_idx: usize) -> Vec<EA> {
		self.send_and_get(|tx| BackendCommand::GetSpanRangeEAs { seg, start_idx, end_idx, tx })
	}

	pub fn get_span_index_from_ea(&self, ea: EA) -> SpanIndex {
		self.send_and_get(|tx| BackendCommand::GetSpanIndexFromEA { ea, tx })
	}

	pub fn get_rendered_span(&self, ea: EA) -> RenderedSpan {
		self.send_and_get(|tx| BackendCommand::GetRenderedSpan { ea, tx })
	}

	pub fn pending_events(&self) -> ChanTryIter<'_, BackendEvent> {
		self.event_rx.try_iter()
	}

	pub fn testing_fake_autoanalysis(&self) {
		self.send(BackendCommand::TestingFakeAutoAnalysis);
	}

	pub fn testing_change_code(&self, ea: EA) {
		self.send(BackendCommand::TestingChangeCode { ea });
	}

	pub fn testing_split_code(&self, ea: EA) {
		self.send(BackendCommand::TestingSplitCode { ea });
	}

	pub fn testing_delete_code(&self, ea: EA) {
		self.send(BackendCommand::TestingDeleteCode { ea });
	}

	fn send_and_get<Ret>(&self, f: impl FnOnce(OneshotSender<Ret>) -> BackendCommand) -> Ret {
		let (tx, rx) = oneshot_channel();
		self.send(f(tx));
		rx.recv().expect("backend crashed??")
	}

	fn send(&self, cmd: BackendCommand) {
		self.command_tx.send(cmd).expect("backend crashed??");
	}
}

// ------------------------------------------------------------------------------------------------
// BackendThread
// ------------------------------------------------------------------------------------------------

struct BackendThread {
	event_tx:   Sender<BackendEvent>,
	command_rx: Receiver<BackendCommand>,
}

impl BackendThread {
	fn main_loop(&self) {
		let mut spanmap = SpanMap::new_dummy();

		for command in self.command_rx.iter() {
			use BackendCommand::*;
			match command {
				GetAllNames { tx } => {
					trace!("GetAllNames");
					// TODO: temporary
					let response = TEST_DATA.iter().map(|&(offs, _)| {
						(EA::new(SegId(0), offs), format!("PRG0_loc_{:04X}", offs).into())
					}).collect();

					respond(tx, response);
				}
				GetNumSpans { seg, tx } => {
					trace!("GetNumSpans {:?}", seg);
					// TODO: temporary
					assert!(seg == SegId(0));
					respond(tx, spanmap.len());
				}
				GetSpanRangeEAs { seg, start_idx, end_idx, tx } => {
					trace!("GetSpanRangeEAs {:?}:[{}, {})", seg, start_idx, end_idx);
					// TODO: temporary
					assert!(seg == SegId(0));
					let response = spanmap.bracket(start_idx, end_idx)
						.map(|(&offs, _)| EA::new(SegId(0), offs.0))
						.collect();

					respond(tx, response);
				}
				GetSpanIndexFromEA { ea, tx } => {
					trace!("GetSpanIndexFromEA {:?}", ea);
					// TODO: temporary
					assert!(ea.seg() == SegId(0));
					respond(tx, spanmap.offset_to_idx(SegOffset(ea.offs())).into());
				}
				GetRenderedSpan { ea, tx } => {
					trace!("GetRenderedSpan {:?}", ea);
					// TODO: temporary
					assert!(ea.seg() == SegId(0));
					respond(tx, spanmap.span_at(SegOffset(ea.offs())).into());
				}

				TestingFakeAutoAnalysis => {
					use std::thread;
					use std::time::{ Duration };

					self.event(BackendEvent::AutoAnalysisStatus(true));
					thread::sleep(Duration::from_millis(3000));
					self.event(BackendEvent::AutoAnalysisStatus(false));
				}
				TestingChangeCode { ea } => {
					assert!(ea.seg() == SegId(0));
					let idx = spanmap.testing_change_code(SegOffset(ea.offs()));
					self.event(BackendEvent::SegmentChanged {
						ea, idx, ev: SegmentChangedEvent::Change });
				}
				TestingSplitCode { ea } => {
					assert!(ea.seg() == SegId(0));
					if let Some((old_idx, new_offs, new_idx)) =
					spanmap.testing_split_code(SegOffset(ea.offs())) {
						self.event(BackendEvent::SegmentChanged {
							ea, idx: old_idx, ev: SegmentChangedEvent::Change });
						self.event(BackendEvent::SegmentChanged {
							ea: EA::new(SegId(0), new_offs.0),
							idx: new_idx,
							ev: SegmentChangedEvent::Add { new_num_spans: spanmap.len() }
						});
					}
				}
				TestingDeleteCode { ea } => {
					assert!(ea.seg() == SegId(0));
					let idx = spanmap.testing_delete_code(SegOffset(ea.offs()));
					self.event(BackendEvent::SegmentChanged {
						ea,
						idx,
						ev: SegmentChangedEvent::Remove { new_num_spans: spanmap.len() }
					});
				}
			}
		}
	}

	fn event(&self, ev: BackendEvent) {
		self.event_tx.send(ev).expect("UI thread crashed??");
	}
}

fn respond<T>(tx: OneshotSender<T>, response: T) {
	tx.send(response).expect("UI thread crashed??");
}