#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::co::*;
use crate::comctl::privs::*;
use crate::macros::*;

const_ordinary! { ADRF: u32;
	/// [`NMTVASYNCDRAW`](crate::NMTVASYNCDRAW) `dwRetFlags` (`u32`).
	///
	/// Don't seem to be defined anywhere; unconfirmed values.
	=>
	DRAWSYNC 0
	DRAWNOTHING 1
	DRAWFALLBACK 2
	DRAWIMAGE 3
}

const_bitflag! { BCSIF: u32;
	/// [`BUTTON_SPLITINFO`](crate::BUTTON_SPLITINFO) `mask` (`u32`).
	=>
	GLYPH 0x0001
	IMAGE 0x0002
	STYLE 0x0004
	SIZE 0x0008
}

const_bitflag! { BCSS: u32;
	/// [`BUTTON_SPLITINFO`](crate::BUTTON_SPLITINFO) `uSplitStyle` (`u32`).
	=>
	NOSPLIT 0x0001
	STRETCH 0x0002
	ALIGNLEFT 0x0004
	IMAGE 0x0008
}

const_ordinary! { BIA: u32;
	/// [`BUTTON_IMAGELIST`](crate::BUTTON_IMAGELIST) `uAlign` (`u32`).
	///
	/// Originally has `BUTTON_IMAGELIST_ALIGN_` prefix.
	=>
	LEFT 0
	RIGHT 1
	TOP 2
	BOTTOM 3
	CENTER 4
}

const_ws! { BTNS;
	/// Toolbar control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/toolbar-control-and-button-styles)
	/// (`u8`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	BUTTON 0x00
	SEP 0x01
	CHECK 0x02
	GROUP 0x04
	CHECKGROUP Self::GROUP.0 | Self::CHECK.0
	DROPDOWN 0x08
	AUTOSIZE 0x10
	NOPREFIX 0x20
	SHOWTEXT 0x40
	WHOLEDROPDOWN 0x80
}

const_ordinary! { CAL: u32;
	/// [`MCM_GETCALID`](https://learn.microsoft.com/en-us/windows/win32/controls/mcm-getcalid)
	/// return type calendar IDs (`u32`).
	=>
	/// Gregorian (localized) calendar.
	GREGORIAN 1
	/// Gregorian (U.S.) calendar.
	GREGORIAN_US 2
	/// Japanese Emperor Era calendar.
	JAPAN 3
	/// Taiwan calendar.
	TAIWAN 4
	/// Korean Tangun Era calendar.
	KOREA 5
	/// Hijri (Arabic Lunar) calendar.
	HIJRI 6
	/// Thai calendar.
	THAI 7
	/// Hebrew (Lunar) calendar.
	HEBREW 8
	/// Gregorian Middle East French calendar.
	GREGORIAN_ME_FRENCH 9
	/// Gregorian Arabic calendar.
	GREGORIAN_ARABIC 10
	/// Gregorian Transliterated English calendar
	GREGORIAN_XLIT_ENGLISH 11
	/// Gregorian Transliterated French calendar.
	GREGORIAN_XLIT_FRENCH 12
	/// Persian (Solar Hijri) calendar.
	PERSIAN 22
	/// UmAlQura Hijri (Arabic Lunar) calendar.
	UMALQURA 23
}

const_wsex! { CBES_EX;
	/// Extended combo box
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/comboboxex-control-extended-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	NOEDITIMAGE 0x0000_0001
	NOEDITIMAGEINDENT 0x0000_0002
	PATHWORDBREAKPROC 0x0000_0004
	NOSIZELIMIT 0x0000_0008
	CASESENSITIVE 0x0000_0010
	TEXTENDELLIPSIS 0x0000_0020
}

const_bitflag! { CDDS: u32;
	/// [`NMCUSTOMDRAW`](crate::NMCUSTOMDRAW) `dwDrawStage` (`u32`).
	=>
	PREPAINT 0x0000_0001
	POSTPAINT 0x0000_0002
	PREERASE 0x0000_0003
	POSTERASE 0x0000_0004
	ITEM 0x0001_0000
	ITEMPREPAINT Self::ITEM.0 | Self::PREPAINT.0
	ITEMPOSTPAINT Self::ITEM.0 | Self::POSTPAINT.0
	ITEMPREERASE Self::ITEM.0 | Self::PREERASE.0
	ITEMPOSTERASE Self::ITEM.0 | Self::POSTERASE.0
	SUBITEM 0x0002_0000
}

const_bitflag! { CDIS: u32;
	/// [`NMCUSTOMDRAW`](crate::NMCUSTOMDRAW) `uItemState` (`u32`).
	=>
	SELECTED 0x0001
	GRAYED 0x0002
	DISABLED 0x0004
	CHECKED 0x0008
	FOCUS 0x0010
	DEFAULT 0x0020
	HOT 0x0040
	MARKED 0x0080
	INDETERMINATE 0x0100
	SHOWKEYBOARDCUES 0x0200
	NEARHOT 0x0400
	OTHERSIDEHOT 0x0800
	DROPHILITED 0x1000
}

const_ordinary! { CDRF: u32;
	/// [`NM_CUSTOMDRAW`](https://learn.microsoft.com/en-us/windows/win32/controls/nm-customdraw)
	/// return value (`u32`).
	=>
	DODEFAULT 0x0000_0000
	NEWFONT 0x0000_0002
	SKIPDEFAULT 0x0000_0004
	DOERASE 0x0000_0008
	SKIPPOSTPAINT 0x0000_0100
	NOTIFYPOSTPAINT 0x0000_0010
	NOTIFYITEMDRAW 0x0000_0020
	NOTIFYSUBITEMDRAW 0x0000_0020
	NOTIFYPOSTERASE 0x0000_0040
}

const_ws! { DTS;
	/// Date and time picker control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/date-and-time-picker-control-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	UPDOWN 0x0001
	SHOWNONE 0x0002
	SHORTDATEFORMAT 0x0000
	LONGDATEFORMAT 0x0004
	SHORTDATECENTURYFORMAT 0x000c
	TIMEFORMAT 0x0009
	APPCANPARSE 0x0010
	RIGHTALIGN 0x0020
}

const_bitflag! { EMF: u32;
	/// [`NMLVEMPTYMARKUP`](crate::NMLVEMPTYMARKUP) `dwFlags` (`u32`).
	=>
	LEFT 0x0000_0000
	CENTERED 0x0000_0001
}

const_bitflag! { GDT: u32;
	/// [`NMDATETIMECHANGE`](crate::NMDATETIMECHANGE) and
	/// [`NMDATETIMESTRING`](crate::NMDATETIMESTRING) `dwFlags` (`u32`).
	=>
	VALID 0
	NONE 1
}

const_ordinary! { GDTR: u32;
	/// [`DtmGetRange`](crate::msg::DtmGetRange) return value (`u32`).
	=>
	MIN 0x0001
	MAX 0x0002
}

const_ordinary! { GMR: u32;
	=>
	VISIBLE 0
	DAYSTATE 1
}

const_bitflag! { HICF: u32;
	/// [NMBCHOTITEM](crate::NMBCHOTITEM) `dwFlags` (`u32`).
	=>
	OTHER 0x0000_0000
	ARROWKEYS 0x0000_0002
	ACCELERATOR 0x0000_0004
	DUPACCEL 0x0000_0008
	ENTERING 0x0000_0010
	LEAVING 0x0000_0020
	RESELECT 0x0000_0040
	LMOUSE 0x0000_0080
	TOGGLEDROPDOWN 0x0000_0100
}

const_bitflag! { HDF: i32;
	/// [`HDITEM`](crate::HDITEM) `fmt` (`i32`).
	=>
	/// None of the actual values (zero).
	NoValue 0

	LEFT 0x0000
	RIGHT 0x0001
	CENTER 0x0002
	JUSTIFYMASK 0x0003
	RTLREADING 0x0004

	BITMAP 0x2000
	STRING 0x4000
	OWNERDRAW 0x8000
	IMAGE 0x0800
	BITMAP_ON_RIGHT 0x1000

	SORTUP 0x0400
	SORTDOWN 0x0200

	CHECKBOX 0x0040
	CHECKED 0x0080
	FIXEDWIDTH 0x0100
	SPLITBUTTON 0x100_0000
}

const_ordinary! { HDFT: u32;
	/// [`HDITEM`](crate::HDITEM) `typeFilter` (`i32`).
	=>
	ISSTRING 0x0000
	ISNUMBER 0x0001
	ISDATE 0x0002
	HASNOVALUE 0x8000
}

const_bitflag! { HDI: i32;
	/// [`HDITEM`](crate::HDITEM) and [`NMHDDISPINFO`](crate::NMHDDISPINFO)
	/// `mask` (`i32`).
	=>
	WIDTH 0x0001
	HEIGHT Self::WIDTH.0
	TEXT 0x0002
	FORMAT 0x0004
	LPARAM 0x0008
	BITMAP 0x0010
	IMAGE 0x0020
	DI_SETITEM 0x0040
	ORDER 0x0080
	FILTER 0x0100
	STATE 0x0200
}

const_ordinary! { HDIS: u32;
	/// [`HDITEM`](crate::HDITEM) `state` (`i32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	FOCUSED 0x0000_0001
}

const_ws! { HDS;
	/// Header control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/header-control-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	HORZ 0x0000
	BUTTONS 0x0002
	HOTTRACK 0x0004
	HIDDEN 0x0008
	DRAGDROP 0x0040
	FULLDRAG 0x0080
	FILTERBAR 0x0100
	FLAT 0x0200
	CHECKBOXES 0x0400
	NOSIZING 0x0800
	OVERFLOW 0x1000
}

const_ordinary! { HDSIL: u8;
	/// [`HdmGetImageList`](crate::msg::HdmGetImageList) and
	/// [`HdmSetImageList`](crate::msg::HdmSetImageList) `which` (`u8`).
	=>
	NORMAL 0
	STATE 1
}

const_bitflag! { HHT: u32;
	/// [`HDHITTESTINFO`](crate::HDHITTESTINFO) `flags` (`u32`).
	=>
	NOWHERE 0x0001
	ONHEADER 0x0002
	ONDIVIDER 0x0004
	ONDIVOPEN 0x0008
	ONFILTER 0x0010
	ONFILTERBUTTON 0x0020
	ABOVE 0x0100
	BELOW 0x0200
	TORIGHT 0x0400
	TOLEFT 0x0800
	ONITEMSTATEICON 0x1000
	ONDROPDOWN 0x2000
	ONOVERFLOW 0x4000
}

const_bitflag! { ICC: u32;
	/// [`INITCOMMONCONTROLSEX`](crate::INITCOMMONCONTROLSEX) `icc` (`u32`).
	=>
	/// Load animate control class.
	ANIMATE_CLASS 0x0000_0080
	/// Load toolbar, status bar, trackbar, and tooltip control classes.
	BAR_CLASSES 0x0000_0004
	/// Load rebar control class.
	COOL_CLASSES 0x0000_0400
	/// Load date and time picker control class.
	DATE_CLASSES 0x0000_0100
	/// Load hot key control class.
	HOTKEY_CLASS 0x0000_0040
	/// Load IP address class.
	INTERNET_CLASSES 0x0000_0800
	/// Load a hyperlink control class.
	LINK_CLASS 0x0000_8000
	/// Load list-view and header control classes.
	LISTVIEW_CLASSES 0x0000_0001
	/// Load a native font control class.
	NATIVEFNTCTL_CLASS 0x0000_2000
	/// Load pager control class.
	PAGESCROLLER_CLASS 0x0000_1000
	/// Load progress bar control class.
	PROGRESS_CLASS 0x0000_0020
	/// Load one of the intrinsic User32 control classes. The user controls
	/// include button, edit, static, listbox, combobox, and scroll bar.
	STANDARD_CLASSES 0x0000_4000
	/// Load tab and tooltip control classes.
	TAB_CLASSES 0x0000_0008
	/// Load tree-view and tooltip control classes.
	TREEVIEW_CLASSES 0x0000_0002
	/// Load up-down control class.
	UPDOWN_CLASS 0x0000_0010
	/// Load ComboBoxEx class.
	USEREX_CLASSES 0x0000_0200
	/// Load animate control, header, hot key, list-view, progress bar, status
	/// bar, tab, tooltip, toolbar, trackbar, tree-view, and up-down control
	/// classes.
	WIN95_CLASSES 0x0000_00ff
}

const_ordinary! { ID_PB: u32;
	/// [`PsmGetResult`](crate::msg::PsmGetResult) return type (`i32`).
	=>
	RESTARTWINDOWS 0x2
	REBOOTSYSTEM Self::RESTARTWINDOWS.0 | 0x1
}

const_ordinary! { IDB: usize;
	/// [`TBADDBITMAP`](crate::TBADDBITMAP) `nID` (`usize`).
	=>
	STD_SMALL_COLOR 0
	STD_LARGE_COLOR 1
	VIEW_SMALL_COLOR 4
	VIEW_LARGE_COLOR 5
	HIST_SMALL_COLOR 8
	HIST_LARGE_COLOR 9
	HIST_NORMAL 12
	HIST_HOT 13
	HIST_DISABLED 14
	HIST_PRESSED 15
}

