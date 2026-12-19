use std::cell::UnsafeCell;

use crate::co;
use crate::msg;
use crate::prelude::*;

struct StorageMsgInternal {
	id: co::WM,
	fun: Box<dyn Fn(msg::Wm) -> bool>,
}
struct StorageCmdInternal {
	id: (u16, co::CMD),
	fun: Box<dyn Fn() -> bool>,
}
struct StorageNfyInternal {
	id: (u16, co::NM),
	fun: Box<dyn Fn(msg::WmNotify) -> bool>,
}

/// Stores messages added internally by the library.
pub(in crate::gui) struct WndEventsInternal {
	inits: UnsafeCell<Vec<Box<dyn Fn()>>>, // WM_CREATE and WM_INITDIALOG
	msgs: UnsafeCell<Vec<StorageMsgInternal>>, // ordinary WM messages
	cmds: UnsafeCell<Vec<StorageCmdInternal>>, // WM_COMMAND
	nfys: UnsafeCell<Vec<StorageNfyInternal>>, // WM_NOTIFY
}

impl WndEventsInternal {
	#[must_use]
	pub(in crate::gui) const fn new() -> Self {
		Self {
			inits: UnsafeCell::new(Vec::new()),
			msgs: UnsafeCell::new(Vec::new()),
			cmds: UnsafeCell::new(Vec::new()),
			nfys: UnsafeCell::new(Vec::new()),
		}
	}

	/// Makes room for `WM_CREATE` and `WM_INITDIALOG` messages.
	#[must_use]
	pub(in crate::gui) fn new_reserve_inits(reserve_inits: usize) -> Self {
		Self {
			inits: UnsafeCell::new(Vec::with_capacity(reserve_inits)),
			msgs: UnsafeCell::new(Vec::new()),
			cmds: UnsafeCell::new(Vec::new()),
			nfys: UnsafeCell::new(Vec::new()),
		}
	}

	/// To be called after the first `WM_CREATE` or `WM_INITDIALOG` processing.
	/// Releases the memory in all these closures, which are never called again.
	pub(in crate::gui) fn clear_wm_create_initdialog(&self) {
		unsafe { &mut *self.inits.get() }.clear();
	}

	/// Deletes all closures.
	pub(in crate::gui) fn clear(&self) {
		self.clear_wm_create_initdialog();
		unsafe {
			{ &mut *self.msgs.get() }.clear();
			{ &mut *self.cmds.get() }.clear();
			{ &mut *self.nfys.get() }.clear();
		}
	}

	/// Runs all closures for the given message, returning `true` if at least
	/// one signalled a "processed" return.
	#[must_use]
	pub(in crate::gui) fn process_all(&self, p: msg::Wm) -> bool {
		let mut at_least_one = false;

		if p.msg_id == co::WM::CREATE || p.msg_id == co::WM::INITDIALOG {
			let inits = unsafe { &*self.inits.get() };
			for stored_init in inits {
				(stored_init)();
				at_least_one = true;
			}
		} else if p.msg_id == co::WM::COMMAND {
			let wm_cmd = unsafe { msg::WmCommand::from_generic_wm(p) };
			let key_cmd = (wm_cmd.event.ctrl_id(), wm_cmd.event.code());
			let cmds = unsafe { &*self.cmds.get() };
			for stored_cmd in cmds.iter().filter(|obj| obj.id == key_cmd) {
				if (stored_cmd.fun)() {
					at_least_one = true;
				}
			}
		} else if p.msg_id == co::WM::NOTIFY {
			let wm_nfy = unsafe { msg::WmNotify::from_generic_wm(p) }; // WmNotify cannot be Copy
			let key_nfy = (wm_nfy.nmhdr.idFrom(), wm_nfy.nmhdr.code);
			let nfys = unsafe { &*self.nfys.get() };
			for stored_nfy in nfys.iter().filter(|obj| obj.id == key_nfy) {
				if (stored_nfy.fun)(unsafe { msg::WmNotify::from_generic_wm(p) }) {
					at_least_one = true;
				}
			}
		}

		let msgs = unsafe { &*self.msgs.get() };
		for stored_msg in msgs.iter().filter(|stored_msg| stored_msg.id == p.msg_id) {
			if (stored_msg.fun)(p) {
				at_least_one = true
			}
		}
		at_least_one
	}

	pub(in crate::gui) fn wm_create_or_initdialog<F>(&self, func: F)
	where
		F: Fn() + 'static,
	{
		unsafe { &mut *self.inits.get() }.push(Box::new(func));
	}

	pub(in crate::gui) fn wm<F>(&self, ident: co::WM, func: F)
	where
		F: Fn(msg::Wm) -> bool + 'static,
	{
		unsafe { &mut *self.msgs.get() }
			.push(StorageMsgInternal { id: ident, fun: Box::new(func) });
	}

	pub(in crate::gui) fn wm_command<F>(&self, ctrl_id: impl Into<u16>, code: co::CMD, func: F)
	where
		F: Fn() -> bool + 'static,
	{
		unsafe { &mut *self.cmds.get() }.push(StorageCmdInternal {
			id: (ctrl_id.into(), code),
			fun: Box::new(func),
		});
	}

	pub(in crate::gui) fn wm_notify<F>(&self, id_from: impl Into<u16>, code: co::NM, func: F)
	where
		F: Fn(msg::WmNotify) -> bool + 'static,
	{
		unsafe { &mut *self.nfys.get() }.push(StorageNfyInternal {
			id: (id_from.into(), code),
			fun: Box::new(func),
		});
	}
}
