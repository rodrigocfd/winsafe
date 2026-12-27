#![allow(non_snake_case)]

use crate::co;
use crate::decl::*;
use crate::kernel::privs::*;
use crate::macros::*;
use crate::winusb::ffi;

handle! { HUSB;
	/// Handles to an
	/// [USB device](https://learn.microsoft.com/en-us/windows/win32/api/winusb/nf-winusb-winusb_initialize).
	/// Originally `WINUSB_INTERFACE_HANDLE`.
	///
	/// Usually created with
	/// [`HFILE::WinUsbInitialize`](crate::HFILE::WinUsbInitialize) method.
}

impl HUSB {
	/// [`WinUsb_AbortPipe`](https://learn.microsoft.com/en-us/windows/win32/api/winusb/nf-winusb-winusb_abortpipe)
	/// function.
	pub fn AbortPipe(&self, pipe_id: u8) -> SysResult<()> {
		BoolRet(unsafe { ffi::WinUsb_AbortPipe(self.ptr(), pipe_id) }).to_sysresult()
	}

	/// [`WinUsb_FlushPipe`](https://learn.microsoft.com/en-us/windows/win32/api/winusb/nf-winusb-winusb_flushpipe)
	/// function.
	pub fn FlushPipe(&self, pipe_id: u8) -> SysResult<()> {
		BoolRet(unsafe { ffi::WinUsb_FlushPipe(self.ptr(), pipe_id) }).to_sysresult()
	}

	/// [`WinUsb_GetCurrentAlternateSetting`](https://learn.microsoft.com/en-us/windows/win32/api/winusb/nf-winusb-winusb_getcurrentalternatesetting)
	/// function.
	#[must_use]
	pub fn GetCurrentAlternateSetting(&self) -> SysResult<u8> {
		let mut setting_no = 0u8;
		BoolRet(unsafe { ffi::WinUsb_GetCurrentAlternateSetting(self.ptr(), &mut setting_no) })
			.to_sysresult()
			.map(|_| setting_no)
	}

	/// [`WinUsb_GetCurrentFrameNumber`](https://learn.microsoft.com/en-us/windows/win32/api/winusb/nf-winusb-winusb_getcurrentframenumber)
	/// function.
	///
	/// Returns the current frame number and the timestamp, respectively.
	#[must_use]
	pub fn GetCurrentFrameNumber(&self) -> SysResult<(u32, i64)> {
		let mut current_frame_no = 0u32;
		let mut timestamp = 0i64;

		BoolRet(unsafe {
			ffi::WinUsb_GetCurrentFrameNumber(self.ptr(), &mut current_frame_no, &mut timestamp)
		})
		.to_sysresult()
		.map(|_| (current_frame_no, timestamp))
	}

	/// [`WinUsb_GetDescriptor`](https://learn.microsoft.com/en-us/windows/win32/api/winusb/nf-winusb-winusb_getdescriptor)
	/// function.
	///
	/// Note that, currently, not all descriptors are implemented. You can query
	/// only those defined in [`UsbDescr`](crate::UsbDescr) enum, otherwise this
	/// method will return
	/// [`ERROR::INVALID_PARAMETER`](crate::co::ERROR::INVALID_PARAMETER).
	#[must_use]
	pub fn GetDescriptor(
		&self,
		descriptor_type: co::USB_DESCRIPTOR_TYPE,
		index: u8,
		lang_id: LANGID,
	) -> SysResult<UsbDescr> {
		let mut bytes_read = 0u32;
		match descriptor_type {
			co::USB_DESCRIPTOR_TYPE::DEVICE => {
				let mut obj = USB_DEVICE_DESCRIPTOR::default();
				let ret = BoolRet(unsafe {
					ffi::WinUsb_GetDescriptor(
						self.ptr(),
						descriptor_type.raw(),
						index,
						lang_id.raw(),
						&mut obj as *mut _ as _,
						std::mem::size_of::<USB_DEVICE_DESCRIPTOR>() as _,
						&mut bytes_read,
					)
				})
				.to_sysresult()
				.map(|_| UsbDescr::Device(obj));

				if bytes_read == std::mem::size_of::<USB_DEVICE_DESCRIPTOR>() as _ {
					ret
				} else {
					Err(co::ERROR::INCORRECT_SIZE)
				}
			},
			co::USB_DESCRIPTOR_TYPE::CONFIGURATION => {
				let mut obj = USB_CONFIGURATION_DESCRIPTOR::default();
				let ret = BoolRet(unsafe {
					ffi::WinUsb_GetDescriptor(
						self.ptr(),
						descriptor_type.raw(),
						index,
						lang_id.raw(),
						&mut obj as *mut _ as _,
						std::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>() as _,
						&mut bytes_read,
					)
				})
				.to_sysresult();

				if ret.is_err() {
					return Err(ret.unwrap_err());
				} else if bytes_read != std::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>() as _ {
					return Err(co::ERROR::INCORRECT_SIZE);
				}

				let mut obj2 = UsbConfiguratorDescriptorGuard::new(obj.wTotalLength as _);
				let ret2 = BoolRet(unsafe {
					ffi::WinUsb_GetDescriptor(
						self.ptr(),
						descriptor_type.raw(),
						index,
						lang_id.raw(),
						obj2.as_mut_ptr(),
						obj.wTotalLength as _,
						&mut bytes_read,
					)
				})
				.to_sysresult()
				.map(|_| UsbDescr::Configuration(obj2));

				if bytes_read == std::mem::size_of::<USB_DEVICE_DESCRIPTOR>() as _ {
					ret2
				} else {
					Err(co::ERROR::INCORRECT_SIZE)
				}
			},
			co::USB_DESCRIPTOR_TYPE::STRING => {
				let mut buf = vec![0u8; 256]; // max size of USB descriptor
				let ret = BoolRet(unsafe {
					ffi::WinUsb_GetDescriptor(
						self.ptr(),
						descriptor_type.raw(),
						index,
						lang_id.raw(),
						buf.as_mut_ptr(),
						buf.len() as _,
						&mut bytes_read,
					)
				})
				.to_sysresult();

				// USB_STRING_DESCRIPTOR layout:
				//
				// Offset 0: bLength
				// Offset 1: bDescriptorType
				// Offset 2: UTF-16LE string data

				if ret.is_err() {
					return Err(ret.unwrap_err());
				} else if bytes_read < 2 || buf[1] != co::USB_DESCRIPTOR_TYPE::STRING.raw() {
					return Err(co::ERROR::INVALID_DATA);
				}

				let str_len = buf[0] as u32;
				if str_len < 2 || str_len > bytes_read || (str_len % 2) != 0 {
					return Err(co::ERROR::INVALID_DATA);
				}

				Ok(UsbDescr::String(
					unsafe {
						WString::from_wchars_count(buf.as_ptr() as _, (str_len as usize - 2) / 2)
					}
					.to_string(),
				))
			},
			_ => Err(co::ERROR::INVALID_PARAMETER),
		}
	}

