
use std::rc::{ Rc };

use simplelog::*;
use log::*;
use slint::{ ModelRc, VecModel };

use adi::{ EA, SegId };

// ------------------------------------------------------------------------------------------------
// Modules
// ------------------------------------------------------------------------------------------------

mod backend;
mod codeview;
mod dummy_spanmap;
mod test_data;
mod ui;

use backend::{ Backend };
use codeview::{ CodeViewModel };
use dummy_spanmap::{ SpanMap, SegOffset };
use ui::*;

// ------------------------------------------------------------------------------------------------
// main
// ------------------------------------------------------------------------------------------------

fn main() -> Result<(), Box<dyn std::error::Error>> {
	setup_logging(LevelFilter::Trace)?;

	let backend = Backend::on_new_thread();

	let window = AdiFE::new().unwrap();

	// TODO: call these
	// backend.get_num_spans()
	// backend.get_span_range_eas()
	// backend.get_rendered_span()

	// TODO: uhhhhh how do we actually wait for events from the backend?
	// also should that be more like a tokio::sync::broadcast channel? but that waits until
	// all receivers have received it... maybe more like a publish/subscribe model?
	// single-producer, multi-consumer, but it's fire-and-forget, it's not the end of the world
	// if the consumer doesn't see the event instantly

	let names = generate_test_names(backend.get_all_names());
	window.global::<Host>().set_namelist_model(ModelRc::new(VecModel::from(names)));

	let sm = SpanMap::new_dummy();
	let cvm = Rc::new(CodeViewModel::new(unsafe { make_static(&sm) }));
	window.global::<Host>().set_codeview_model(ModelRc::from(cvm.clone()));

	window.global::<Host>().on_ea_to_idx(move |segid, offset| {
		let ea = EA::new(SegId(segid as u16), offset as usize);
		let idx = backend.get_span_index_from_ea(ea);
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
		.set_thread_level(LevelFilter::Error)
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

fn generate_test_names(names: Vec<(EA, String)>) -> Vec<NameListData> {
	names.iter().map(|(ea, name)| {
		NameListData {
			name: name.into(),
			seg:  ea.seg().0 as i32,
			// I doubt any offset is ever gonna be > i32::MAX buuuuut...
			offs: SegOffset(ea.offs()).into()
		}
	}).collect()
}