const_bitflag! { ILC: u32;
	/// [`HIMAGELIST::Create`](crate::HIMAGELIST::Create) `flags` (`u32`).
	=>
	/// Use a mask. The image list contains two bitmaps one of which is a
	/// monochrome bitmap used as a mask. If this value is not included the
	/// image list contains only one bitmap.
	MASK 0x0000_0001
	/// Use the default behavior if none of the other `ILC::COLORx` flags is
	/// specified. Typically the default is `ILC::COLOR4` but for older
	/// display drivers the default is `ILC::COLORDDB`.
	COLOR 0x0000_0000
	/// Use a device-dependent bitmap.
	COLORDDB 0x0000_00fe
	/// Use a 4-bit (16-color) device-independent bitmap (DIB) section as the
	/// bitmap for the image list.
	COLOR4 0x0000_0004
	/// Use an 8-bit DIB section. The colors used for the color table are the
	/// same colors as the halftone palette.
	COLOR8 0x0000_0008
	/// Use a 16-bit (32/64k-color) DIB section.
	COLOR16 0x0000_0010
	/// Use a 24-bit DIB section.
	COLOR24 0x0000_0018
	/// Use a 32-bit DIB section.
	COLOR32 0x0000_0020
	/// Mirror the icons contained if the process is mirrored.
	MIRROR 0x0000_2000
	/// Causes the mirroring code to mirror each item when inserting a set of
	/// images versus the whole strip.
	PERITEMMIRROR 0x0000_8000
	/// Windows Vista and later. Imagelist should accept smaller than set images
	/// and apply original size based on image added.
	ORIGINALSIZE 0x0001_0000
}

const_bitflag! { ILD: u32;
	/// [`IMAGELISTDRAWFLAGS`](https://learn.microsoft.com/en-us/windows/win32/controls/imagelistdrawflags)
	/// enumeration (`u32`).
	=>
	NORMAL 0x0000_0000
	TRANSPARENT 0x0000_0001
	MASK 0x0000_0010
	IMAGE 0x0000_0020
	ROP 0x0000_0040
	BLEND25 0x0000_0002
	BLEND50 0x0000_0004
	OVERLAYMASK 0x0000_0f00
	PRESERVEALPHA 0x0000_1000
	SCALE 0x0000_2000
	DPISCALE 0x0000_4000
	ASYNC 0x0000_8000
	SELECTED Self::BLEND50.0
	FOCUS Self::BLEND25.0
	BLEND Self::BLEND50.0
}

const_bitflag! { ILS: u32;
	/// [`IMAGELISTSTATEFLAGS`](https://learn.microsoft.com/en-us/windows/win32/controls/imageliststateflags)
	/// enumeration (`u32`).
	=>
	NORMAL 0x0000_0000
	GLOW 0x0000_0001
	SHADOW 0x0000_0002
	SATURATE 0x0000_0004
	ALPHA 0x0000_0008
}

const_bitflag! { LIF: u32;
	/// [`LITEM`](crate::LITEM) `mask` (`u32`).
	=>
	ITEMINDEX 0x0000_0001
	STATE 0x0000_0002
	ITEMID 0x0000_0004
	URL 0x0000_0008
}

const_bitflag! { LIS: u32;
	/// [`LITEM`](crate::LITEM) `state` (`u32`).
	=>
	FOCUSED 0x0000_0001
	ENABLED 0x0000_0002
	VISITED 0x0000_0004
	HOTTRACK 0x0000_0008
	DEFAULTCOLORS 0x0000_0010
}

const_bitflag! { LVKF: u32;
	/// [`NMITEMACTIVATE`](crate::NMITEMACTIVATE) `uKeyFlags` (`u32`).
	=>
	ALT 0x0001
	CONTROL 0x0002
	SHIFT 0x0004
}

const_ordinary! { LV_VIEW: u32;
	/// ListView
	/// [views](https://learn.microsoft.com/en-us/windows/win32/controls/list-view-controls-overview)
	/// (`u32`).
	=>
	ICON 0x0000
	DETAILS 0x0001
	SMALLICON 0x0002
	LIST 0x0003
	TILE 0x0004
}

const_ordinary! { LVA: u16;
	/// [`LvmArrange`](crate::msg::LvmArrange) arrangement (`u16`).
	=>
	DEFAULT 0x0000
	SNAPTOGRID 0x0005
}

const_bitflag! { LVBKIF: u32;
	/// [`LVBKIMAGE`](crate::LVBKIMAGE) `uFlags` (`u32`).
	=>
	SOURCE_NONE 0x0000_0000
	SOURCE_HBITMAP 0x0000_0001
	SOURCE_URL 0x0000_0002
	SOURCE_MASK 0x0000_0003
	STYLE_NORMAL 0x0000_0000
	STYLE_TILE 0x0000_0010
	STYLE_MASK 0x0000_0010
	FLAG_TILEOFFSET 0x0000_0100
	TYPE_WATERMARK 0x1000_0000
	FLAG_ALPHABLEND 0x2000_0000
}

const_ordinary! { LVCDI: u32;
	/// [`NMLVCUSTOMDRAW`](crate::NMLVCUSTOMDRAW) `dwItemType` (`u32`).
	=>
	ITEM 0x0000_0000
	GROUP 0x0000_0001
	ITEMSLIST 0x0000_0002
}

const_bitflag! { LVCF: u32;
	/// [`LVCOLUMN`](crate::LVCOLUMN) `mask` (`u32`).
	=>
	DEFAULTWIDTH 0x0080
	FMT 0x0001
	IDEALWIDTH 0x0100
	IMAGE 0x0010
	MINWIDTH 0x0040
	ORDER 0x0020
	SUBITEM 0x0008
	TEXT 0x0004
	WIDTH 0x0002
}

const_bitflag! { LVCFMT_C: i32;
	/// [`LVCOLUMN`](crate::LVCOLUMN) `mask` (`i32`).
	=>
	LEFT 0x0000
	RIGHT 0x0001
	CENTER 0x0002
	JUSTIFYMASK 0x0003
	IMAGE 0x0800
	BITMAP_ON_RIGHT 0x1000
	COL_HAS_IMAGES 0x8000
	FIXED_WIDTH 0x0_0100
	NO_DPI_SCALE 0x4_0000
	FIXED_RATIO 0x8_0000
	SPLITBUTTON 0x100_0000
}

const_bitflag! { LVCFMT_I: i32;
	/// [`LVITEM`](crate::LVITEM) `piColFmt` (`i32`).
	=>
	LINE_BREAK 0x10_0000
	FILL 0x20_0000
	WRAP 0x40_0000
	NO_TITLE 0x80_0000
	TILE_PLACEMENTMASK Self::LINE_BREAK.0 | Self::FILL.0
}

const_ordinary! { LVFF: u32;
	/// [`LVFOOTERINFO`](crate::LVFOOTERINFO) `mask` (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	ITEMCOUNT 0x0001
}

const_bitflag! { LVFI: u32;
	/// [`LVFINDINFO`](crate::LVFINDINFO) `flags` (`u32`).
	=>
	PARAM 0x0001
	STRING 0x0002
	SUBSTRING 0x0004
	PARTIAL 0x0008
	WRAP 0x0020
	NEARESTXY 0x0040
}

const_ordinary! { LVFIF: u32;
	/// [`LVFOOTERITEM`](crate::LVFOOTERITEM) `mask` (`u32`).
	=>
	TEXT 0x0001
	STATE 0x0002
}

const_ordinary! { LVFIS: u32;
	/// [`LVFOOTERITEM`](crate::LVFOOTERITEM) `state` (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	FOCUSED 0x0001
}

const_bitflag! { LVGA_FH: u32;
	/// [`LVGROUP`](crate::LVGROUP) `uAlign` (`u32`).
	///
	/// These constants are composed of both
	/// [`LVGA_HEADER`](crate::co::LVGA_HEADER) and `LVGA_FOOTER`.
	=>
	FOOTER_LEFT 0x0000_0008
	FOOTER_CENTER 0x0000_0010
	FOOTER_RIGHT 0x0000_0020
	HEADER_LEFT LVGA_HEADER::LEFT.0
	HEADER_CENTER LVGA_HEADER::CENTER.0
	HEADER_RIGHT LVGA_HEADER::RIGHT.0
}

const_ordinary! { LVGA_HEADER: u32;
	/// [`NMLVCUSTOMDRAW`](crate::NMLVCUSTOMDRAW) `uAlign` (`u32`).
	=>
	LEFT 0x0000_0001
	CENTER 0x0000_0002
	RIGHT 0x0000_0004
}

const_bitflag! { LVGF: u32;
	/// [`LVGROUP`](crate::LVGROUP) `mask` (`u32`).
	=>
	NONE 0x0000_0000
	HEADER 0x0000_0001
	FOOTER 0x0000_0002
	STATE 0x0000_0004
	ALIGN 0x0000_0008
	GROUPID 0x0000_0010
	SUBTITLE 0x0000_0100
	TASK 0x0000_0200
	DESCRIPTIONTOP 0x0000_0400
	DESCRIPTIONBOTTOM 0x0000_0800
	TITLEIMAGE 0x0000_1000
	EXTENDEDIMAGE 0x0000_2000
	ITEMS 0x0000_4000
	SUBSET 0x0000_8000
	SUBSETITEMS 0x0001_0000
}

const_ordinary! { LVGGR: i32;
	/// [`LvmGetGroupRect`](crate::msg::LvmGetGroupRect) `flags` (`i32`).
	=>
	GROUP 0
	HEADER 1
	LABEL 2
	SUBSETLINK 3
}

const_ordinary! { LVGIT: u32;
	/// [`NMLVGETINFOTIP`](crate::NMLVGETINFOTIP) `dwFlags` (`u32`).
	=>
	FOLDED 0x0000
	UNFOLDED 0x0001
}

const_bitflag! { LVGMF: u32;
	/// [`LVGROUPMETRICS`](crate::LVGROUPMETRICS) `mask` (`u32`).
	=>
	NONE 0x0000_0000
	BORDERSIZE 0x0000_0001
	BORDERCOLOR 0x0000_0002
	TEXTCOLOR 0x0000_0004
}

const_bitflag! { LVGS: u32;
	/// [`LVGROUP`](crate::LVGROUP) `state` (`u32`).
	=>
	NORMAL 0x0000_0000
	COLLAPSED 0x0000_0001
	HIDDEN 0x0000_0002
	NOHEADER 0x0000_0004
	COLLAPSIBLE 0x0000_0008
	FOCUSED 0x0000_0010
	SELECTED 0x0000_0020
	SUBSETED 0x0000_0040
	SUBSETLINKFOCUSED 0x0000_0080
}

const_bitflag! { LVHT: u32;
	/// [`LVHITTESTINFO`](crate::LVHITTESTINFO) `flags` (`u32`).
	=>
	NOWHERE 0x0000_0001
	ONITEMICON 0x0000_0002
	ONITEMLABEL 0x0000_0004
	ONITEMSTATEICON 0x0000_0008
	ONITEM Self::ONITEMICON.0 | Self::ONITEMLABEL.0 | Self::ONITEMSTATEICON.0
	ABOVE 0x0000_0008
	BELOW 0x0000_0010
	TORIGHT 0x0000_0020
	TOLEFT 0x0000_0040

	EX_GROUP_HEADER 0x1000_0000
	EX_GROUP_FOOTER 0x2000_0000
	EX_GROUP_COLLAPSE 0x4000_0000
	EX_GROUP_BACKGROUND 0x8000_0000
	EX_GROUP_STATEICON 0x0100_0000
	EX_GROUP_SUBSETLINK 0x0200_0000
	EX_GROUP Self::EX_GROUP_BACKGROUND.0 | Self::EX_GROUP_COLLAPSE.0 | Self::EX_GROUP_FOOTER.0 | Self::EX_GROUP_HEADER.0 | Self::EX_GROUP_STATEICON.0 | Self::EX_GROUP_SUBSETLINK.0
	EX_ONCONTENTS 0x0400_0000
	EX_FOOTER 0x0800_0000
}

const_ordinary! { LVI_GROUPID: i32;
	/// [`LVITEM`](crate::LVITEM) `iGroupId` (`i32`).
	=>
	I_GROUPIDCALLBACK -1
	I_GROUPIDNONE -2
}

const_bitflag! { LVIF: u32;
	/// [`LVITEM`](crate::LVITEM) `mask` (`u32`).
	=>
	COLFMT 0x0001_0000
	COLUMNS 0x0000_0200
	GROUPID 0x0000_0100
	IMAGE 0x0000_0002
	INDENT 0x0000_0010
	NORECOMPUTE 0x0000_0800
	PARAM 0x0000_0004
	STATE 0x0000_0008
	TEXT 0x0000_0001
}

const_ordinary! { LVIM: u32;
	/// [`LVINSERTMARK`](crate::LVINSERTMARK) `dwFlags` (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	AFTER 0x0000_0001
}

const_ordinary! { LVIR: u8;
	/// [`LvmGetItemRect`](crate::msg::LvmGetItemRect) `portion` (`u8`).
	=>
	BOUNDS 0
	ICON 1
	LABEL 2
	SELECTBOUNDS 3
}

const_bitflag! { LVIS: u32;
	/// ListView item
	/// [states](https://learn.microsoft.com/en-us/windows/win32/controls/list-view-item-states)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	FOCUSED 0x0001
	SELECTED 0x0002
	CUT 0x0004
	DROPHILITED 0x0008
	GLOW 0x0010
	ACTIVATING 0x0020
	OVERLAYMASK 0x0f00
	STATEIMAGEMASK 0xf000
}

const_ordinary! { LVSIL: u8;
	/// [`LvmGetImageList`](crate::msg::LvmGetImageList) `kind` (`u8`).
	=>
	NORMAL 0
	SMALL 1
	STATE 2
	GROUPHEADER 3
}

const_bitflag! { LVNI: u32;
	/// [`LvmGetNextItem`](crate::msg::LvmGetNextItem) relationship (`u32`).
	=>
	ALL 0x0000
	FOCUSED 0x0001
	SELECTED 0x0002
	CUT 0x0004
	DROPHILITED 0x0008
	STATEMASK Self::FOCUSED.0 | Self::SELECTED.0 | Self::CUT.0 | Self::DROPHILITED.0
	VISIBLEORDER 0x0010
	PREVIOUS 0x0020
	VISIBLEONLY 0x0040
	SAMEGROUPONLY 0x0080
	ABOVE 0x0100
	BELOW 0x0200
	TOLEFT 0x0400
	TORIGHT 0x0800
	DIRECTIONMASK Self::ABOVE.0 | Self::BELOW.0 | Self::TOLEFT.0 | Self::TORIGHT.0
}

