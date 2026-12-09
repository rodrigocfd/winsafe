use std::marker::PhantomPinned;
use std::pin::Pin;
use std::sync::Arc;

use crate::co;
use crate::decl::*;
use crate::gui::{privs::*, *};
use crate::msg;
use crate::prelude::*;

struct DlgControlObj {
	dlg_base: DlgBase,
	ctrl_id: u16,
	_pin: PhantomPinned,
}

/// A dialog-based custom control window.
///
/// Hierarchy: `BaseWnd` -> `DlgBase` -> `DlgControl`.
#[derive(Clone)]
pub(in crate::gui) struct DlgControl(Pin<Arc<DlgControlObj>>);

impl DlgControl {
	#[must_use]
	pub(in crate::gui) fn new(
		parent: &(impl GuiParent + 'static),
		dlg_id: u16,
		position: (i32, i32),
		resize_behavior: (Horz, Vert),
		ctrl_id: Option<u16>,
	) -> Self {
		let ctrl_id2 = ctrl_id.unwrap_or_else(|| auto_id::next());
		let new_self = Self(Arc::pin(DlgControlObj {
			dlg_base: DlgBase::new(dlg_id),
			ctrl_id: ctrl_id2,
			_pin: PhantomPinned,
		}));

		let self2 = new_self.clone();
		let parent2 = parent.clone();
		parent
			.as_ref()
			.before_on()
			.wm_create_or_initdialog(move || {
				let hinst = parent2.hwnd().hinstance();
				self2
					.0
					.dlg_base
					.create_dialog_param(&hinst, Some(parent2.hwnd()));

				let hwnd = self2.0.dlg_base.base().hwnd();
				unsafe {
					hwnd.SetWindowLongPtr(co::GWLP::ID, self2.0.ctrl_id as _); // give ID to the control
				}

				hwnd.SetWindowPos(
					HwndPlace::None,
					position.into(),
					SIZE::default(),
					co::SWP::NOZORDER | co::SWP::NOSIZE,
				)
				.expect(DONTFAIL);

				parent2.as_ref().add_to_layout(hwnd, resize_behavior);
			});

		new_self.default_message_handlers();
		new_self
	}

	fn default_message_handlers(&self) {
		let self2 = self.clone();
		self.0
			.dlg_base
			.base()
			.before_on()
			.wm(co::WM::NCPAINT, move |p| {
				paint_control_borders(self2.0.dlg_base.base().hwnd(), unsafe {
					msg::WmNcPaint::from_generic_wm(p)
				});
				true
			});
	}

	#[must_use]
	pub(in crate::gui) fn dlg_base(&self) -> &DlgBase {
		&self.0.dlg_base
	}

	#[must_use]
	pub(in crate::gui) fn ctrl_id(&self) -> u16 {
		self.0.ctrl_id
	}
}
