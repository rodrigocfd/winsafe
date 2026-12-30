use std::any::Any;
use std::marker::PhantomPinned;
use std::pin::Pin;
use std::sync::Arc;

use crate::co;
use crate::decl::*;
use crate::gui::{collections::*, privs::*, *};
use crate::macros::*;
use crate::msg;
use crate::prelude::*;

struct TabObj {
	base: BaseCtrl,
	events: BaseCtrlEvents,
	pages: Vec<(String, TabPage)>, // title + content
	_pin: PhantomPinned,
}

native_ctrl! { Tab: TabObj => GuiEventsTab;
	/// Native
	/// [tab](https://learn.microsoft.com/en-us/windows/win32/controls/tab-controls)
	/// control.
	///
	/// # Examples
	///
	/// The example below creates a main window with a Tab control, which has
	/// one child item. The child item has its own struct, and its own child
	/// controls.
	///
	/// ```no_run
	/// use winsafe::{self as w, co, gui, prelude::*};
	///
	/// fn main() {
	///     if let Err(e) = MainWindow::create_and_run() {
	///         eprintln!("{}", e);
	///     }
	/// }
	///
	/// #[derive(Clone)]
	/// struct MainWindow {
	///     wnd: gui::WindowMain,
	///     tab: gui::Tab,
	/// }
	/// impl MainWindow {
	///     fn create_and_run() -> w::AnyResult<i32> {
	///         let wnd = gui::WindowMain::new(gui::WindowMainOpts {
	///             title: "Main window",
	///             size:  gui::dpi(300, 150),
	///             ..Default::default()
	///         });
	///         let tab = gui::Tab::new(
	///             &wnd,
	///             gui::TabOpts {
	///                 position: gui::dpi(10, 10),
	///                 size:     gui::dpi(250, 100),
	///                 pages:    &[
	///                     ("First tab", TabContents1::new(&wnd).into()),
	///                 ],
	///                 ..Default::default()
	///             },
	///         );
	///
	///         let new_self = Self { wnd, tab };
	///         new_self.events();
	///
	///         new_self.wnd.run_main(None)
	///     }
	///
	///     fn events(&self) {}
	/// }
	///
	/// #[derive(Clone)]
	/// struct TabContents1 {
	///     wnd: gui::TabPage,
	///     btn: gui::Button,
	/// }
	/// impl Into<gui::TabPage> for TabContents1 {
	///     fn into(self) -> gui::TabPage {
	///         self.wnd.clone() // so we can pass our custom struct to Tab::new()
	///     }
	/// }
	/// impl TabContents1 {
	///     fn new(parent: &(impl GuiParent + 'static)) -> Self {
	///         let wnd = gui::TabPage::new(
	///             parent,
	///             gui::TabPageOpts::default(),
	///         );
	///         let btn = gui::Button::new(
	///             &wnd,
	///             gui::ButtonOpts {
	///                 text:     "&Button",
	///                 position: gui::dpi(20, 20),
	///                 ..Default::default()
	///             },
	///         );
	///
	///         let new_self = Self { wnd, btn };
	///         new_self.events();
	///         new_self
	///     }
	///
	///     fn events(&self) {}
	/// }
	/// ```
}