const_ws! { LVS;
	/// List view control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/list-view-window-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	ICON 0x0000
	REPORT 0x0001
	SMALLICON 0x0002
	LIST 0x0003
	TYPEMASK 0x0003
	SINGLESEL 0x0004
	SHOWSELALWAYS 0x0008
	SORTASCENDING 0x0010
	SORTDESCENDING 0x0020
	SHAREIMAGELISTS 0x0040
	NOLABELWRAP 0x0080
	AUTOARRANGE 0x0100
	EDITLABELS 0x0200
	OWNERDATA 0x1000
	NOSCROLL 0x2000
	TYPESTYLEMASK 0xfc00
	ALIGNTOP 0x0000
	ALIGNLEFT 0x0800
	ALIGNMASK 0x0c00
	OWNERDRAWFIXED 0x0400
	NOCOLUMNHEADER 0x4000
	NOSORTHEADER 0x8000
}

const_wsex! { LVS_EX;
	/// Extended list view control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/extended-list-view-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	AUTOAUTOARRANGE 0x0100_0000
	AUTOCHECKSELECT 0x0800_0000
	AUTOSIZECOLUMNS 0x1000_0000
	BORDERSELECT 0x0000_8000
	CHECKBOXES 0x0000_0004
	COLUMNOVERFLOW 0x8000_0000
	COLUMNSNAPPOINTS 0x4000_0000
	DOUBLEBUFFER 0x0001_0000
	FLATSB 0x0000_0100
	FULLROWSELECT 0x0000_0020
	GRIDLINES 0x0000_0001
	HEADERDRAGDROP 0x0000_0010
	HEADERINALLVIEWS 0x0200_0000
	HIDELABELS 0x0002_0000
	INFOTIP 0x0000_0400
	JUSTIFYCOLUMNS 0x0020_0000
	LABELTIP 0x0000_4000
	MULTIWORKAREAS 0x0000_2000
	ONECLICKACTIVATE 0x0000_0040
	REGIONAL 0x0000_0200
	SIMPLESELECT 0x0010_0000
	SINGLEROW 0x0004_0000
	SNAPTOGRID 0x0008_0000
	SUBITEMIMAGES 0x0000_0002
	TRACKSELECT 0x0000_0008
	TRANSPARENTBKGND 0x0040_0000
	TRANSPARENTSHADOWTEXT 0x0080_0000
	TWOCLICKACTIVATE 0x0000_0080
	UNDERLINECOLD 0x000_01000
	UNDERLINEHOT 0x0000_0800
}

const_bitflag! { LVSICF: u32;
	/// [`LvmSetItemCount`](crate::msg::LvmSetItemCount) `behavior` (`u32`).
	=>
	NOINVALIDATEALL 0x0000_0001
	NOSCROLL 0x0000_0002
}

const_bitflag! { LVTVIF: u32;
	/// [`LVTILEVIEWINFO`](crate::LVTILEVIEWINFO) `dwFlags` (`u32`).
	=>
	AUTOSIZE 0x0000_0000
	FIXEDWIDTH 0x0000_0001
	FIXEDHEIGHT 0x0000_0002
	FIXEDSIZE 0x0000_0003
	EXTENDED 0x0000_0004
}

const_bitflag! { LVTVIM: u32;
	/// [`LVTILEVIEWINFO`](crate::LVTILEVIEWINFO) `dwMask` (`u32`).
	=>
	TILESIZE 0x0000_0001
	COLUMNS 0x0000_0002
	LABELMARGIN 0x0000_0004
}

const_ws! { LWS;
	/// SysLink control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/syslink-control-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	/// The background mix mode is transparent.
	TRANSPARENT 0x0001
	/// When the link has keyboard focus and the user presses Enter the
	/// keystroke is ignored by the control and passed to the host dialog box.
	IGNORERETURN 0x0002
	/// If the text contains an ampersand it is treated as a literal character
	/// rather than the prefix to a shortcut key.
	NOPREFIX 0x0004
	/// The link is displayed in the current visual style.
	USEVISUALSTYLE 0x0008
	/// An `NM_CUSTOMTEXT` notification is sent when the control is drawn so
	/// that the application can supply text dynamically.
	USECUSTOMTEXT 0x0010
	/// The text is right-justified.
	RIGHT 0x0020
}

const_bitflag! { MCGIF: u32;
	=>
	DATE 0x0000_0001
	RECT 0x0000_0002
	NAME 0x0000_0004
}

const_ordinary! { MCGIP: u32;
	/// [`MCGRIDINFO`](https://learn.microsoft.com/en-us/windows/win32/api/commctrl/ns-commctrl-mcgridinfo)
	/// `dwPart` (`u32`).
	=>
	CALENDARCONTROL 0
	NEXT 1
	PREV 2
	FOOTER 3
	CALENDAR 4
	CALENDARHEADER 5
	CALENDARBODY 6
	CALENDARROW 7
	CALENDARCELL 8
}

const_bitflag! { MCHT: u32;
	/// [`MCHITTESTINFO`](crate::MCHITTESTINFO) `uHit` (`u32`).
	=>
	TITLE 0x0001_0000
	CALENDAR 0x0002_0000
	TODAYLINK 0x0003_0000
	CALENDARCONTROL 0x0010_0000
	NEXT 0x0100_0000
	PREV 0x0200_0000
	NOWHERE 0x0000_0000
	TITLEBK MCHT::TITLE.0
	TITLEMONTH MCHT::TITLE.0 | 0x0001
	TITLEYEAR MCHT::TITLE.0 | 0x0002
	TITLEBTNNEXT MCHT::TITLE.0 | MCHT::NEXT.0 | 0x0003
	TITLEBTNPREV MCHT::TITLE.0 | MCHT::PREV.0 | 0x0003
	CALENDARBK MCHT::CALENDAR.0
	CALENDARDATE MCHT::CALENDAR.0 | 0x0001
	CALENDARDATENEXT MCHT::CALENDARDATE.0 | MCHT::NEXT.0
	CALENDARDATEPREV MCHT::CALENDARDATE.0 | MCHT::PREV.0
	CALENDARDAY MCHT::CALENDAR.0 | 0x0002
	CALENDARWEEKNUM MCHT::CALENDAR.0 | 0x0003
	CALENDARDATEMIN MCHT::CALENDAR.0 | 0x0004
	CALENDARDATEMAX MCHT::CALENDAR.0 | 0x0005
}

const_ordinary! { MCMV: u32;
	/// [`NMVIEWCHANGE`](crate::NMVIEWCHANGE) `dwOldView` and `dwNewView` (`u32`).
	=>
	MONTH 0
	YEAR 1
	DECADE 2
	CENTURY 3
}

const_ws! { MCS;
	/// Month calendar control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/month-calendar-control-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	DAYSTATE 0x0001
	MULTISELECT 0x0002
	WEEKNUMBERS 0x0004
	NOTODAYCIRCLE 0x0008
	NOTODAY 0x0010
	NOTRAILINGDATES 0x0040
	SHORTDAYSOFWEEK 0x0080
	NOSELCHANGEONNAV 0x0100
}

const_ordinary! { MCSC: u8;
	/// [`DtmGetMcColor`](crate::msg::DtmGetMcColor) color (`u8`).
	=>
	BACKGROUND 0
	TEXT 1
	TITLEBK 2
	TITLETEXT 3
	MONTHBK 4
	TRAILINGTEXT 5
}

const_ordinary! { NM: i32;
	/// Common control notification codes (`i32`).
	///
	/// The [general](https://learn.microsoft.com/en-us/windows/win32/controls/common-control-reference#notifications)
	/// codes have `NM` prefix, but the specific control codes have their
	/// prefixes further added:
	///
	/// * [button](https://learn.microsoft.com/en-us/windows/win32/controls/bumper-button-control-reference-notifications) – `BCN`
	/// * [date and time picker](https://learn.microsoft.com/en-us/windows/win32/controls/bumper-date-and-time-picker-control-reference-notifications) – `DTN`
	/// * [header](https://learn.microsoft.com/en-us/windows/win32/controls/bumper-header-control-reference-notifications) – `HDN`
	/// * [IP address](https://learn.microsoft.com/en-us/windows/win32/controls/bumper-ip-address-control-reference-notifications) – `IPN`
	/// * [list view](https://learn.microsoft.com/en-us/windows/win32/controls/bumper-list-view-control-reference-notifications) – `LVN`
	/// * [month calendar](https://learn.microsoft.com/en-us/windows/win32/controls/bumper-month-calendar-control-reference-notifications) – `MCN`
	/// * [property sheet](https://learn.microsoft.com/en-us/windows/win32/controls/bumper-property-sheets-reference-notifications) – `PSN`
	/// * [rebar](https://learn.microsoft.com/en-us/windows/win32/controls/bumper-rebar-control-reference-notifications) – `RBN`
	/// * [status bar](https://learn.microsoft.com/en-us/windows/win32/controls/bumper-status-bars-reference-notifications) – `SBN`
	/// * [toolbar](https://learn.microsoft.com/en-us/windows/win32/controls/bumper-toolbar-control-reference-notifications) – `TBN`
	/// * [tab](https://learn.microsoft.com/en-us/windows/win32/controls/bumper-tab-control-reference-notifications) – `TCN`
	/// * [trackbar](https://learn.microsoft.com/en-us/windows/win32/controls/bumper-trackbar-control-reference-notifications) – `TRBN`
	/// * [tree view](https://learn.microsoft.com/en-us/windows/win32/controls/bumper-tree-view-control-reference-notifications) – `TVN`
	/// * [up-down](https://learn.microsoft.com/en-us/windows/win32/controls/bumper-up-down-control-reference-notifications) – `UDN`
	=>
	OUTOFMEMORY NM_FIRST - 1
	CLICK NM_FIRST - 2
	DBLCLK NM_FIRST - 3
	RETURN NM_FIRST - 4
	RCLICK NM_FIRST - 5
	RDBLCLK NM_FIRST - 6
	SETFOCUS NM_FIRST - 7
	KILLFOCUS NM_FIRST - 8
	CUSTOMDRAW NM_FIRST - 12
	HOVER NM_FIRST - 13
	NCHITTEST NM_FIRST - 14
	KEYDOWN NM_FIRST - 15
	RELEASEDCAPTURE NM_FIRST - 16
	SETCURSOR NM_FIRST - 17
	CHAR NM_FIRST - 18
	TOOLTIPSCREATED NM_FIRST - 19
	LDOWN NM_FIRST - 20
	RDOWN NM_FIRST - 21
	THEMECHANGED NM_FIRST - 22

	BCN_HOTITEMCHANGE BCN_FIRST + 0x0001
	BCN_DROPDOWN BCN_FIRST + 0x0002

	DTN_CLOSEUP DTN_FIRST2
	DTN_DATETIMECHANGE DTN_FIRST2 - 6
	DTN_DROPDOWN DTN_FIRST2 - 1
	DTN_FORMAT DTN_FIRST - 3
	DTN_FORMATQUERY DTN_FIRST - 2
	DTN_USERSTRING DTN_FIRST - 5
	DTN_WMKEYDOWN DTN_FIRST - 4

	HDN_GETDISPINFO HDN_FIRST - 29
	HDN_TRACK HDN_FIRST - 28
	HDN_ENDTRACK HDN_FIRST - 27
	HDN_BEGINTRACK HDN_FIRST - 26
	HDN_DIVIDERDBLCLICK HDN_FIRST - 25
	HDN_ITEMDBLCLICK HDN_FIRST - 23
	HDN_ITEMCLICK HDN_FIRST - 22
	HDN_ITEMCHANGED HDN_FIRST - 21
	HDN_ITEMCHANGING HDN_FIRST - 20
	HDN_OVERFLOWCLICK HDN_FIRST - 19
	HDN_DROPDOWN HDN_FIRST - 18
	HDN_ITEMKEYDOWN HDN_FIRST - 17
	HDN_ITEMSTATEICONCLICK HDN_FIRST - 16
	HDN_ENDFILTEREDIT HDN_FIRST - 15
	HDN_BEGINFILTEREDIT HDN_FIRST - 14
	HDN_FILTERBTNCLICK HDN_FIRST - 13
	HDN_FILTERCHANGE HDN_FIRST - 12
	HDN_ENDDRAG HDN_FIRST - 11
	HDN_BEGINDRAG HDN_FIRST - 10

	IPN_FIELDCHANGED IPN_FIRST - 0

	LVN_ITEMCHANGING LVN_FIRST - 0
	LVN_ITEMCHANGED LVN_FIRST - 1
	LVN_INSERTITEM LVN_FIRST - 2
	LVN_DELETEITEM LVN_FIRST - 3
	LVN_DELETEALLITEMS LVN_FIRST - 4
	LVN_BEGINLABELEDIT LVN_FIRST - 75
	LVN_ENDLABELEDIT LVN_FIRST - 76
	LVN_COLUMNCLICK LVN_FIRST - 8
	LVN_BEGINDRAG LVN_FIRST - 9
	LVN_BEGINRDRAG LVN_FIRST - 11
	LVN_ODCACHEHINT LVN_FIRST - 13
	LVN_ODFINDITEM LVN_FIRST - 79
	LVN_ITEMACTIVATE LVN_FIRST - 14
	LVN_ODSTATECHANGED LVN_FIRST - 15
	LVN_HOTTRACK LVN_FIRST - 21
	LVN_GETDISPINFO LVN_FIRST - 77
	LVN_SETDISPINFO LVN_FIRST - 78
	LVN_KEYDOWN LVN_FIRST - 55
	LVN_MARQUEEBEGIN LVN_FIRST - 56
	LVN_GETINFOTIP LVN_FIRST - 58
	LVN_INCREMENTALSEARCH LVN_FIRST - 63
	LVN_COLUMNDROPDOWN LVN_FIRST - 64
	LVN_COLUMNOVERFLOWCLICK LVN_FIRST - 66
	LVN_BEGINSCROLL LVN_FIRST - 80
	LVN_ENDSCROLL LVN_FIRST - 81
	LVN_LINKCLICK LVN_FIRST - 84
	LVN_GETEMPTYMARKUP LVN_FIRST - 87

	MCN_SELECT MCN_FIRST
	MCN_GETDAYSTATE MCN_FIRST - 1
	MCN_SELCHANGE MCN_FIRST - 3
	MCN_VIEWCHANGE MCN_FIRST - 4

	PSN_SETACTIVE PSN_FIRST - 0
	PSN_KILLACTIVE PSN_FIRST - 1
	PSN_APPLY PSN_FIRST - 2
	PSN_RESET PSN_FIRST - 3
	PSN_HELP PSN_FIRST - 5
	PSN_WIZBACK PSN_FIRST - 6
	PSN_WIZNEXT PSN_FIRST - 7
	PSN_WIZFINISH PSN_FIRST - 8
	PSN_QUERYCANCEL PSN_FIRST - 9
	PSN_GETOBJECT PSN_FIRST - 10
	PSN_TRANSLATEACCELERATOR PSN_FIRST - 12
	PSN_QUERYINITIALFOCUS PSN_FIRST - 13

	RBN_HEIGHTCHANGE RBN_FIRST - 0
	RBN_GETOBJECT RBN_FIRST - 1
	RBN_LAYOUTCHANGED RBN_FIRST - 2
	RBN_AUTOSIZE RBN_FIRST - 3
	RBN_BEGINDRAG RBN_FIRST - 4
	RBN_ENDDRAG RBN_FIRST - 5
	RBN_DELETINGBAND RBN_FIRST - 6
	RBN_DELETEDBAND RBN_FIRST - 7
	RBN_CHILDSIZE RBN_FIRST - 8
	RBN_CHEVRONPUSHED RBN_FIRST - 10
	RBN_SPLITTERDRAG RBN_FIRST - 11
	RBN_MINMAX RBN_FIRST - 21
	RBN_AUTOBREAK RBN_FIRST - 22

	SBN_SIMPLEMODECHANGE SBN_FIRST - 0

	TBN_BEGINADJUST TBN_FIRST - 3
	TBN_BEGINDRAG TBN_FIRST - 1
	TBN_CUSTHELP TBN_FIRST - 9
	TBN_DELETINGBUTTON TBN_FIRST - 15
	TBN_DRAGOUT TBN_FIRST - 14
	TBN_DRAGOVER TBN_FIRST - 27
	TBN_DROPDOWN TBN_FIRST - 10
	TBN_DUPACCELERATOR TBN_FIRST - 25
	TBN_ENDADJUST TBN_FIRST - 4
	TBN_ENDDRAG TBN_FIRST - 2
	TBN_GETBUTTONINFO TBN_FIRST - 20
	TBN_GETDISPINFO TBN_FIRST - 17
	TBN_GETINFOTIP TBN_FIRST - 19
	TBN_GETOBJECT TBN_FIRST - 12
	TBN_HOTITEMCHANGE TBN_FIRST - 13
	TBN_INITCUSTOMIZE TBN_FIRST - 23
	TBN_MAPACCELERATOR TBN_FIRST - 28
	TBN_QUERYDELETE TBN_FIRST - 7
	TBN_QUERYINSERT TBN_FIRST - 6
	TBN_RESET TBN_FIRST - 5
	TBN_RESTORE TBN_FIRST - 21
	TBN_SAVE TBN_FIRST - 22
	TBN_TOOLBARCHANGE TBN_FIRST - 8
	TBN_WRAPACCELERATOR TBN_FIRST - 26
	TBN_WRAPHOTITEM TBN_FIRST - 24

	TCN_FOCUSCHANGE TCN_FIRST - 4
	TCN_GETOBJECT TCN_FIRST - 3
	TCN_KEYDOWN TCN_FIRST - 0
	TCN_SELCHANGE TCN_FIRST - 1
	TCN_SELCHANGING TCN_FIRST - 2

	TRBN_THUMBPOSCHANGING TRBN_FIRST - 1

	TVN_SELCHANGING TVN_FIRST - 50
	TVN_SELCHANGED TVN_FIRST - 51
	TVN_GETDISPINFO TVN_FIRST - 52
	TVN_SETDISPINFO TVN_FIRST - 53
	TVN_ITEMEXPANDING TVN_FIRST - 54
	TVN_ITEMEXPANDED TVN_FIRST - 55
	TVN_BEGINDRAG TVN_FIRST - 56
	TVN_BEGINRDRAG TVN_FIRST - 57
	TVN_DELETEITEM TVN_FIRST - 58
	TVN_BEGINLABELEDIT TVN_FIRST - 59
	TVN_ENDLABELEDIT TVN_FIRST - 60
	TVN_KEYDOWN TVN_FIRST - 12
	TVN_GETINFOTIP TVN_FIRST - 14
	TVN_SINGLEEXPAND TVN_FIRST - 15
	TVN_ITEMCHANGING TVN_FIRST - 17
	TVN_ITEMCHANGED TVN_FIRST - 19
	TVN_ASYNCDRAW TVN_FIRST - 20

	UDN_DELTAPOS UDN_FIRST - 1
}