	/// [`WinUsb_QueryInterfaceSettings`](https://learn.microsoft.com/en-us/windows/win32/api/winusb/nf-winusb-winusb_queryinterfacesettings)
	/// function.
	#[must_use]
	pub fn QueryInterfaceSettings(
		&self,
		alternate_interface_number: u8,
	) -> SysResult<USB_INTERFACE_DESCRIPTOR> {
		let mut obj = USB_INTERFACE_DESCRIPTOR::default();
		BoolRet(unsafe {
			ffi::WinUsb_QueryInterfaceSettings(
				self.ptr(),
				alternate_interface_number,
				pvoid(&mut obj),
			)
		})
		.to_sysresult()
		.map(|_| obj)
	}

	/// [`WinUsb_QueryPipe`](https://learn.microsoft.com/en-us/windows/win32/api/winusb/nf-winusb-winusb_querypipe)
	/// function.
	#[must_use]
	pub fn QueryPipe(
		&self,
		alternate_interface_number: u8,
		pipe_index: u8,
	) -> SysResult<WINUSB_PIPE_INFORMATION> {
		let mut obj = WINUSB_PIPE_INFORMATION::default();
		BoolRet(unsafe {
			ffi::WinUsb_QueryPipe(
				self.ptr(),
				alternate_interface_number,
				pipe_index,
				pvoid(&mut obj),
			)
		})
		.to_sysresult()
		.map(|_| obj)
	}

	/// [`WinUsb_ReadPipe`](https://learn.microsoft.com/en-us/windows/win32/api/winusb/nf-winusb-winusb_readpipe)
	/// function.
	///
	/// Returns the number of bytes read.
	///
	/// Note that asynchronous reading – which use the
	/// [`OVERLAPPED`](crate::OVERLAPPED) struct – is not currently supported by
	/// this method, because the buffer must remain untouched until the async
	/// operation is complete, thus making the method unsound.
	pub fn ReadPipe(&self, pipe_id: u8, buffer: &mut [u8]) -> SysResult<u32> {
		let mut bytes_read = 0u32;
		BoolRet(unsafe {
			ffi::WinUsb_ReadPipe(
				self.ptr(),
				pipe_id,
				buffer.as_mut_ptr(),
				buffer.len() as _,
				&mut bytes_read,
				std::ptr::null_mut(),
			)
		})
		.to_sysresult()
		.map(|_| bytes_read)
	}

	/// [`WinUsb_ResetPipe`](https://learn.microsoft.com/en-us/windows/win32/api/winusb/nf-winusb-winusb_resetpipe)
	/// function.
	pub fn ResetPipe(&self, pipe_id: u8) -> SysResult<()> {
		BoolRet(unsafe { ffi::WinUsb_ResetPipe(self.ptr(), pipe_id) }).to_sysresult()
	}

	/// [`WinUsb_SetCurrentAlternateSetting`](https://learn.microsoft.com/en-us/windows/win32/api/winusb/nf-winusb-winusb_setcurrentalternatesetting)
	/// function.
	pub fn SetCurrentAlternateSetting(&self, setting_no: u8) -> SysResult<()> {
		BoolRet(unsafe { ffi::WinUsb_SetCurrentAlternateSetting(self.ptr(), setting_no) })
			.to_sysresult()
	}

	/// [`WinUsb_WritePipe`](https://learn.microsoft.com/en-us/windows/win32/api/winusb/nf-winusb-winusb_writepipe)
	/// function.
	///
	/// Returns the number of bytes written.
	///
	/// Note that asynchronous writing – which use the
	/// [`OVERLAPPED`](crate::OVERLAPPED) struct – is not currently supported by
	/// this method, because the buffer must remain untouched until the async
	/// operation is complete, thus making the method unsound.
	pub fn WritePipe(&self, pipe_id: u8, data: &[u8]) -> SysResult<u32> {
		let mut bytes_written = 0u32;
		BoolRet(unsafe {
			ffi::WinUsb_WritePipe(
				self.ptr(),
				pipe_id,
				data.as_ptr() as _,
				data.len() as _,
				&mut bytes_written,
				std::ptr::null_mut(),
			)
		})
		.to_sysresult()
		.map(|_| bytes_written)
	}
}
