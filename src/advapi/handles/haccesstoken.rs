#![allow(non_camel_case_types, non_snake_case)]

use std::mem::MaybeUninit;

use crate::advapi::ffi;
use crate::co;
use crate::decl::*;
use crate::kernel::privs::*;
use crate::macros::*;
use crate::prelude::*;

handle! { HACCESSTOKEN;
	/// Handle to an
	/// [access token](https://learn.microsoft.com/en-us/windows/win32/secgloss/a-gly).
	/// Originally just a `HANDLE`.
}

impl HACCESSTOKEN {
	/// [`AdjustTokenPrivileges`](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-adjusttokenprivileges)
	/// function.
	///
	/// # Examples
	///
	/// ```no_run
	/// use winsafe::{self as w, prelude::*, co};
	///
	/// let htoken = w::HPROCESS::GetCurrentProcess()
	///     .OpenProcessToken(co::TOKEN::ADJUST_PRIVILEGES | co::TOKEN::QUERY)?;
	///
	/// let luid = w::LookupPrivilegeValue(None, co::SE_PRIV::SHUTDOWN_NAME)?;
	///
	/// let privs = w::TOKEN_PRIVILEGES::new(&[
	///     w::LUID_AND_ATTRIBUTES::new(luid, co::SE_PRIV_ATTR::ENABLED),
	/// ])?;
	///
	/// htoken.AdjustTokenPrivileges(w::DisabPriv::Privs(&privs))?;
	/// # w::SysResult::Ok(())
	/// ```
	pub fn AdjustTokenPrivileges(&self, new_state: DisabPriv) -> SysResult<()> {
		BoolRet(unsafe {
			ffi::AdjustTokenPrivileges(
				self.ptr(),
				match new_state {
					DisabPriv::Disab => 1,
					_ => 0,
				},
				match new_state {
					DisabPriv::Privs(privs) => pcvoid(privs),
					_ => std::ptr::null(),
				},
				0,
				std::ptr::null_mut(),
				std::ptr::null_mut(),
			)
		})
		.to_sysresult()
	}

	/// [`CheckTokenCapability`](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-checktokencapability)
	/// function.
	#[must_use]
	pub fn CheckTokenCapability(&self, capability_sid_to_check: &SID) -> SysResult<bool> {
		let mut has_capability = 0;
		BoolRet(unsafe {
			ffi::CheckTokenCapability(
				self.ptr(),
				pcvoid(capability_sid_to_check),
				&mut has_capability,
			)
		})
		.to_sysresult()
		.map(|_| has_capability != 0)
	}

	/// [`CheckTokenMembership`](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-checktokenmembership)
	/// function.
	#[must_use]
	pub fn CheckTokenMembership(&self, sid_to_check: &SID) -> SysResult<bool> {
		let mut is_member = 0;
		BoolRet(unsafe {
			ffi::CheckTokenMembership(self.ptr(), pcvoid(sid_to_check), &mut is_member)
		})
		.to_sysresult()
		.map(|_| is_member != 0)
	}

	/// [`DuplicateToken`](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-duplicatetoken)
	/// function.
	#[must_use]
	pub fn DuplicateToken(
		&self,
		level: co::SECURITY_IMPERSONATION,
	) -> SysResult<CloseHandleGuard<HACCESSTOKEN>> {
		let mut handle = HACCESSTOKEN::NULL;
		unsafe {
			BoolRet(ffi::DuplicateToken(self.ptr(), level.raw(), handle.as_mut()))
				.to_sysresult()
				.map(|_| CloseHandleGuard::new(handle))
		}
	}

	/// [`GetCurrentProcessToken`](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getcurrentprocesstoken)
	/// function.
	#[must_use]
	pub fn GetCurrentProcessToken() -> HACCESSTOKEN {
		// We don't do a FFI call because there's no actual library function to call: this is an
		// inlined function defined in the processthreadsapi.h header that always returns a constant.
		// See: https://github.com/microsoft/win32metadata/issues/436
		HACCESSTOKEN(-4 as _)
	}

	/// [`GetCurrentThreadEffectiveToken`](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getcurrentthreadeffectivetoken)
	/// function.
	#[must_use]
	pub fn GetCurrentThreadEffectiveToken() -> HACCESSTOKEN {
		// We don't do a FFI call because there's no actual library function to call: this is an
		// inlined function defined in the processthreadsapi.h header that always returns a constant.
		// See: https://github.com/microsoft/win32metadata/issues/436
		HACCESSTOKEN(-6 as _)
	}