const_ws! { PBS;
	/// Progress bar control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/progress-bar-control-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	SMOOTH 0x01
	VERTICAL 0x04
	MARQUEE 0x08
	SMOOTHREVERSE 0x10
}

const_ordinary! { PBST: u32;
	/// Progress bar
	/// [states](https://learn.microsoft.com/en-us/windows/win32/controls/pbm-setstate)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	NORMAL 0x0001
	ERROR 0x0002
	PAUSED 0x0003
}

const_ordinary! { PSBTN: u32;
	/// [`PsmPressButton`](crate::msg::PsmPressButton) `index` (`u32`).
	=>
	BACK 0
	NEXT 1
	FINISH 2
	OK 3
	APPLYNOW 4
	CANCEL 5
	HELP 6
}

const_ordinary! { PSCB: u32;
	/// [`PFNPROPSHEETCALLBACK`](crate::PFNPROPSHEETCALLBACK) message codes
	/// (`u32`).
	=>
	INITIALIZED 1
	PRECREATE 2
	BUTTONPRESSED 3
}

const_bitflag! { PSH: u32;
	/// [`PROPSHEETHEADER`](crate::PROPSHEETHEADER) `dwFlags` (`u32`).
	=>
	DEFAULT 0x0000_0000
	PROPTITLE 0x0000_0001
	USEHICON 0x0000_0002
	USEICONID 0x0000_0004
	PROPSHEETPAGE 0x0000_0008
	WIZARDHASFINISH 0x0000_0010
	WIZARD 0x0000_0020
	USEPSTARTPAGE 0x0000_0040
	NOAPPLYNOW 0x0000_0080
	USECALLBACK 0x0000_0100
	HASHELP 0x0000_0200
	MODELESS 0x0000_0400
	RTLREADING 0x0000_0800
	WIZARDCONTEXTHELP 0x0000_1000
	WIZARD97 0x0100_0000
	WATERMARK 0x0000_8000
	USEHBMWATERMARK 0x0001_0000
	USEHPLWATERMARK 0x0002_0000
	STRETCHWATERMARK 0x0004_0000
	HEADER 0x0008_0000
	USEHBMHEADER 0x0010_0000
	USEPAGELANG 0x0020_0000
	WIZARD_LITE 0x0040_0000
	NOCONTEXTHELP 0x0200_0000
	AEROWIZARD 0x0000_4000
	RESIZABLE 0x0400_0000
	HEADERBITMAP 0x0800_0000
	NOMARGIN 0x1000_0000
}

const_ordinary! { PSNRET: u32;
	/// [`PSN_APPLY`](crate::prelude::GuiEventsPropSheetPage::psn_apply) return
	/// type (`u32`).
	=>
	/// Changes made to this page are valid and have been applied. If all pages
	/// return this, the property sheet can be destroyed.
	NOERROR 0
	/// The property sheet will not be destroyed, and focus will be returned to
	/// this page.
	INVALID 1
	/// The property sheet will not be destroyed, and focus will be returned to
	/// the page that had focus when the button was pressed.
	INVALID_NOCHANGEPAGE 2
	MESSAGEHANDLED 3
}

const_bitflag! { PSP: u32;
	/// [`PROPSHEETPAGE`](crate::PROPSHEETPAGE) `dwFlags` (`u32`).
	=>
	DEFAULT 0x0000_0000
	DLGINDIRECT 0x0000_0001
	USEHICON 0x0000_0002
	USEICONID 0x0000_0004
	USETITLE 0x0000_0008
	RTLREADING 0x0000_0010
	HASHELP 0x0000_0020
	USEREFPARENT 0x0000_0040
	USECALLBACK 0x0000_0080
	PREMATURE 0x0000_0400
	HIDEHEADER 0x0000_0800
	USEHEADERTITLE 0x0000_1000
	USEHEADERSUBTITLE 0x0000_2000
	USEFUSIONCONTEXT 0x0000_4000
}

const_bitflag! { PSWIZB: u32;
	/// [`PsmEnableWizButtons`](crate::msg::PsmEnableWizButtons),
	/// [`PsmSetButtonText`](crate::msg::PsmSetButtonText),
	/// [`PsmSetWizButtons`](crate::msg::PsmSetWizButtons) and
	/// [`PsmShowWizButtons`](crate::msg::PsmShowWizButtons) buttons (`u32`).
	=>
	BACK 0x0000_0001
	NEXT 0x0000_0002
	FINISH 0x0000_0004
	DISABLEDFINISH 0x0000_0008
	CANCEL 0x0000_0010
}

const_ordinary! { PSWIZBF: u32;
	/// [`PsmSetWizButtons`](crate::msg::PsmSetWizButtons) `elev_icon` (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	ELEVATIONREQUIRED 0x0000_0001
}

const_ws! { RBS;
	/// Rebar control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/rebar-control-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	TOOLTIPS 0x0000_0100
	VARHEIGHT 0x0000_0200
	BANDBORDERS 0x0000_0400
	FIXEDORDER 0x0000_0800
	REGISTERDROP 0x000_01000
	AUTOSIZE 0x0000_2000
	VERTICALGRIPPER 0x0000_4000
	DBLCLKTOGGLE 0x0000_8000
}

const_ws! { SBARS;
	/// Status bar control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/status-bar-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	SIZEGRIP 0x0100
	TOOLTIPS 0x0800
}

const_ordinary! { SBT: u16;
	/// [`SbGetText`](crate::msg::SbGetText),
	/// [`SbGetTextLength`](crate::msg::SbGetTextLength) and
	/// [`SbSetText`](crate::msg::SbSetText) drawing operation (`u16`).
	=>
	BORDER 0
	OWNERDRAW 0x1000
	NOBORDERS 0x0100
	POPOUT 0x0200
	RTLREADING 0x0400
	NOTABPARSING 0x0800
}

const_ordinary! { TB: i32;
	/// [`NMTRBTHUMBPOSCHANGING`](crate::NMTRBTHUMBPOSCHANGING) `nReason`
	/// (`i32`).
	=>
	LINEUP 0
	LINEDOWN 1
	PAGEUP 2
	PAGEDOWN 3
	THUMBPOSITION 4
	THUMBTRACK 5
	TOP 6
	BOTTOM 7
	ENDTRACK 8
}

const_bitflag! { TBBF: u32;
	/// [`TbGetBitmapFlags`](crate::msg::TbGetBitmapFlags) return value (`u32`).
	=>
	LARGE 0x0001
}

const_bitflag! { TBIF: u32;
	/// [`TBBUTTONINFO`](crate::TBBUTTONINFO) `dwFlags` (`u32`).
	=>
	IMAGE 0x0000_0001
	TEXT 0x0000_0002
	STATE 0x0000_0004
	STYLE 0x0000_0008
	LPARAM 0x0000_0010
	COMMAND 0x0000_0020
	SIZE 0x0000_0040
	BYINDEX 0x8000_0000
}

const_ordinary! { TBIMHT: u32;
	/// [`TBINSERTMARK`](crate::TBINSERTMARK) `dwFlags` (`u32`).
	=>
	/// Originally just a zero, no actual flag definition.
	BEFORE 0x0000_0000
	AFTER 0x0000_0001
	BACKGROUND 0x0000_0002
}

const_bitflag! { TBMF: u32;
	/// [`TBMETRICS`](crate::TBMETRICS) `dwMask` (`u32`).
	=>
	PAD 0x0000_0001
	BARPAD 0x0000_0002
	BUTTONSPACING 0x0000_0004
}

const_ws! { TBS;
	/// Trackbar control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/trackbar-control-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	AUTOTICKS 0x0001
	VERT 0x0002
	HORZ 0x0000
	TOP 0x0004
	BOTTOM 0x0000
	LEFT 0x0004
	RIGHT 0x0000
	BOTH 0x0008
	NOTICKS 0x0010
	ENABLESELRANGE 0x0020
	FIXEDLENGTH 0x0040
	NOTHUMB 0x0080
	TOOLTIPS 0x0100
	REVERSED 0x0200
	DOWNISLEFT 0x0400
	NOTIFYBEFOREMOVE 0x0800
	TRANSPARENTBKGND 0x1000
}

