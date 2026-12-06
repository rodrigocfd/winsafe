#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use winsafe::{self as w, co, prelude::*};

mod dlg_main;
mod ids;
mod stats;
mod stats_repl;
mod sysdlg;

fn main() {
	if let Err(err) = dlg_main::DlgMain::create_and_run() {
		w::HWND::NULL
			.MessageBox(
				&format!("Unhandled error:\n\n{}", err),
				"Unhandled error",
				co::MB::ICONERROR,
			)
			.unwrap();
	}
}
