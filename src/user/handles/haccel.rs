#![allow(non_camel_case_types, non_snake_case)]

use crate::decl::*;
use crate::kernel::privs::*;
use crate::macros::*;
use crate::user::ffi;

handle! { HACCEL;
	/// Handle to an
	/// [accelerator table](https://learn.microsoft.com/en-us/windows/win32/winprog/windows-data-types#haccel).
}

impl HACCEL {
	/// [`CreateAcceleratorTable`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-createacceleratortablew)
	/// function.
	#[must_use]
	pub fn CreateAcceleratorTable(accel: &[ACCEL]) -> SysResult<DestroyAcceleratorTableGuard> {
		// For some reason, debug builds were randomly crashing with error 998:
		// Invalid access to memory location.
		// So, allocate an HGLOBAL buffer and copy the ACCEL array onto it.
		let mem_buf = HGLOBAL::GlobalAlloc(
			crate::co::GMEM::ZEROINIT,
			std::mem::size_of::<ACCEL>() * accel.len(),
		)?;

		let mem_slice =
			unsafe { std::slice::from_raw_parts_mut(mem_buf.ptr() as *mut ACCEL, accel.len()) };
		for (buf2, src) in mem_slice.iter_mut().zip(accel.iter()) {
			*buf2 = *src;
		}

		unsafe {
			PtrRet(ffi::CreateAcceleratorTableW(mem_buf.ptr(), accel.len() as _))
				.to_sysresult_handle()
				.map(|h| DestroyAcceleratorTableGuard::new(h))
		}
	}
}