const_bitflag! { TBSTATE: u8;
	/// Toolbar button
	/// [states](https://learn.microsoft.com/en-us/windows/win32/controls/toolbar-button-states)
	/// (`u8`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	CHECKED 0x01
	PRESSED 0x02
	ENABLED 0x04
	HIDDEN 0x08
	INDETERMINATE 0x10
	WRAP 0x20
	ELLIPSES 0x40
	MARKED 0x80
}

const_wsex! { TBSTYLE_EX;
	/// Extended toolbar control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/toolbar-extended-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	DRAWDDARROWS 0x0000_0001
	MIXEDBUTTONS 0x0000_0008
	HIDECLIPPEDBUTTONS 0x0000_0010
	MULTICOLUMN 0x0000_0002
	VERTICAL 0x0000_0004
	DOUBLEBUFFER 0x0000_0080
}

const_ordinary! { TBTS: u8;
	/// [`TbmSetTipSide`](crate::msg::TbmSetTipSide) `location` (`u8`).
	=>
	TOP 0
	LEFT 1
	BOTTOM 2
	RIGHT 3
}

const_ordinary! { TCHT: u32;
	/// [`TCHITTESTINFO`](crate::TCHITTESTINFO) `flags` (`u32`).
	=>
	NOWHERE 0x0001
	ONITEMICON 0x0002
	ONITEMLABEL 0x0004
	ONITEM TCHT::ONITEMICON.0 | TCHT::ONITEMLABEL.0
}

const_bitflag! { TCIF: u32;
	/// [`TCITEM`](crate::TCITEM) `mask` (`u32`).
	=>
	TEXT 0x0001
	IMAGE 0x0002
	RTLREADING 0x0004
	PARAM 0x0008
	STATE 0x0010
}

const_bitflag! { TCIS: u32;
	/// Tab control item
	/// [states](https://learn.microsoft.com/en-us/windows/win32/controls/tab-control-item-states)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	BUTTONPRESSED 0x0001
	HIGHLIGHTED 0x0002
}

const_ws! { TCS;
	/// Tab control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/tab-control-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	SCROLLOPPOSITE 0x0001
	BOTTOM 0x0002
	RIGHT 0x0002
	MULTISELECT 0x0004
	FLATBUTTONS 0x0008
	FORCEICONLEFT 0x0010
	FORCELABELLEFT 0x0020
	HOTTRACK 0x0040
	VERTICAL 0x0080
	TABS 0x0000
	BUTTONS 0x0100
	SINGLELINE 0x0000
	MULTILINE 0x0200
	RIGHTJUSTIFY 0x0000
	FIXEDWIDTH 0x0400
	RAGGEDRIGHT 0x0800
	FOCUSONBUTTONDOWN 0x1000
	OWNERDRAWFIXED 0x2000
	TOOLTIPS 0x4000
	FOCUSNEVER 0x8000
}

const_wsex! { TCS_EX;
	/// Extended tab control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/tab-control-extended-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	FLATSEPARATORS 0x0000_0001
	REGISTERDROP 0x0000_0002
}

const_ordinary! { TD_ICON: u16;
	/// [`HWND::TaskDialog`](crate::HWND::TaskDialog) `pszIcon` and
	/// [`IconIdTd`](crate::IconIdTd) `Td` (`u16`).
	///
	/// Originally has `TD` prefix and `ICON` suffix.
	=>
	/// An exclamation-point icon appears in the task dialog.
	WARNING 0xffff
	/// A stop-sign icon appears in the task dialog.
	ERROR 0xfffe
	/// An icon consisting of a lowercase letter i in a circle appears in the
	/// task dialog.
	INFORMATION 0xfffd
	/// A security shield icon appears in the task dialog.
	SHIELD 0xfffc
}

const_bitflag! { TDCBF: i32;
	/// [`HWND::TaskDialog`](crate::HWND::TaskDialog) and
	/// [`TASKDIALOGCONFIG`](crate::TASKDIALOGCONFIG) `dwCommonButtons` (`i32`).
	///
	/// Originally has `TDCBF` prefix and `BUTTON` suffix.
	=>
	OK 0x0001
	YES 0x0002
	NO 0x0004
	CANCEL 0x0008
	RETRY 0x0010
	CLOSE 0x0020
}

const_bitflag! { TDF: i32;
	/// [`TASKDIALOGCONFIG`](crate::TASKDIALOGCONFIG) `dwFlags` (`i32`).
	///
	/// Some constants are set internally, not being publicly available.
	=>
	ENABLE_HYPERLINKS 0x0001
	ALLOW_DIALOG_CANCELLATION 0x0008
	USE_COMMAND_LINKS 0x0010
	USE_COMMAND_LINKS_NO_ICON 0x0020
	EXPAND_FOOTER_AREA 0x0040
	EXPANDED_BY_DEFAULT 0x0080
	VERIFICATION_FLAG_CHECKED 0x0100
	SHOW_PROGRESS_BAR 0x0200
	SHOW_MARQUEE_PROGRESS_BAR 0x0400
	CALLBACK_TIMER 0x0800
	POSITION_RELATIVE_TO_WINDOW 0x1000
	RTL_LAYOUT 0x2000
	NO_DEFAULT_RADIO_BUTTON 0x4000
	CAN_BE_MINIMIZED 0x8000
	NO_SET_FOREGROUND 0x0001_0000
	SIZE_TO_CONTENT 0x0100_0000
}

const_ordinary! { TDN: u32;
	/// [`PFTASKDIALOGCALLBACK`](crate::PFTASKDIALOGCALLBACK) `msg` (`u32`).
	=>
	CREATED 0
	NAVIGATED 1
	BUTTON_CLICKED 2
	HYPERLINK_CLICKED 3
	TIMER 4
	DESTROYED 5
	RADIO_BUTTON_CLICKED 6
	DIALOG_CONSTRUCTED 7
	VERIFICATION_CLICKED 8
	HELP 9
	EXPANDO_BUTTON_CLICKED 10
}

const_ordinary! { TTI: i32;
	/// [`EDITBALLOONTIP`](crate::EDITBALLOONTIP) ttiIcon (`i32`).
	=>
	ERROR 3
	INFO 1
	NONE 0
	WARNING 2
	INFO_LARGE 4
	WARNING_LARGE 5
	ERROR_LARGE 6
}

const_ordinary! { TVC: u32;
	/// [`NMTREEVIEW`](crate::NMTREEVIEW) `action` (`u32`).
	=>
	UNKNOWN 0x0000
	BYMOUSE 0x0001
	BYKEYBOARD 0x0002
}

const_ordinary! { TVE: u32;
	/// [`TvmExpand`](crate::msg::TvmExpand) `action` (`u32`).
	=>
	COLLAPSE 0x0001
	EXPAND 0x0002
	TOGGLE 0x0003
	EXPANDPARTIAL 0x4000
	COLLAPSERESET 0x8000
}

const_ordinary! { TVGN: u32;
	/// [`TvmGetNextItem`](crate::msg::TvmGetNextItem) `which` (`u32`).
	=>
	ROOT 0x0000
	NEXT 0x0001
	PREVIOUS 0x0002
	PARENT 0x0003
	CHILD 0x0004
	FIRSTVISIBLE 0x0005
	NEXTVISIBLE 0x0006
	PREVIOUSVISIBLE 0x0007
	DROPHILITE 0x0008
	CARET 0x0009
	LASTVISIBLE 0x000a
	NEXTSELECTED 0x000b
	/// Originally has no `TVGN` prefix.
	TVSI_NOSINGLEEXPAND 0x8000
}

const_bitflag! { TVHT: u32;
	/// [`TVHITTESTINFO`](crate::TVHITTESTINFO) `flags` (`u32`).
	=>
	NOWHERE 0x0001
	ONITEMICON 0x0002
	ONITEMLABEL 0x0004
	ONITEM TVHT::ONITEMICON.0 | TVHT::ONITEMLABEL.0 | TVHT::ONITEMSTATEICON.0
	ONITEMINDENT 0x0008
	ONITEMBUTTON 0x0010
	ONITEMRIGHT 0x0020
	ONITEMSTATEICON 0x0040
	ABOVE 0x0100
	BELOW 0x0200
	TORIGHT 0x0400
	TOLEFT 0x0800
}

const_ordinary! { TVI: isize;
	/// [`TVINSERTSTRUCT`](crate::TVINSERTSTRUCT) `hInsertAfter` (`isize`).
	=>
	ROOT -0x10000
	FIRST -0x0ffff
	LAST -0x0fffe
	SORT -0x0fffd
}

const_bitflag! { TVIF: u32;
	/// [`TVITEM`](crate::TVITEM) `mask` (`u32`).
	=>
	TEXT 0x0001
	IMAGE 0x0002
	PARAM 0x0004
	STATE 0x0008
	HANDLE 0x0010
	SELECTEDIMAGE 0x0020
	CHILDREN 0x0040
	INTEGRAL 0x0080
	STATEEX 0x0100
	EXPANDEDIMAGE 0x0200
}

const_bitflag! { TVIS: u32;
	/// Tree view item
	/// [states](https://learn.microsoft.com/en-us/windows/win32/controls/tree-view-control-item-states)
	/// (`u32`)
	=>
	/// None of the actual values (zero).
	NoValue 0
	SELECTED 0x0002
	CUT 0x0004
	DROPHILITED 0x0008
	BOLD 0x0010
	EXPANDED 0x0020
	EXPANDEDONCE 0x0040
	EXPANDPARTIAL 0x0080
	OVERLAYMASK 0x0f00
	STATEIMAGEMASK 0xf000
	USERMASK 0xf000
}

const_bitflag! { TVIS_EX: u32;
	/// [`TVITEMEX`](crate::TVITEMEX) `uStateEx` (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	DISABLED 0x0002
	FLAT 0x0001
	/// This value is not declared in any header, it may not be accurate.
	HWND 0x0000
}

const_bitflag! { TVSBF: u32;
	/// [`TvmSetBorder`](crate::msg::TvmSetBorder) `action` (`u32`).
	=>
	XBORDER 0x0000_0001
	YBORDER 0x0000_0002
}

const_ws! { TVS;
	/// Tree view control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/tree-view-control-window-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	HASBUTTONS 0x0001
	HASLINES 0x0002
	LINESATROOT 0x0004
	EDITLABELS 0x0008
	DISABLEDRAGDROP 0x0010
	SHOWSELALWAYS 0x0020
	RTLREADING 0x0040
	NOTOOLTIPS 0x0080
	CHECKBOXES 0x0100
	TRACKSELECT 0x0200
	SINGLEEXPAND 0x0400
	INFOTIP 0x0800
	FULLROWSELECT 0x1000
	NOSCROLL 0x2000
	NONEVENHEIGHT 0x4000
	NOHSCROLL 0x8000
}

const_wsex! { TVS_EX;
	/// Extended tree view control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/tree-view-control-window-extended-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	NOSINGLECOLLAPSE 0x0001
	MULTISELECT 0x0002
	DOUBLEBUFFER 0x0004
	NOINDENTSTATE 0x0008
	RICHTOOLTIP 0x0010
	AUTOHSCROLL 0x0020
	FADEINOUTEXPANDOS 0x0040
	PARTIALCHECKBOXES 0x0080
	EXCLUSIONCHECKBOXES 0x0100
	DIMMEDCHECKBOXES 0x0200
	DRAWIMAGEASYNC 0x0400
}

const_ordinary! { TVSIL: u8;
	/// [`TvmGetImageList`](crate::msg::TvmGetImageList) and
	/// [`TvmSetImageList`](crate::msg::TvmSetImageList) `kind`.
	=>
	NORMAL 0
	STATE 2
}

const_ws! { UDS;
	/// Up-down control
	/// [styles](https://learn.microsoft.com/en-us/windows/win32/controls/up-down-control-styles)
	/// (`u32`).
	=>
	/// None of the actual values (zero).
	NoValue 0
	/// Causes the position to "wrap" if it is incremented or decremented beyond
	/// the ending or beginning of the range.
	WRAP 0x0001
	/// Causes the up-down control to set the text of the buddy window (using
	/// the [`WM_SETTEXT`](crate::msg::WmSetText) message) when the position
	/// changes. The text consists of the position formatted as a decimal or
	/// hexadecimal string.
	SETBUDDYINT 0x0002
	/// Positions the up-down control next to the right edge of the buddy
	/// window. The width of the buddy window is decreased to accommodate the
	/// width of the up-down control.
	ALIGNRIGHT 0x0004
	/// Positions the up-down control next to the left edge of the buddy window.
	/// The buddy window is moved to the right, and its width is decreased to
	/// accommodate the width of the up-down control.
	ALIGNLEFT 0x0008
	/// Automatically selects the previous window in the z-order as the up-down
	/// control's buddy window.
	AUTOBUDDY 0x0010
	/// Causes the up-down control to increment and decrement the position when
	/// the UP ARROW and DOWN ARROW keys are pressed.
	ARROWKEYS 0x0020
	/// Causes the up-down control's arrows to point left and right instead of
	/// up and down.
	HORZ 0x0040
	/// Does not insert a thousands separator between every three decimal
	/// digits.
	NOTHOUSANDS 0x0080
	/// Causes the control to exhibit "hot tracking" behavior. That is, it
	/// highlights the UP ARROW and DOWN ARROW on the control as the pointer
	/// passes over them.
	HOTTRACK 0x0100
}

const_ordinary! { VK_DIR: u16;
	/// [`LVFINDINFO`](crate::LVFINDINFO) `vkDirection` (`u16`).
	=>
	PRIOR 0x21
	NEXT 0x22
	END 0x23
	HOME 0x24
	LEFT 0x25
	UP 0x26
	RIGHT 0x27
	DOWN 0x28
}