	/// [`GetTokenInformation`](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-gettokeninformation)
	/// function.
	///
	/// The returned enum variant will correspond to the passed
	/// `information_class`.
	///
	/// # Examples
	///
	/// Retrieving the `Groups` information:
	///
	/// ```no_run
	/// use winsafe::{self as w, prelude::*, co};
	///
	/// let htoken = w::HPROCESS::GetCurrentProcess()
	///     .OpenProcessToken(co::TOKEN::QUERY)?;
	///
	/// let nfo = htoken.GetTokenInformation(co::TOKEN_INFORMATION_CLASS::Groups)?;
	/// let w::TokenInfo::Groups(groups) = nfo else { unreachable!() };
	///
	/// for (idx, g) in groups.Groups().iter().enumerate() {
	///     println!("{}: {}", idx, g.Sid().unwrap());
	/// }
	/// # w::SysResult::Ok(())
	/// ```
	#[must_use]
	pub fn GetTokenInformation(
		&self,
		information_class: co::TOKEN_INFORMATION_CLASS,
	) -> SysResult<TokenInfo<'_, '_, '_, '_, '_, '_>> {
		let mut num_bytes = 0u32;
		match BoolRet(unsafe {
			ffi::GetTokenInformation(
				self.ptr(),
				information_class.raw(),
				std::ptr::null_mut(),
				0,
				&mut num_bytes,
			)
		})
		.to_sysresult()
		{
			Err(err) => match err {
				// Some TOKEN_INFORMATION_CLASS (like Elevation) will return BAD_LENGTH.
				co::ERROR::INSUFFICIENT_BUFFER | co::ERROR::BAD_LENGTH => {}, // all good
				err => return Err(err),
			},
			Ok(_) => return Err(co::ERROR::UNIDENTIFIED_ERROR), // should never happen
		};

		match information_class {
			co::TOKEN_INFORMATION_CLASS::User => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::User(buf)),
			co::TOKEN_INFORMATION_CLASS::Groups => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::Groups(buf)),
			co::TOKEN_INFORMATION_CLASS::Privileges => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::Privileges(buf)),
			co::TOKEN_INFORMATION_CLASS::Owner => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::Owner(buf)),
			co::TOKEN_INFORMATION_CLASS::PrimaryGroup => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::PrimaryGroup(buf)),
			co::TOKEN_INFORMATION_CLASS::DefaultDacl => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::DefaultDacl(buf)),
			co::TOKEN_INFORMATION_CLASS::Source => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::Source(buf)),
			co::TOKEN_INFORMATION_CLASS::Type => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::Type(buf)),
			co::TOKEN_INFORMATION_CLASS::ImpersonationLevel => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::ImpersonationLevel(buf)),
			co::TOKEN_INFORMATION_CLASS::Statistics => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::Statistics(buf)),
			co::TOKEN_INFORMATION_CLASS::RestrictedSids => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::RestrictedSids(buf)),
			co::TOKEN_INFORMATION_CLASS::SessionId => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::SessionId(buf)),
			co::TOKEN_INFORMATION_CLASS::GroupsAndPrivileges => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::GroupsAndPrivileges(buf)),
			co::TOKEN_INFORMATION_CLASS::SandBoxInert => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::SandBoxInert(buf)),
			co::TOKEN_INFORMATION_CLASS::Origin => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::Origin(buf)),
			co::TOKEN_INFORMATION_CLASS::ElevationType => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::ElevationType(buf)),
			co::TOKEN_INFORMATION_CLASS::LinkedToken => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::LinkedToken(buf)),
			co::TOKEN_INFORMATION_CLASS::Elevation => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::Elevation(buf)),
			co::TOKEN_INFORMATION_CLASS::HasRestrictions => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::HasRestrictions(buf)),
			co::TOKEN_INFORMATION_CLASS::AccessInformation => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::AccessInformation(buf)),
			co::TOKEN_INFORMATION_CLASS::VirtualizationAllowed => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::VirtualizationAllowed(buf)),
			co::TOKEN_INFORMATION_CLASS::VirtualizationEnabled => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::VirtualizationEnabled(buf)),
			co::TOKEN_INFORMATION_CLASS::IntegrityLevel => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::IntegrityLevel(buf)),
			co::TOKEN_INFORMATION_CLASS::UIAccess => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::UIAccess(buf)),
			co::TOKEN_INFORMATION_CLASS::MandatoryPolicy => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::MandatoryPolicy(buf)),
			co::TOKEN_INFORMATION_CLASS::LogonSid => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::LogonSid(buf)),
			co::TOKEN_INFORMATION_CLASS::IsAppContainer => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::IsAppContainer(buf)),
			co::TOKEN_INFORMATION_CLASS::Capabilities => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::Capabilities(buf)),
			co::TOKEN_INFORMATION_CLASS::AppContainerNumber => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::AppContainerNumber(buf)),
			co::TOKEN_INFORMATION_CLASS::DeviceClaimAttributes => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::DeviceClaimAttributes(buf)),
			co::TOKEN_INFORMATION_CLASS::DeviceGroups => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::DeviceGroups(buf)),
			co::TOKEN_INFORMATION_CLASS::RestrictedDeviceGroups => self
				.get_token_information_raw(&mut num_bytes, information_class)
				.map(|buf| TokenInfo::RestrictedDeviceGroups(buf)),
			_ => panic!("co::TOKEN_INFORMATION_CLASS not implemented yet: {}", information_class),
		}
	}

	fn get_token_information_raw<T>(
		&self,
		num_bytes: &mut u32,
		information_class: co::TOKEN_INFORMATION_CLASS,
	) -> SysResult<T> {
		let mut buf = MaybeUninit::<T>::uninit();
		unsafe {
			BoolRet(ffi::GetTokenInformation(
				self.ptr(),
				information_class.raw(),
				buf.as_mut_ptr() as _,
				std::mem::size_of::<T>() as _,
				num_bytes,
			))
			.to_sysresult()
			.map(|_| buf.assume_init())
		}
	}

	/// [`ImpersonateLoggedOnUser`](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-impersonateloggedonuser)
	/// function.
	pub fn ImpersonateLoggedOnUser(&self) -> SysResult<()> {
		BoolRet(unsafe { ffi::ImpersonateLoggedOnUser(self.ptr()) }).to_sysresult()
	}

	/// [`IsTokenRestricted`](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-istokenrestricted)
	/// function.
	#[must_use]
	pub fn IsTokenRestricted(&self) -> SysResult<bool> {
		match unsafe { ffi::IsTokenRestricted(self.ptr()) } {
			0 => match GetLastError() {
				co::ERROR::SUCCESS => Ok(false), // actual false
				err => Err(err),
			},
			_ => Ok(true),
		}
	}
}
