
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

use backend::{ Backend, BackendEvent, SegmentChangedEvent };
use codeview::{ CodeViewModel };
use dummy_spanmap::{ SegOffset };
use ui::*;

// ------------------------------------------------------------------------------------------------
// main
// ------------------------------------------------------------------------------------------------

fn main() -> Result<(), Box<dyn std::error::Error>> {
	setup_logging(LevelFilter::Trace)?;

	let backend = Rc::new(Backend::on_new_thread());
	let window = Rc::new(AdiFE::new().unwrap());

	let names = generate_test_names(backend.get_all_names());
	window.global::<Host>().set_namelist_model(ModelRc::new(VecModel::from(names)));

	let cvm = Rc::new(CodeViewModel::new(SegId(0), backend.clone()));
	window.global::<Host>().set_codeview_model(ModelRc::from(cvm.clone()));

	{
		let backend = backend.clone();
		window.global::<Host>().on_testing_fake_autoanalysis(move || {
			backend.testing_fake_autoanalysis();
		});
	}

	{
		let backend = backend.clone();
		window.global::<Host>().on_testing_clicked_code(move |segid, offset| {
			let ea = EA::new(SegId(segid as u16), offset as usize);
			backend.testing_change_code(ea);
		});
	}

	{
		let backend = backend.clone();
		window.global::<Host>().on_testing_split_code(move |segid, offset| {
			let ea = EA::new(SegId(segid as u16), offset as usize);
			backend.testing_split_code(ea);
		});
	}

	{
		let backend = backend.clone();
		window.global::<Host>().on_testing_delete_code(move |segid, offset| {
			let ea = EA::new(SegId(segid as u16), offset as usize);
			backend.testing_delete_code(ea);
		});
	}

	{
		let backend = backend.clone();
		window.global::<Host>().on_ea_to_idx(move |segid, offset| {
			let ea = EA::new(SegId(segid as u16), offset as usize);
			let idx = backend.get_span_index_from_ea(ea);
			debug!("offset-to-idx: EA 0:{:04X} => {}", offset, idx.0);
			idx.into()
		});
	}

	{
		let backend = backend.clone();
		let window_ = window.clone();
		window.global::<Host>().on_check_events(move || {
			for event in backend.pending_events() {
				use BackendEvent::*;

				match event {
					SegmentChanged { ea: _, idx, ev } => {
						use SegmentChangedEvent::*;
						match ev {
							Add    { new_num_spans } => cvm.span_added  (idx, new_num_spans),
							Remove { new_num_spans } => cvm.span_removed(idx, new_num_spans),
							Change                   => cvm.span_changed(idx),
						}
					}

					AutoAnalysisStatus(running) => {
						if running {
							info!("auto-analysis started");
						} else {
							info!("auto-analysis ended");
						}
						window_.global::<Host>().set_autoanalysis_running(running);
					}
				}
			}
		});
	}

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