const_values_pub! { WM;
	BCM_GETIDEALSIZE BCM_FIRST + 0x0001
	BCM_SETIMAGELIST BCM_FIRST + 0x0002
	BCM_GETIMAGELIST BCM_FIRST + 0x0003
	BCM_SETTEXTMARGIN BCM_FIRST + 0x0004
	BCM_GETTEXTMARGIN BCM_FIRST + 0x0005
	BCM_SETDROPDOWNSTATE BCM_FIRST + 0x0006
	BCM_SETSPLITINFO BCM_FIRST + 0x0007
	BCM_GETSPLITINFO BCM_FIRST + 0x0008
	BCM_SETNOTE BCM_FIRST + 0x0009
	BCM_GETNOTE BCM_FIRST + 0x000a
	BCM_GETNOTELENGTH BCM_FIRST + 0x000b
	BCM_SETSHIELD BCM_FIRST + 0x000c

	CB_SETMINVISIBLE CB_FIRST + 1
	CB_GETMINVISIBLE CB_FIRST + 2
	CB_SETCUEBANNER CB_FIRST + 3
	CB_GETCUEBANNER CB_FIRST + 4

	CBEM_SETIMAGELIST WM::USER.raw() + 2
	CBEM_GETIMAGELIST WM::USER.raw() + 3
	CBEM_DELETEITEM WM::CB_DELETESTRING.raw()
	CBEM_GETCOMBOCONTROL WM::USER.raw() + 6
	CBEM_GETEDITCONTROL WM::USER.raw() + 7
	CBEM_SETEXTENDEDSTYLE WM::USER.raw() + 14
	CBEM_GETEXTENDEDSTYLE WM::USER.raw() + 9
	CBEM_SETUNICODEFORMAT WM::CCM_SETUNICODEFORMAT.raw()
	CBEM_GETUNICODEFORMAT WM::CCM_GETUNICODEFORMAT.raw()
	CBEM_HASEDITCHANGED WM::USER.raw() + 10
	CBEM_INSERTITEM WM::USER.raw() + 11
	CBEM_SETITEM WM::USER.raw() + 12
	CBEM_GETITEM WM::USER.raw() + 13

	CCM_SETBKCOLOR CCM_FIRST + 1
	CCM_SETCOLORSCHEME CCM_FIRST + 2
	CCM_GETCOLORSCHEME CCM_FIRST + 3
	CCM_GETDROPTARGET CCM_FIRST + 4
	CCM_SETUNICODEFORMAT CCM_FIRST + 5
	CCM_GETUNICODEFORMAT CCM_FIRST + 6
	CCM_SETVERSION CCM_FIRST + 0x7
	CCM_GETVERSION CCM_FIRST + 0x8
	CCM_SETNOTIFYWINDOW CCM_FIRST + 0x9
	CCM_SETWINDOWTHEME CCM_FIRST + 0xb
	CCM_DPISCALE CCM_FIRST + 0xc

	DTM_GETSYSTEMTIME DTM_FIRST + 1
	DTM_SETSYSTEMTIME DTM_FIRST + 2
	DTM_GETRANGE DTM_FIRST + 3
	DTM_SETRANGE DTM_FIRST + 4
	DTM_SETFORMAT DTM_FIRST + 50
	DTM_SETMCCOLOR DTM_FIRST + 6
	DTM_GETMCCOLOR DTM_FIRST + 7
	DTM_GETMONTHCAL DTM_FIRST + 8
	DTM_SETMCFONT DTM_FIRST + 9
	DTM_GETMCFONT DTM_FIRST + 10
	DTM_SETMCSTYLE DTM_FIRST + 11
	DTM_GETMCSTYLE DTM_FIRST + 12
	DTM_CLOSEMONTHCAL DTM_FIRST + 13
	DTM_GETDATETIMEPICKERINFO DTM_FIRST + 14
	DTM_GETIDEALSIZE DTM_FIRST + 15

	EM_SETCUEBANNER EM_FIRST + 1
	EM_GETCUEBANNER EM_FIRST + 2
	EM_SHOWBALLOONTIP EM_FIRST + 3
	EM_HIDEBALLOONTIP EM_FIRST + 4
	EM_SETHILITE EM_FIRST + 5
	EM_GETHILITE EM_FIRST + 6
	EM_NOSETFOCUS EM_FIRST + 7
	EM_TAKEFOCUS EM_FIRST + 8
	EM_SETEXTENDEDSTYLE EM_FIRST + 10
	EM_GETEXTENDEDSTYLE EM_FIRST + 11
	EM_SETENDOFLINE EM_FIRST + 12
	EM_GETENDOFLINE EM_FIRST + 13
	EM_ENABLESEARCHWEB EM_FIRST + 14
	EM_SEARCHWEB EM_FIRST + 15
	EM_SETCARETINDEX EM_FIRST + 17
	EM_GETCARETINDEX EM_FIRST + 18
	EM_GETZOOM WM::USER.raw() + 224
	EM_SETZOOM WM::USER.raw() + 225
	EM_FILELINEFROMCHAR EM_FIRST + 19
	EM_FILELINEINDEX EM_FIRST + 20
	EM_FILELINELENGTH EM_FIRST + 21
	EM_GETFILELINE EM_FIRST + 22
	EM_GETFILELINECOUNT EM_FIRST + 23

	HDM_GETITEMCOUNT HDM_FIRST + 0
	HDM_INSERTITEM HDM_FIRST + 10
	HDM_DELETEITEM HDM_FIRST + 11
	HDM_GETITEM HDM_FIRST + 11
	HDM_SETITEM HDM_FIRST + 12
	HDM_LAYOUT HDM_FIRST + 5
	HDM_HITTEST HDM_FIRST + 6
	HDM_GETITEMRECT HDM_FIRST + 7
	HDM_SETIMAGELIST HDM_FIRST + 8
	HDM_GETIMAGELIST HDM_FIRST + 9
	HDM_ORDERTOINDEX HDM_FIRST + 15
	HDM_CREATEDRAGIMAGE HDM_FIRST + 16
	HDM_GETORDERARRAY HDM_FIRST + 17
	HDM_SETORDERARRAY HDM_FIRST + 18
	HDM_SETHOTDIVIDER HDM_FIRST + 19
	HDM_SETBITMAPMARGIN HDM_FIRST + 20
	HDM_GETBITMAPMARGIN HDM_FIRST + 21
	HDM_SETUNICODEFORMAT WM::CCM_SETUNICODEFORMAT.raw()
	HDM_GETUNICODEFORMAT WM::CCM_GETUNICODEFORMAT.raw()
	HDM_SETFILTERCHANGETIMEOUT HDM_FIRST + 22
	HDM_EDITFILTER HDM_FIRST + 23
	HDM_CLEARFILTER HDM_FIRST + 24
	HDM_GETITEMDROPDOWNRECT HDM_FIRST + 25
	HDM_GETOVERFLOWRECT HDM_FIRST + 26
	HDM_GETFOCUSEDITEM HDM_FIRST + 27
	HDM_SETFOCUSEDITEM HDM_FIRST + 28

	IPM_CLEARADDRESS WM::USER.raw() + 100
	IPM_SETADDRESS WM::USER.raw() + 101
	IPM_GETADDRESS WM::USER.raw() + 102
	IPM_SETRANGE WM::USER.raw() + 103
	IPM_SETFOCUS WM::USER.raw() + 104
	IPM_ISBLANK WM::USER.raw() + 105

	LM_HITTEST WM::USER.raw() + 0x300
	LM_GETIDEALHEIGHT WM::USER.raw() + 0x301
	LM_SETITEM WM::USER.raw() + 0x302
	LM_GETITEM WM::USER.raw() + 0x303
	LM_GETIDEALSIZE Self::LM_GETIDEALHEIGHT.raw()

	LVM_SETUNICODEFORMAT WM::CCM_SETUNICODEFORMAT.raw()
	LVM_GETUNICODEFORMAT WM::CCM_GETUNICODEFORMAT.raw()
	LVM_GETBKCOLOR LVM_FIRST + 0
	LVM_SETBKCOLOR LVM_FIRST + 1
	LVM_GETIMAGELIST LVM_FIRST + 2
	LVM_SETIMAGELIST LVM_FIRST + 3
	LVM_GETITEMCOUNT LVM_FIRST + 4
	LVM_DELETEITEM LVM_FIRST + 8
	LVM_DELETEALLITEMS LVM_FIRST + 9
	LVM_GETCALLBACKMASK LVM_FIRST + 10
	LVM_SETCALLBACKMASK LVM_FIRST + 11
	LVM_GETNEXTITEM LVM_FIRST + 12
	LVM_GETITEMRECT LVM_FIRST + 14
	LVM_SETITEMPOSITION LVM_FIRST + 15
	LVM_GETITEMPOSITION LVM_FIRST + 16
	LVM_HITTEST LVM_FIRST + 18
	LVM_ENSUREVISIBLE LVM_FIRST + 19
	LVM_SCROLL LVM_FIRST + 20
	LVM_REDRAWITEMS LVM_FIRST + 21
	LVM_ARRANGE LVM_FIRST + 22
	LVM_GETEDITCONTROL LVM_FIRST + 24
	LVM_DELETECOLUMN LVM_FIRST + 28
	LVM_GETCOLUMNWIDTH LVM_FIRST + 29
	LVM_SETCOLUMNWIDTH LVM_FIRST + 30
	LVM_GETHEADER LVM_FIRST + 31
	LVM_CREATEDRAGIMAGE LVM_FIRST + 33
	LVM_GETVIEWRECT LVM_FIRST + 34
	LVM_GETTEXTCOLOR LVM_FIRST + 35
	LVM_SETTEXTCOLOR LVM_FIRST + 36
	LVM_GETTEXTBKCOLOR LVM_FIRST + 37
	LVM_SETTEXTBKCOLOR LVM_FIRST + 38
	LVM_GETTOPINDEX LVM_FIRST + 39
	LVM_GETCOUNTPERPAGE LVM_FIRST + 40
	LVM_GETORIGIN LVM_FIRST + 41
	LVM_UPDATE LVM_FIRST + 42
	LVM_SETITEMSTATE LVM_FIRST + 43
	LVM_GETITEMSTATE LVM_FIRST + 44
	LVM_SETITEMCOUNT LVM_FIRST + 47
	LVM_SORTITEMS LVM_FIRST + 48
	LVM_SETITEMPOSITION32 LVM_FIRST + 49
	LVM_GETSELECTEDCOUNT LVM_FIRST + 50
	LVM_GETITEMSPACING LVM_FIRST + 51
	LVM_SETICONSPACING LVM_FIRST + 53
	LVM_SETEXTENDEDLISTVIEWSTYLE LVM_FIRST + 54
	LVM_GETEXTENDEDLISTVIEWSTYLE LVM_FIRST + 55
	LVM_GETSUBITEMRECT LVM_FIRST + 56
	LVM_SUBITEMHITTEST LVM_FIRST + 57
	LVM_SETCOLUMNORDERARRAY LVM_FIRST + 58
	LVM_GETCOLUMNORDERARRAY LVM_FIRST + 59
	LVM_SETHOTITEM LVM_FIRST + 60
	LVM_GETHOTITEM LVM_FIRST + 61
	LVM_SETHOTCURSOR LVM_FIRST + 62
	LVM_GETHOTCURSOR LVM_FIRST + 63
	LVM_APPROXIMATEVIEWRECT LVM_FIRST + 64
	LVM_SETWORKAREAS LVM_FIRST + 65
	LVM_GETSELECTIONMARK LVM_FIRST + 66
	LVM_SETSELECTIONMARK LVM_FIRST + 67
	LVM_GETWORKAREAS LVM_FIRST + 70
	LVM_SETHOVERTIME LVM_FIRST + 71
	LVM_GETHOVERTIME LVM_FIRST + 72
	LVM_GETNUMBEROFWORKAREAS LVM_FIRST + 73
	LVM_SETTOOLTIPS LVM_FIRST + 74
	LVM_GETITEM LVM_FIRST + 75
	LVM_SETITEM LVM_FIRST + 76
	LVM_INSERTITEM LVM_FIRST + 77
	LVM_GETTOOLTIPS LVM_FIRST + 78
	LVM_SORTITEMSEX LVM_FIRST + 81
	LVM_FINDITEM LVM_FIRST + 83
	LVM_GETSTRINGWIDTH LVM_FIRST + 87
	LVM_GETGROUPSTATE LVM_FIRST + 92
	LVM_GETFOCUSEDGROUP LVM_FIRST + 93
	LVM_GETCOLUMN LVM_FIRST + 95
	LVM_SETCOLUMN LVM_FIRST + 96
	LVM_INSERTCOLUMN LVM_FIRST + 97
	LVM_GETGROUPRECT LVM_FIRST + 98
	LVM_GETITEMTEXT LVM_FIRST + 115
	LVM_SETITEMTEXT LVM_FIRST + 116
	LVM_GETISEARCHSTRING LVM_FIRST + 117
	LVM_EDITLABEL LVM_FIRST + 118
	LVM_SETBKIMAGE LVM_FIRST + 138
	LVM_GETBKIMAGE LVM_FIRST + 139
	LVM_SETSELECTEDCOLUMN LVM_FIRST + 140
	LVM_SETVIEW LVM_FIRST + 142
	LVM_GETVIEW LVM_FIRST + 143
	LVM_INSERTGROUP LVM_FIRST + 145
	LVM_SETGROUPINFO LVM_FIRST + 147
	LVM_GETGROUPINFO LVM_FIRST + 149
	LVM_REMOVEGROUP LVM_FIRST + 150
	LVM_MOVEGROUP LVM_FIRST + 151
	LVM_GETGROUPCOUNT LVM_FIRST + 152
	LVM_GETGROUPINFOBYINDEX LVM_FIRST + 153
	LVM_MOVEITEMTOGROUP LVM_FIRST + 154
	LVM_SETGROUPMETRICS LVM_FIRST + 155
	LVM_GETGROUPMETRICS LVM_FIRST + 156
	LVM_ENABLEGROUPVIEW LVM_FIRST + 157
	LVM_SORTGROUPS LVM_FIRST + 158
	LVM_INSERTGROUPSORTED LVM_FIRST + 159
	LVM_REMOVEALLGROUPS LVM_FIRST + 160
	LVM_HASGROUP LVM_FIRST + 161
	LVM_SETTILEVIEWINFO LVM_FIRST + 162
	LVM_GETTILEVIEWINFO LVM_FIRST + 163
	LVM_SETTILEINFO LVM_FIRST + 164
	LVM_GETTILEINFO LVM_FIRST + 165
	LVM_SETINSERTMARK LVM_FIRST + 166
	LVM_GETINSERTMARK LVM_FIRST + 167
	LVM_INSERTMARKHITTEST LVM_FIRST + 168
	LVM_GETINSERTMARKRECT LVM_FIRST + 169
	LVM_SETINSERTMARKCOLOR LVM_FIRST + 170
	LVM_GETINSERTMARKCOLOR LVM_FIRST + 171
	LVM_SETINFOTIP LVM_FIRST + 173
	LVM_GETSELECTEDCOLUMN LVM_FIRST + 174
	LVM_ISGROUPVIEWENABLED LVM_FIRST + 175
	LVM_GETOUTLINECOLOR LVM_FIRST + 176
	LVM_SETOUTLINECOLOR LVM_FIRST + 177
	LVM_CANCELEDITLABEL LVM_FIRST + 179
	LVM_MAPINDEXTOID LVM_FIRST + 180
	LVM_MAPIDTOINDEX LVM_FIRST + 181
	LVM_ISITEMVISIBLE LVM_FIRST + 182
	LVM_GETEMPTYTEXT LVM_FIRST + 204
	LVM_GETFOOTERRECT LVM_FIRST + 205
	LVM_GETFOOTERINFO LVM_FIRST + 206
	LVM_GETFOOTERITEMRECT LVM_FIRST + 207
	LVM_GETFOOTERITEM LVM_FIRST + 208
	LVM_GETITEMINDEXRECT LVM_FIRST + 209
	LVM_SETITEMINDEXSTATE LVM_FIRST + 210
	LVM_GETNEXTITEMINDEX LVM_FIRST + 211

	MCM_GETCURSEL MCM_FIRST + 1
	MCM_SETCURSEL MCM_FIRST + 2
	MCM_GETMAXSELCOUNT MCM_FIRST + 3
	MCM_SETMAXSELCOUNT MCM_FIRST + 4
	MCM_GETSELRANGE MCM_FIRST + 5
	MCM_SETSELRANGE MCM_FIRST + 6
	MCM_GETMONTHRANGE MCM_FIRST + 7
	MCM_SETDAYSTATE MCM_FIRST + 8
	MCM_GETMINREQRECT MCM_FIRST + 9
	MCM_SETCOLOR MCM_FIRST + 10
	MCM_GETCOLOR MCM_FIRST + 11
	MCM_SETTODAY MCM_FIRST + 12
	MCM_GETTODAY MCM_FIRST + 13
	MCM_HITTEST MCM_FIRST + 14
	MCM_SETFIRSTDAYOFWEEK MCM_FIRST + 15
	MCM_GETFIRSTDAYOFWEEK MCM_FIRST + 16
	MCM_GETRANGE MCM_FIRST + 17
	MCM_SETRANGE MCM_FIRST + 18
	MCM_GETMONTHDELTA MCM_FIRST + 19
	MCM_SETMONTHDELTA MCM_FIRST + 20
	MCM_GETMAXTODAYWIDTH MCM_FIRST + 21
	MCM_SETUNICODEFORMAT WM::CCM_SETUNICODEFORMAT.raw()
	MCM_GETUNICODEFORMAT WM::CCM_GETUNICODEFORMAT.raw()
	MCM_GETCURRENTVIEW MCM_FIRST + 22
	MCM_GETCALENDARCOUNT MCM_FIRST + 23
	MCM_GETCALENDARGRIDINFO MCM_FIRST + 24
	MCM_GETCALID MCM_FIRST + 27
	MCM_SETCALID MCM_FIRST + 28
	MCM_SIZERECTTOMIN MCM_FIRST + 29
	MCM_SETCALENDARBORDER MCM_FIRST + 30
	MCM_GETCALENDARBORDER MCM_FIRST + 31
	MCM_SETCURRENTVIEW MCM_FIRST + 32

	PBM_SETRANGE WM::USER.raw() + 1
	PBM_SETPOS WM::USER.raw() + 2
	PBM_DELTAPOS WM::USER.raw() + 3
	PBM_SETSTEP WM::USER.raw() + 4
	PBM_STEPIT WM::USER.raw() + 5
	PBM_SETRANGE32 WM::USER.raw() + 6
	PBM_GETRANGE WM::USER.raw() + 7
	PBM_GETPOS WM::USER.raw() + 8
	PBM_SETBARCOLOR WM::USER.raw() + 9
	PBM_SETBKCOLOR WM::CCM_SETBKCOLOR.raw()
	PBM_SETMARQUEE WM::USER.raw() + 10
	PBM_GETSTEP WM::USER.raw() + 13
	PBM_GETBKCOLOR WM::USER.raw() + 14
	PBM_GETBARCOLOR WM::USER.raw() + 15
	PBM_SETSTATE WM::USER.raw() + 16
	PBM_GETSTATE WM::USER.raw() + 17

	PSM_SETCURSEL WM::USER.raw() + 101
	PSM_REMOVEPAGE WM::USER.raw() + 102
	PSM_ADDPAGE WM::USER.raw() + 103
	PSM_CHANGED WM::USER.raw() + 104
	PSM_RESTARTWINDOWS WM::USER.raw() + 105
	PSM_REBOOTSYSTEM WM::USER.raw() + 106
	PSM_CANCELTOCLOSE WM::USER.raw() + 107
	PSM_QUERYSIBLINGS WM::USER.raw() + 108
	PSM_UNCHANGED WM::USER.raw() + 109
	PSM_APPLY WM::USER.raw() + 110
	PSM_SETTITLE WM::USER.raw() + 120
	PSM_SETWIZBUTTONS WM::USER.raw() + 112
	PSM_PRESSBUTTON WM::USER.raw() + 113
	PSM_SETCURSELID WM::USER.raw() + 114
	PSM_SETFINISHTEXT WM::USER.raw() + 121
	PSM_GETTABCONTROL WM::USER.raw() + 116
	PSM_ISDIALOGMESSAGE WM::USER.raw() + 117
	PSM_GETCURRENTPAGEHWND WM::USER.raw() + 118
	PSM_INSERTPAGE WM::USER.raw() + 119
	PSM_SETHEADERTITLE WM::USER.raw() + 126
	PSM_SETHEADERSUBTITLE WM::USER.raw() + 128
	PSM_HWNDTOINDEX WM::USER.raw() + 129
	PSM_INDEXTOHWND WM::USER.raw() + 130
	PSM_PAGETOINDEX WM::USER.raw() + 131
	PSM_INDEXTOPAGE WM::USER.raw() + 132
	PSM_IDTOINDEX WM::USER.raw() + 133
	PSM_INDEXTOID WM::USER.raw() + 134
	PSM_GETRESULT WM::USER.raw() + 135
	PSM_RECALCPAGESIZES WM::USER.raw() + 136
	PSM_SETNEXTTEXT WM::USER.raw() + 137
	PSM_SHOWWIZBUTTONS WM::USER.raw() + 138
	PSM_ENABLEWIZBUTTONS WM::USER.raw() + 139
	PSM_SETBUTTONTEXT WM::USER.raw() + 140

	RB_DELETEBAND WM::USER.raw() + 2
	RB_GETBARINFO WM::USER.raw() + 3
	RB_SETBARINFO WM::USER.raw() + 4
	RB_SETPARENT WM::USER.raw() + 7
	RB_HITTEST WM::USER.raw() + 8
	RB_GETRECT WM::USER.raw() + 9
	RB_INSERTBAND WM::USER.raw() + 10
	RB_SETBANDINFO WM::USER.raw() + 11
	RB_GETBANDCOUNT WM::USER.raw() + 12
	RB_GETROWCOUNT WM::USER.raw() + 13
	RB_GETROWHEIGHT WM::USER.raw() + 14
	RB_IDTOINDEX WM::USER.raw() + 16
	RB_GETTOOLTIPS WM::USER.raw() + 17
	RB_SETTOOLTIPS WM::USER.raw() + 18
	RB_SETBKCOLOR WM::USER.raw() + 19
	RB_GETBKCOLOR WM::USER.raw() + 20
	RB_SETTEXTCOLOR WM::USER.raw() + 21
	RB_GETTEXTCOLOR WM::USER.raw() + 22
	RB_SIZETORECT WM::USER.raw() + 23
	RB_SETCOLORSCHEME WM::CCM_SETCOLORSCHEME.raw()
	RB_GETCOLORSCHEME WM::CCM_GETCOLORSCHEME.raw()
	RB_BEGINDRAG WM::USER.raw() + 24
	RB_ENDDRAG WM::USER.raw() + 25
	RB_DRAGMOVE WM::USER.raw() + 26
	RB_GETBARHEIGHT WM::USER.raw() + 27
	RB_GETBANDINFO WM::USER.raw() + 28
	RB_MINIMIZEBAND WM::USER.raw() + 30
	RB_MAXIMIZEBAND WM::USER.raw() + 31
	RB_GETDROPTARGET WM::CCM_GETDROPTARGET.raw()
	RB_GETBANDBORDERS WM::USER.raw() + 34
	RB_SHOWBAND WM::USER.raw() + 35
	RB_SETPALETTE WM::USER.raw() + 37
	RB_GETPALETTE WM::USER.raw() + 38
	RB_MOVEBAND WM::USER.raw() + 39
	RB_SETUNICODEFORMAT WM::CCM_SETUNICODEFORMAT.raw()
	RB_GETUNICODEFORMAT WM::CCM_GETUNICODEFORMAT.raw()
	RB_GETBANDMARGINS WM::USER.raw() + 40
	RB_SETWINDOWTHEME WM::CCM_SETWINDOWTHEME.raw()
	RB_SETEXTENDEDSTYLE WM::USER.raw() + 41
	RB_GETEXTENDEDSTYLE WM::USER.raw() + 42
	RB_PUSHCHEVRON WM::USER.raw() + 43
	RB_SETBANDWIDTH WM::USER.raw() + 44

	SB_SETTEXT WM::USER.raw() + 11
	SB_GETTEXT WM::USER.raw() + 13
	SB_GETTEXTLENGTH WM::USER.raw() + 12
	SB_SETPARTS WM::USER.raw() + 4
	SB_GETPARTS WM::USER.raw() + 6
	SB_GETBORDERS WM::USER.raw() + 7
	SB_SETMINHEIGHT WM::USER.raw() + 8
	SB_SIMPLE WM::USER.raw() + 9
	SB_GETRECT WM::USER.raw() + 10
	SB_ISSIMPLE WM::USER.raw() + 14
	SB_SETICON WM::USER.raw() + 15
	SB_SETTIPTEXT WM::USER.raw() + 17
	SB_GETTIPTEXT WM::USER.raw() + 19
	SB_GETICON WM::USER.raw() + 20
	SB_SETUNICODEFORMAT WM::CCM_SETUNICODEFORMAT.raw()
	SB_GETUNICODEFORMAT WM::CCM_GETUNICODEFORMAT.raw()
	SB_SETBKCOLOR WM::CCM_SETBKCOLOR.raw()

	STM_SETICON 0x0170
	STM_GETICON 0x0171
	STM_SETIMAGE 0x0172
	STM_GETIMAGE 0x0173

	TBM_ADDBITMAP WM::USER.raw() + 19
	TBM_ADDBUTTONS WM::USER.raw() + 68
	TBM_ADDSTRING WM::USER.raw() + 77
	TBM_AUTOSIZE WM::USER.raw() + 33
	TBM_BUTTONCOUNT WM::USER.raw() + 24
	TBM_BUTTONSTRUCTSIZE WM::USER.raw() + 30
	TBM_CHANGEBITMAP WM::USER.raw() + 43
	TBM_CHECKBUTTON WM::USER.raw() + 2
	TBM_COMMANDTOINDEX WM::USER.raw() + 25
	TBM_CUSTOMIZE WM::USER.raw() + 27
	TBM_DELETEBUTTON WM::USER.raw() + 22
	TBM_ENABLEBUTTON WM::USER.raw() + 1
	TBM_GETANCHORHIGHLIGHT WM::USER.raw() + 74
	TBM_GETBITMAP WM::USER.raw() + 44
	TBM_GETBITMAPFLAGS WM::USER.raw() + 41
	TBM_GETBUTTON WM::USER.raw() + 23
	TBM_GETBUTTONINFO WM::USER.raw() + 63
	TBM_GETBUTTONSIZE WM::USER.raw() + 58
	TBM_GETBUTTONTEXT WM::USER.raw() + 75
	TBM_GETCOLORSCHEME WM::CCM_GETCOLORSCHEME.raw()
	TBM_GETDISABLEDIMAGELIST WM::USER.raw() + 55
	TBM_GETEXTENDEDSTYLE WM::USER.raw() + 85
	TBM_GETHOTIMAGELIST WM::USER.raw() + 53
	TBM_GETHOTITEM WM::USER.raw() + 71
	TBM_GETIDEALSIZE WM::USER.raw() + 99
	TBM_GETIMAGELIST WM::USER.raw() + 49
	TBM_GETIMAGELISTCOUNT WM::USER.raw() + 98
	TBM_GETINSERTMARK WM::USER.raw() + 79
	TBM_GETINSERTMARKCOLOR WM::USER.raw() + 89
	TBM_GETITEMDROPDOWNRECT WM::USER.raw() + 103
	TBM_GETITEMRECT WM::USER.raw() + 29
	TBM_GETMAXSIZE WM::USER.raw() + 83
	TBM_GETMETRICS WM::USER.raw() + 101
	TBM_GETOBJECT WM::USER.raw() + 62
	TBM_GETPADDING WM::USER.raw() + 86
	TBM_GETPRESSEDIMAGELIST WM::USER.raw() + 105
	TBM_GETRECT WM::USER.raw() + 51
	TBM_GETROWS WM::USER.raw() + 40
	TBM_GETSTATE WM::USER.raw() + 18
	TBM_GETSTRING WM::USER.raw() + 91
	TBM_GETSTYLE WM::USER.raw() + 57
	TBM_GETTEXTROWS WM::USER.raw() + 61
	TBM_GETTOOLTIPS WM::USER.raw() + 35
	TBM_GETUNICODEFORMAT WM::CCM_GETUNICODEFORMAT.raw()
	TBM_HASACCELERATOR WM::USER.raw() + 95
	TBM_HIDEBUTTON WM::USER.raw() + 4
	TBM_HITTEST WM::USER.raw() + 69
	TBM_INDETERMINATE WM::USER.raw() + 5
	TBM_INSERTBUTTON WM::USER.raw() + 67
	TBM_INSERTMARKHITTEST WM::USER.raw() + 81
	TBM_ISBUTTONCHECKED WM::USER.raw() + 10
	TBM_ISBUTTONENABLED WM::USER.raw() + 9
	TBM_ISBUTTONHIDDEN WM::USER.raw() + 12
	TBM_ISBUTTONHIGHLIGHTED WM::USER.raw() + 14
	TBM_ISBUTTONINDETERMINATE WM::USER.raw() + 13
	TBM_ISBUTTONPRESSED WM::USER.raw() + 11
	TBM_LOADIMAGES WM::USER.raw() + 50
	TBM_MAPACCELERATOR WM::USER.raw() + 90
	TBM_MARKBUTTON WM::USER.raw() + 6
	TBM_MOVEBUTTON WM::USER.raw() + 82
	TBM_PRESSBUTTON WM::USER.raw() + 3
	TBM_REPLACEBITMAP WM::USER.raw() + 46
	TBM_SAVERESTORE WM::USER.raw() + 76
	TBM_SETANCHORHIGHLIGHT WM::USER.raw() + 73
	TBM_SETBITMAPSIZE WM::USER.raw() + 32
	TBM_SETBOUNDINGSIZE WM::USER.raw() + 93
	TBM_SETBUTTONINFO WM::USER.raw() + 64
	TBM_SETBUTTONSIZE WM::USER.raw() + 31
	TBM_SETBUTTONWIDTH WM::USER.raw() + 59
	TBM_SETCMDID WM::USER.raw() + 42
	TBM_SETCOLORSCHEME WM::CCM_SETCOLORSCHEME.raw()
	TBM_SETDISABLEDIMAGELIST WM::USER.raw() + 54
	TBM_SETDRAWTEXTFLAGS WM::USER.raw() + 70
	TBM_SETEXTENDEDSTYLE WM::USER.raw() + 84
	TBM_SETHOTIMAGELIST WM::USER.raw() + 52
	TBM_SETHOTITEM WM::USER.raw() + 72
	TBM_SETHOTITEM2 WM::USER.raw() + 94
	TBM_SETIMAGELIST WM::USER.raw() + 48
	TBM_SETINDENT WM::USER.raw() + 47
	TBM_SETINSERTMARK WM::USER.raw() + 80
	TBM_SETINSERTMARKCOLOR WM::USER.raw() + 88
	TBM_SETLISTGAP WM::USER.raw() + 96
	TBM_SETMAXTEXTROWS WM::USER.raw() + 60
	TBM_SETMETRICS WM::USER.raw() + 102
	TBM_SETPADDING WM::USER.raw() + 87
	TBM_SETPARENT WM::USER.raw() + 37
	TBM_SETPRESSEDIMAGELIST WM::USER.raw() + 104
	TBM_SETREDRAWTEXTFLAGS WM::USER.raw() + 70
	TBM_SETROWS WM::USER.raw() + 39
	TBM_SETSTATE WM::USER.raw() + 17
	TBM_SETSTYLE WM::USER.raw() + 56
	TBM_SETTOOLTIPS WM::USER.raw() + 36
	TBM_SETUNICODEFORMAT WM::CCM_SETUNICODEFORMAT.raw()
	TBM_SETWINDOWTHEME WM::CCM_SETWINDOWTHEME.raw()

	TCM_GETIMAGELIST TCM_FIRST + 2
	TCM_SETIMAGELIST TCM_FIRST + 3
	TCM_GETITEMCOUNT TCM_FIRST + 4
	TCM_GETITEM TCM_FIRST + 60
	TCM_SETITEM TCM_FIRST + 61
	TCM_INSERTITEM TCM_FIRST + 62
	TCM_DELETEITEM TCM_FIRST + 8
	TCM_DELETEALLITEMS TCM_FIRST + 9
	TCM_GETITEMRECT TCM_FIRST + 10
	TCM_GETCURSEL TCM_FIRST + 11
	TCM_SETCURSEL TCM_FIRST + 12
	TCM_HITTEST TCM_FIRST + 13
	TCM_SETITEMEXTRA TCM_FIRST + 14
	TCM_ADJUSTRECT TCM_FIRST + 40
	TCM_SETITEMSIZE TCM_FIRST + 41
	TCM_REMOVEIMAGE TCM_FIRST + 42
	TCM_SETPADDING TCM_FIRST + 43
	TCM_GETROWCOUNT TCM_FIRST + 44
	TCM_GETTOOLTIPS TCM_FIRST + 45
	TCM_SETTOOLTIPS TCM_FIRST + 46
	TCM_GETCURFOCUS TCM_FIRST + 47
	TCM_SETCURFOCUS TCM_FIRST + 48
	TCM_SETMINTABWIDTH TCM_FIRST + 49
	TCM_DESELECTALL TCM_FIRST + 50
	TCM_HIGHLIGHTITEM TCM_FIRST + 51
	TCM_SETEXTENDEDSTYLE TCM_FIRST + 52
	TCM_GETEXTENDEDSTYLE TCM_FIRST + 53
	TCM_SETUNICODEFORMAT WM::CCM_SETUNICODEFORMAT.raw()
	TCM_GETUNICODEFORMAT WM::CCM_GETUNICODEFORMAT.raw()

	TRBM_GETPOS WM::USER.raw()
	TRBM_GETRANGEMIN WM::USER.raw() + 1
	TRBM_GETRANGEMAX WM::USER.raw() + 2
	TRBM_GETTIC WM::USER.raw() + 3
	TRBM_SETTIC WM::USER.raw() + 4
	TRBM_SETPOS WM::USER.raw() + 5
	TRBM_SETRANGE WM::USER.raw() + 6
	TRBM_SETRANGEMIN WM::USER.raw() + 7
	TRBM_SETRANGEMAX WM::USER.raw() + 8
	TRBM_CLEARTICS WM::USER.raw() + 9
	TRBM_SETSEL WM::USER.raw() + 10
	TRBM_SETSELSTART WM::USER.raw() + 11
	TRBM_SETSELEND WM::USER.raw() + 12
	TRBM_GETPTICS WM::USER.raw() + 14
	TRBM_GETTICPOS WM::USER.raw() + 15
	TRBM_GETNUMTICS WM::USER.raw() + 16
	TRBM_GETSELSTART WM::USER.raw() + 17
	TRBM_GETSELEND WM::USER.raw() + 18
	TRBM_CLEARSEL WM::USER.raw() + 19
	TRBM_SETTICFREQ WM::USER.raw() + 20
	TRBM_SETPAGESIZE WM::USER.raw() + 21
	TRBM_GETPAGESIZE WM::USER.raw() + 22
	TRBM_SETLINESIZE WM::USER.raw() + 23
	TRBM_GETLINESIZE WM::USER.raw() + 24
	TRBM_GETTHUMBRECT WM::USER.raw() + 25
	TRBM_GETCHANNELRECT WM::USER.raw() + 26
	TRBM_SETTHUMBLENGTH WM::USER.raw() + 27
	TRBM_GETTHUMBLENGTH WM::USER.raw() + 28
	TRBM_SETTOOLTIPS WM::USER.raw() + 29
	TRBM_GETTOOLTIPS WM::USER.raw() + 30
	TRBM_SETTIPSIDE WM::USER.raw() + 31
	TRBM_SETBUDDY WM::USER.raw() + 32
	TRBM_GETBUDDY WM::USER.raw() + 33
	TRBM_SETPOSNOTIFY WM::USER.raw() + 34
	TRBM_SETUNICODEFORMAT WM::CCM_SETUNICODEFORMAT.raw()
	TRBM_GETUNICODEFORMAT WM::CCM_GETUNICODEFORMAT.raw()

	TVM_INSERTITEM TVM_FIRST + 50
	TVM_DELETEITEM TVM_FIRST + 1
	TVM_EXPAND TVM_FIRST + 2
	TVM_GETITEMRECT TVM_FIRST + 4
	TVM_GETCOUNT TVM_FIRST + 5
	TVM_GETINDENT TVM_FIRST + 6
	TVM_SETINDENT TVM_FIRST + 7
	TVM_GETIMAGELIST TVM_FIRST + 8
	TVM_SETIMAGELIST TVM_FIRST + 9
	TVM_GETNEXTITEM TVM_FIRST + 10
	TVM_SELECTITEM TVM_FIRST + 11
	TVM_GETITEM TVM_FIRST + 62
	TVM_SETITEM TVM_FIRST + 63
	TVM_EDITLABEL TVM_FIRST + 65
	TVM_GETEDITCONTROL TVM_FIRST + 15
	TVM_GETVISIBLECOUNT TVM_FIRST + 16
	TVM_HITTEST TVM_FIRST + 17
	TVM_CREATEDRAGIMAGE TVM_FIRST + 18
	TVM_SORTCHILDREN TVM_FIRST + 19
	TVM_ENSUREVISIBLE TVM_FIRST + 20
	TVM_SORTCHILDRENCB TVM_FIRST + 21
	TVM_ENDEDITLABELNOW TVM_FIRST + 22
	TVM_GETISEARCHSTRING TVM_FIRST + 64
	TVM_SETTOOLTIPS TVM_FIRST + 24
	TVM_GETTOOLTIPS TVM_FIRST + 25
	TVM_SETINSERTMARK TVM_FIRST + 26
	TVM_SETUNICODEFORMAT WM::CCM_SETUNICODEFORMAT.raw()
	TVM_GETUNICODEFORMAT WM::CCM_GETUNICODEFORMAT.raw()
	TVM_SETITEMHEIGHT TVM_FIRST + 27
	TVM_GETITEMHEIGHT TVM_FIRST + 28
	TVM_SETBKCOLOR TVM_FIRST + 29
	TVM_SETTEXTCOLOR TVM_FIRST + 30
	TVM_GETBKCOLOR TVM_FIRST + 31
	TVM_GETTEXTCOLOR TVM_FIRST + 32
	TVM_SETSCROLLTIME TVM_FIRST + 33
	TVM_GETSCROLLTIME TVM_FIRST + 34
	TVM_SETINSERTMARKCOLOR TVM_FIRST + 37
	TVM_GETINSERTMARKCOLOR TVM_FIRST + 38
	TVM_SETBORDER TVM_FIRST + 35
	TVM_GETITEMSTATE TVM_FIRST + 39
	TVM_SETLINECOLOR TVM_FIRST + 40
	TVM_GETLINECOLOR TVM_FIRST + 41
	TVM_MAPACCIDTOHTREEITEM TVM_FIRST + 42
	TVM_MAPHTREEITEMTOACCID TVM_FIRST + 43
	TVM_SETEXTENDEDSTYLE TVM_FIRST + 44
	TVM_GETEXTENDEDSTYLE TVM_FIRST + 45
	TVM_SETAUTOSCROLLINFO TVM_FIRST + 59
	TVM_SETHOT TVM_FIRST + 58
	TVM_GETSELECTEDCOUNT TVM_FIRST + 70
	TVM_SHOWINFOTIP TVM_FIRST + 71
	TVM_GETITEMPARTRECT TVM_FIRST + 72

	UDM_SETRANGE WM::USER.raw() + 101
	UDM_GETRANGE WM::USER.raw() + 102
	UDM_SETPOS WM::USER.raw() + 103
	UDM_GETPOS WM::USER.raw() + 104
	UDM_SETBUDDY WM::USER.raw() + 105
	UDM_GETBUDDY WM::USER.raw() + 106
	UDM_SETACCEL WM::USER.raw() + 107
	UDM_GETACCEL WM::USER.raw() + 108
	UDM_SETBASE WM::USER.raw() + 109
	UDM_GETBASE WM::USER.raw() + 110
	UDM_SETRANGE32 WM::USER.raw() + 111
	UDM_GETRANGE32 WM::USER.raw() + 112
	UDM_SETUNICODEFORMAT WM::CCM_SETUNICODEFORMAT.raw()
	UDM_GETUNICODEFORMAT WM::CCM_GETUNICODEFORMAT.raw()
	UDM_SETPOS32 WM::USER.raw() + 113
	UDM_GETPOS32 WM::USER.raw() + 114
}
