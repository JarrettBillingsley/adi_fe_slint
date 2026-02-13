
use simplelog::*;
use log::*;
use slint::{ ModelRc, VecModel };

// ------------------------------------------------------------------------------------------------
// Modules
// ------------------------------------------------------------------------------------------------

mod test_data;
mod codeview;
mod dummy_spanmap;
mod ui;

use test_data::{ TEST_DATA };
use codeview::{ CodeViewModel };
use dummy_spanmap::{ SpanMap, SegOffset };
use ui::*;

// ------------------------------------------------------------------------------------------------
// main
// ------------------------------------------------------------------------------------------------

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