use winsafe::{self as w, prelude::*};

use crate::{stats, sysdlg};

/// Replaces the stats lines directly in the README.md file.
pub fn ask_update_stats(
	owner: &impl GuiParent,
	readme_md: &str,
	stats: &stats::Stats,
) -> w::AnyResult<()> {
	if sysdlg::ok_cancel(
		owner,
		"Update README.md",
		"Do you want to update the README.md file?",
		"&Update",
	) {
		write_readme(readme_md, stats)?;
	}
	Ok(())
}

fn write_readme(readme_md: &str, stats: &stats::Stats) -> w::AnyResult<()> {
	let (contents, num_bytes) = {
		let f = w::FileMapped::open(readme_md, w::FileAccess::ExistingReadOnly)?;
		(w::WString::parse(f.as_slice())?.to_string(), f.size())
	};

	let mut final_str = String::with_capacity(num_bytes as _); // will replace the README.md contents

	let lines = contents.lines().collect::<Vec<_>>(); // easier to work with a Vec than an iterator
	let idx_line_start = lines
		.iter()
		.position(|line| line.starts_with("| Functions | "))
		.ok_or("Stats table not found in README.md.")?;
	for line in lines[0..idx_line_start].iter() {
		final_str.push_str(line); // copy all lines before the block
		final_str.push_str("\r\n");
	}
	final_str.push_str(&stats.to_string()); // copy new block
	final_str.push_str("\r\n");
	for line in lines[idx_line_start + 7..].iter() {
		final_str.push_str(line); // copy all lines after the block
		final_str.push_str("\r\n");
	}

	let fout = w::File::open(readme_md, w::FileAccess::OpenOrCreateRW)?;
	fout.erase_and_write(&final_str.into_bytes())?;

	Ok(())
}