impl Tab {
	/// Instantiates a new `Tab` object, to be created on the parent window with
	/// [`HWND::CreateWindowEx`](crate::HWND::CreateWindowEx).
	///
	/// # Panics
	///
	/// Panics if the parent window was already created – that is, you cannot
	/// dynamically create a `Tab` in an event closure.
	#[must_use]
	pub fn new(parent: &(impl GuiParent + 'static), opts: TabOpts) -> Self {
		let ctrl_id = auto_id::set_if_zero(opts.ctrl_id);
		let new_self = Self(Arc::pin(TabObj {
			base: BaseCtrl::new(ctrl_id),
			events: BaseCtrlEvents::new(parent, ctrl_id),
			pages: opts
				.pages
				.iter()
				.map(|(title, wnd)| ((*title).to_owned(), wnd.clone()))
				.collect::<Vec<_>>(),
			_pin: PhantomPinned,
		}));

		let self2 = new_self.clone();
		let parent2 = parent.clone();
		parent
			.as_ref()
			.before_on()
			.wm_create_or_initdialog(move || {
				self2.0.base.create_window(
					opts.window_ex_style,
					"SysTabControl32",
					None,
					opts.window_style | opts.control_style.into(),
					opts.position.into(),
					opts.size.into(),
					&parent2,
				);
				ui_font::set(self2.hwnd());
				if opts.control_ex_style != co::TCS_EX::NoValue {
					self2.set_extended_style(true, opts.control_ex_style);
				}
				for (text, _) in &self2.0.pages {
					unsafe { self2.items().add(text) }; // add the tabs
				}
				self2.display_tab(0); // 1st tab selected by default
				parent2
					.as_ref()
					.add_to_layout(self2.hwnd(), opts.resize_behavior);
			});

		new_self.default_message_handlers(parent, opts.resize_behavior != (Horz::None, Vert::None));
		new_self
	}

	/// Instantiates a new `Tab` object, to be loaded from a dialog resource
	/// with [`HWND::GetDlgItem`](crate::HWND::GetDlgItem).
	///
	/// # Panics
	///
	/// Panics if the parent dialog was already created – that is, you cannot
	/// dynamically create a `Tab` in an event closure.
	#[must_use]
	pub fn new_dlg(
		parent: &(impl GuiParent + 'static),
		ctrl_id: u16,
		resize_behavior: (Horz, Vert),
		pages: &[(&str, TabPage)],
	) -> Self {
		let new_self = Self(Arc::pin(TabObj {
			base: BaseCtrl::new(ctrl_id),
			events: BaseCtrlEvents::new(parent, ctrl_id),
			pages: pages
				.iter()
				.map(|(title, wnd)| ((*title).to_owned(), wnd.clone()))
				.collect::<Vec<_>>(),
			_pin: PhantomPinned,
		}));

		let self2 = new_self.clone();
		let parent2 = parent.clone();
		parent
			.as_ref()
			.before_on()
			.wm_create_or_initdialog(move || {
				self2.0.base.assign_dlg(&parent2);
				for (text, _) in &self2.0.pages {
					unsafe { self2.items().add(text) }; // add the tabs
				}
				self2.display_tab(0); // 1st tab selected by default
				parent2
					.as_ref()
					.add_to_layout(self2.hwnd(), resize_behavior);
			});

		new_self.default_message_handlers(parent, resize_behavior != (Horz::None, Vert::None));
		new_self
	}

	fn default_message_handlers(&self, parent: &impl AsRef<BaseWnd>, resizeable: bool) {
		let self2 = self.clone();
		parent
			.as_ref()
			.before_on()
			.wm_notify(self.ctrl_id(), co::NM::TCN_SELCHANGE, move |_| {
				if let Some(sel_item) = self2.items().selected() {
					self2.display_tab(sel_item.index());
					return true;
				}
				false
			});

		let self2 = self.clone();
		parent.as_ref().after_on().wm(co::WM::DESTROY, move |_| {
			unsafe {
				self2.hwnd().SendMessage(msg::TcmGetImageList {}).map(|h| {
					self2
						.hwnd()
						.SendMessage(msg::TcmSetImageList { himagelist: None }); // remove from control
					let _ = ImageListDestroyGuard::new(h); // destroy
				});
			}
			true
		});

		if resizeable {
			let self2 = self.clone();
			self.on_subclass().wm_size(move |p| {
				// When the Tab resizes, resize current item accordingly.
				self2.items().selected().map(|cur_page| {
					let mut rc = RECT {
						left: 0,
						top: 0,
						right: p.client_area.cx,
						bottom: p.client_area.cy,
					};
					unsafe {
						self2.hwnd().SendMessage(msg::TcmAdjustRect {
							display_rect: false,
							rect: &mut rc, // ideal size of the child
						});
					}
					if let Some((_, item)) = self2.0.pages.get(cur_page.index() as usize) {
						item.hwnd()
							.SetWindowPos(
								HwndPlace::None,
								POINT::with(rc.left, rc.top),
								SIZE::with(rc.right - rc.left, rc.bottom - rc.top),
								co::SWP::NOZORDER | co::SWP::NOMOVE,
							)
							.expect(DONTFAIL);
					}
				});
				Ok(())
			});
		}
	}

	fn display_tab(&self, index: u32) {
		self.0
			.pages
			.iter()
			.enumerate()
			.filter(|(i, _)| *i != index as usize)
			.for_each(|(_, (_, item))| {
				item.hwnd().ShowWindow(co::SW::HIDE); // hide all others
			});

		if let Some((_, item)) = self.0.pages.get(index as usize) {
			let mut rc = self
				.hwnd()
				.GetParent()
				.expect(DONTFAIL)
				.ScreenToClientRc(self.hwnd().GetWindowRect().expect(DONTFAIL))
				.expect(DONTFAIL);

			unsafe {
				self.hwnd().SendMessage(msg::TcmAdjustRect {
					display_rect: false,
					rect: &mut rc, // ideal size of the child
				});
			}

			item.hwnd()
				.SetWindowPos(
					HwndPlace::None,
					POINT::with(rc.left, rc.top),
					SIZE::with(rc.right - rc.left, rc.bottom - rc.top),
					co::SWP::NOZORDER | co::SWP::SHOWWINDOW, // show the child of the selected tab
				)
				.expect(DONTFAIL);
		}
	}

	/// Retrieves one of the associated image lists by sending a
	/// [`TcmGetImageList`](crate::msg::TcmGetImageList) message.
	///
	/// Image lists are lazy-initialized: the first time you call this method
	/// for a given image list, it will be created and assigned with
	/// [`TcmSetImageList`](crate::msg::TcmSetImageList).
	///
	/// The image list is owned by the control.
	#[must_use]
	pub fn image_list(&self) -> HrResult<HIMAGELIST> {
		match unsafe { self.hwnd().SendMessage(msg::TcmGetImageList {}) } {
			Some(h) => Ok(h), // already created
			None => {
				// Not created yet. Create a new image list and assign it to the list view.
				let h = HIMAGELIST::Create(SIZE::with(16, 16), co::ILC::COLOR32, 1, 1)?.leak();
				unsafe {
					self.hwnd()
						.SendMessage(msg::TcmSetImageList { himagelist: Some(h.raw_copy()) });
				}
				Ok(h)
			},
		}
	}

	/// Item methods.
	#[must_use]
	pub const fn items(&self) -> TabItems<'_> {
		TabItems::new(self)
	}

	/// Sets or unsets the given extended list view styles by sending a
	/// [`TcmSetExtendedStyle`](crate::msg::TcmSetExtendedStyle) message.
	pub fn set_extended_style(&self, set: bool, ex_style: co::TCS_EX) {
		unsafe {
			self.hwnd().SendMessage(msg::TcmSetExtendedStyle {
				mask: ex_style,
				style: if set { ex_style } else { co::TCS_EX::NoValue },
			});
		}
	}
}

/// Options to create a [`Tab`](crate::gui::Tab) programmatically with
/// [`Tab::new`](crate::gui::Tab::new).
pub struct TabOpts<'a> {
	/// Left and top position coordinates of control within parent's client
	/// area, to be
	/// [created](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-createwindowexw).
	///
	/// Defaults to `gui::dpi(0, 0)`.
	pub position: (i32, i32),
	/// Width and height of control to be
	/// [created](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-createwindowexw).
	///
	/// Defaults to `gui::dpi(80, 50)`.
	pub size: (i32, i32),
	/// Tab styles to be
	/// [created](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-createwindowexw).
	///
	/// Defaults to `TCS::NoValue`.
	pub control_style: co::TCS,
	/// Extended tab styles to be
	/// [created](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-createwindowexw).
	///
	/// Defaults to `TCS_EX::NoValue`.
	pub control_ex_style: co::TCS_EX,
	/// Window styles to be
	/// [created](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-createwindowexw).
	///
	/// Defaults to `WS::CHILD | WS::GROUP | WS::TABSTOP | WS::VISIBLE`.
	pub window_style: co::WS,
	/// Extended window styles to be
	/// [created](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-createwindowexw).
	///
	/// Defaults to `WS_EX::LEFT`.
	pub window_ex_style: co::WS_EX,

	/// The control ID.
	///
	/// Defaults to an auto-generated ID.
	pub ctrl_id: u16,
	/// Horizontal and vertical behavior of the control when the parent window
	/// is resized.
	///
	/// Defaults to `(gui::Horz::None, gui::Vert::None)`.
	pub resize_behavior: (Horz, Vert),

	/// Pages to be added as soon as the control is created. The tuple contains
	/// the title of the tab and the window to be rendered inside of it.
	///
	/// Defaults to none.
	pub pages: &'a [(&'a str, TabPage)],
}

impl<'a> Default for TabOpts<'a> {
	fn default() -> Self {
		Self {
			position: dpi(0, 0),
			size: dpi(80, 50),
			control_style: co::TCS::NoValue,
			control_ex_style: co::TCS_EX::NoValue,
			window_style: co::WS::CHILD | co::WS::GROUP | co::WS::TABSTOP | co::WS::VISIBLE,
			window_ex_style: co::WS_EX::LEFT,
			ctrl_id: 0,
			resize_behavior: (Horz::None, Vert::None),
			pages: &[],
		}
	}
}
