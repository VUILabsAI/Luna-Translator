//! Windows Named Pipe security (strict owner + SYSTEM + Administrators DACL,
//! `first_pipe_instance` hijack prevention) and Job Object lifecycle binding.

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::mem::size_of;

    use tokio::net::windows::named_pipe::{NamedPipeServer, PipeMode, ServerOptions};
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, LocalFree, FALSE, HANDLE, HLOCAL};
    use windows::Win32::Security::Authorization::{
        ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
        SDDL_REVISION_1,
    };
    use windows::Win32::Security::{
        GetTokenInformation, TokenUser, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY,
        TOKEN_USER,
    };
    use windows::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    fn sid_from_token(token: HANDLE) -> Result<String, String> {
        unsafe {
            let mut needed = 0u32;
            let _ = GetTokenInformation(token, TokenUser, None, 0, &mut needed);
            if needed == 0 {
                return Err("GetTokenInformation returned 0 bytes".into());
            }
            let mut buf = vec![0u8; needed as usize];
            GetTokenInformation(
                token,
                TokenUser,
                Some(buf.as_mut_ptr() as *mut c_void),
                needed,
                &mut needed,
            )
            .map_err(|e| format!("GetTokenInformation(TokenUser) failed: {e}"))?;

            let user = &*(buf.as_ptr() as *const TOKEN_USER);
            let mut sid_str = PWSTR::null();
            ConvertSidToStringSidW(user.User.Sid, &mut sid_str)
                .map_err(|e| format!("ConvertSidToStringSidW failed: {e}"))?;
            let out = sid_str.to_string().unwrap_or_default();
            let _ = LocalFree(HLOCAL(sid_str.0 as *mut c_void));
            if out.is_empty() {
                Err("empty SID string".into())
            } else {
                Ok(out)
            }
        }
    }

    pub fn current_user_sid_string() -> Result<String, String> {
        unsafe {
            let mut token = HANDLE::default();
            OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)
                .map_err(|e| format!("OpenProcessToken failed: {e}"))?;
            let res = sid_from_token(token);
            let _ = CloseHandle(token);
            res
        }
    }

    pub fn verify_pipe_server_same_user(raw_handle: *mut c_void) -> Result<(), String> {
        use windows::Win32::System::Pipes::GetNamedPipeServerProcessId;
        use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
        let expected_sid = current_user_sid_string()?;
        unsafe {
            let mut server_pid = 0u32;
            GetNamedPipeServerProcessId(HANDLE(raw_handle), &mut server_pid)
                .map_err(|e| format!("GetNamedPipeServerProcessId failed: {e}"))?;
            let proc_h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, server_pid)
                .map_err(|e| format!("OpenProcess(server pid={server_pid}) failed: {e}"))?;
            let mut tok = HANDLE::default();
            let tok_res = OpenProcessToken(proc_h, TOKEN_QUERY, &mut tok);
            let _ = CloseHandle(proc_h);
            tok_res.map_err(|e| format!("OpenProcessToken(server pid={server_pid}) failed: {e}"))?;
            let sid_res = sid_from_token(tok);
            let _ = CloseHandle(tok);
            let server_sid = sid_res?;
            if server_sid != expected_sid {
                return Err(format!(
                    "refusing pipe server owned by unexpected SID (pid={server_pid})"
                ));
            }
            Ok(())
        }
    }

    pub fn default_pipe_name() -> String {
        let key = current_user_sid_string()
            .or_else(|_| std::env::var("USERNAME"))
            .unwrap_or_else(|_| "default".into());
        luna_win_core::default_daemon_pipe_name(&key)
    }

    pub fn create_owner_only_pipe(
        pipe_name: &str,
        first_instance: bool,
        max_instances: Option<usize>,
    ) -> Result<NamedPipeServer, String> {
        let validated = luna_win_core::validate_pipe_name(pipe_name)?;
        let sid = current_user_sid_string()?;
        // Protected DACL: grant Full Control ONLY to SYSTEM (SY), Built-in Administrators (BA),
        // and the current user SID. Everyone / Users / Authenticated Users are excluded.
        let sddl = format!("D:P(A;;GA;;;SY)(A;;GA;;;BA)(A;;GA;;;{sid})");
        let sddl_wide: Vec<u16> = sddl.encode_utf16().chain(std::iter::once(0)).collect();

        let mut sd = PSECURITY_DESCRIPTOR::default();
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                PCWSTR(sddl_wide.as_ptr()),
                SDDL_REVISION_1,
                &mut sd,
                None,
            )
            .map_err(|e| format!("ConvertStringSecurityDescriptorToSecurityDescriptorW failed: {e}"))?;
        }

        let mut sa = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd.0,
            bInheritHandle: FALSE,
        };

        let mut opts = ServerOptions::new();
        opts.first_pipe_instance(first_instance)
            .pipe_mode(PipeMode::Byte)
            .access_inbound(true)
            .access_outbound(true)
            .in_buffer_size(65536)
            .out_buffer_size(65536);
        if let Some(m) = max_instances {
            opts.max_instances(m);
        }

        let created = unsafe {
            opts.create_with_security_attributes_raw(
                &validated,
                &mut sa as *mut SECURITY_ATTRIBUTES as *mut c_void,
            )
        };
        unsafe {
            let _ = LocalFree(HLOCAL(sd.0));
        }

        created.map_err(|e| {
            let code = e.raw_os_error();
            if first_instance && matches!(code, Some(5) | Some(183) | Some(231)) {
                format!("another daemon or process already owns pipe {validated}")
            } else {
                format!("failed to create named pipe {validated}: {e}")
            }
        })
    }

    pub struct KillOnCloseJob(HANDLE);
    unsafe impl Send for KillOnCloseJob {}
    unsafe impl Sync for KillOnCloseJob {}

    impl KillOnCloseJob {
        pub fn new() -> Result<Self, String> {
            let handle = unsafe { CreateJobObjectW(None, None) }
                .map_err(|e| format!("CreateJobObjectW failed: {e}"))?;
            let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let res = unsafe {
                SetInformationJobObject(
                    handle,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const c_void,
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                )
            };
            if let Err(e) = res {
                unsafe {
                    let _ = CloseHandle(handle);
                }
                return Err(format!("SetInformationJobObject failed: {e}"));
            }
            Ok(Self(handle))
        }

        pub fn assign_raw_handle(&self, raw_proc: *mut c_void) -> Result<(), String> {
            unsafe {
                AssignProcessToJobObject(self.0, HANDLE(raw_proc))
                    .map_err(|e| format!("AssignProcessToJobObject failed: {e}"))
            }
        }
    }

    impl Drop for KillOnCloseJob {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

#[cfg(windows)]
pub use imp::{create_owner_only_pipe, default_pipe_name, verify_pipe_server_same_user, KillOnCloseJob};

#[cfg(not(windows))]
pub fn default_pipe_name() -> String {
    let user = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "default".into());
    luna_win_core::default_daemon_pipe_name(&user)
}

#[cfg(not(windows))]
pub struct KillOnCloseJob;

#[cfg(not(windows))]
impl KillOnCloseJob {
    pub fn new() -> Result<Self, String> {
        Ok(Self)
    }
    pub fn assign_raw_handle(&self, _raw_proc: *mut std::ffi::c_void) -> Result<(), String> {
        Ok(())
    }
}
