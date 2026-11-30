//! Simulated Windows memory and native calls shared by the macro emulators.

use base64::Engine as _;
use base64::engine::general_purpose;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const PAGE_SIZE: usize = 4096;
const BYTE_LITERAL_PREVIEW_LIMIT: usize = 4096;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MemoryRecord {
    pub base: usize,
    pub size: usize,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct WindowsValue {
    pub text: String,
    pub unwrapped_text: String,
    pub number: Option<f64>,
    pub bytes: Vec<u8>,
}

impl WindowsValue {
    pub fn new(
        text: impl Into<String>,
        unwrapped_text: impl Into<String>,
        number: Option<f64>,
        bytes: Vec<u8>,
    ) -> Self {
        Self {
            text: text.into(),
            unwrapped_text: unwrapped_text.into(),
            number,
            bytes,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub enum WindowsStatus {
    FullEvaluation,
    PartialEvaluation,
    Error,
}

#[derive(Clone, Debug)]
pub struct WindowsOutcome {
    pub status: WindowsStatus,
    pub return_value: f64,
    pub data_argument_index: Option<usize>,
    pub replacement_argument: Option<(usize, WindowsRenderedArgument)>,
}

impl WindowsOutcome {
    fn full(return_value: f64) -> Self {
        Self {
            status: WindowsStatus::FullEvaluation,
            return_value,
            data_argument_index: None,
            replacement_argument: None,
        }
    }

    fn partial(return_value: f64) -> Self {
        Self {
            status: WindowsStatus::PartialEvaluation,
            return_value,
            data_argument_index: None,
            replacement_argument: None,
        }
    }

    fn memory_write(ok: bool, data_argument_index: usize) -> Self {
        Self {
            status: if ok {
                WindowsStatus::FullEvaluation
            } else {
                WindowsStatus::Error
            },
            return_value: 0.0,
            data_argument_index: Some(data_argument_index),
            replacement_argument: None,
        }
    }
}

#[derive(Clone, Debug)]
pub enum WindowsRenderedArgument {
    Bytes(Vec<u8>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WindowsWarningKind {
    MemoryCaptureLimit,
}

#[derive(Clone, Debug)]
pub struct WindowsWarning {
    pub kind: WindowsWarningKind,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct WindowsCall {
    pub module: String,
    pub procedure: String,
    pub args: Vec<String>,
    pub status: WindowsStatus,
    pub return_value: f64,
    pub rendered_return_value: String,
}

#[derive(Clone, Debug)]
pub struct WindowsRuntime {
    memory: Vec<MemoryRecord>,
    warnings: Vec<WindowsWarning>,
    calls: Vec<WindowsCall>,
    max_memory_capture_bytes: usize,
}

struct CopySource {
    bytes: Vec<u8>,
    replacement: Option<WindowsRenderedArgument>,
}

impl Default for WindowsRuntime {
    fn default() -> Self {
        Self {
            memory: Vec::new(),
            warnings: Vec::new(),
            calls: Vec::new(),
            max_memory_capture_bytes: 1024 * 1024,
        }
    }
}

impl WindowsRuntime {
    pub fn memory(&self) -> &[MemoryRecord] {
        &self.memory
    }

    pub fn drain_warnings(&mut self) -> Vec<WindowsWarning> {
        self.warnings.drain(..).collect()
    }

    pub fn drain_calls(&mut self) -> Vec<WindowsCall> {
        self.calls.drain(..).collect()
    }

    pub fn allocate_memory(&mut self, requested_base: usize, size: usize) -> usize {
        // Win32 `VirtualAlloc`: a null `lpAddress` lets the system choose the
        // allocation address. Keep it deterministic but non-null so later
        // pointer arithmetic and memory writes can be traced.
        let mut base_addr = if requested_base == 0 {
            PAGE_SIZE
        } else {
            requested_base
        };
        let size = virtual_alloc_region_size(base_addr, size);
        if self
            .memory
            .iter()
            .any(|rec| rec.base <= base_addr && base_addr <= rec.base.saturating_add(rec.size))
        {
            base_addr = self
                .memory
                .iter()
                .map(|rec| rec.base.saturating_add(rec.size))
                .max()
                .unwrap_or(0)
                .saturating_add(PAGE_SIZE);
        }
        self.memory.push(MemoryRecord {
            base: base_addr,
            size,
            data: Vec::new(),
        });
        base_addr
    }

    pub fn write_memory(&mut self, base_address: usize, data: &[u8], size: usize) -> bool {
        for rec in &mut self.memory {
            let Some(write_end) = base_address.checked_add(size) else {
                continue;
            };
            let Some(record_end) = rec.base.checked_add(rec.size) else {
                continue;
            };
            if rec.base <= base_address && write_end <= record_end {
                let offset = base_address - rec.base;
                let capture_len = size.min(data.len());
                if offset >= self.max_memory_capture_bytes || capture_len == 0 {
                    if capture_len > 0 {
                        self.warnings.push(WindowsWarning {
                            kind: WindowsWarningKind::MemoryCaptureLimit,
                            message: format!(
                                "skipping memory write capture beyond {} bytes",
                                self.max_memory_capture_bytes
                            ),
                        });
                    }
                    return true;
                }
                let capture_end = offset.saturating_add(capture_len);
                let capped_end = capture_end.min(self.max_memory_capture_bytes);
                let truncated_capture = capped_end < capture_end;
                if rec.data.len() < capped_end {
                    rec.data.resize(capped_end, 0);
                }
                rec.data[offset..capped_end].copy_from_slice(&data[..capped_end - offset]);
                if truncated_capture {
                    self.warnings.push(WindowsWarning {
                        kind: WindowsWarningKind::MemoryCaptureLimit,
                        message: format!(
                            "truncating captured memory write to {} bytes",
                            self.max_memory_capture_bytes
                        ),
                    });
                }
                return true;
            }
        }
        false
    }

    pub fn read_memory_bytes(&self, base_address: usize, size: usize) -> Option<Vec<u8>> {
        for rec in &self.memory {
            let read_end = base_address.checked_add(size)?;
            let record_end = rec.base.checked_add(rec.size)?;
            if rec.base <= base_address && read_end <= record_end {
                let offset = base_address - rec.base;
                if read_end - rec.base > rec.data.len() {
                    return None;
                }
                return Some(rec.data[offset..offset + size].to_vec());
            }
        }
        None
    }

    pub fn memset(&mut self, args: &[WindowsValue]) -> WindowsOutcome {
        if args.len() < 3 {
            return WindowsOutcome::partial(0.0);
        }
        let dst = native_usize(&args[0], 0.0);
        let value = native_usize(&args[1], 0.0) as u8;
        let size = native_usize(&args[2], 0.0);
        let bytes = vec![value; size];
        let ok = self.write_memory(dst, &bytes, size);
        WindowsOutcome {
            status: if ok {
                WindowsStatus::FullEvaluation
            } else {
                WindowsStatus::Error
            },
            return_value: if ok { dst as f64 } else { 0.0 },
            data_argument_index: None,
            replacement_argument: None,
        }
    }

    pub fn virtual_alloc(&mut self, base: &WindowsValue, size: &WindowsValue) -> WindowsOutcome {
        let base = nonnegative_usize(base, 0.0);
        let size = nonnegative_usize(size, 0.0);
        WindowsOutcome::full(self.allocate_memory(base, size) as f64)
    }

    pub fn virtual_alloc_ex(&mut self, args: &[WindowsValue]) -> WindowsOutcome {
        if args.len() < 3 {
            return WindowsOutcome::partial(0.0);
        }
        self.virtual_alloc(&args[1], &args[2])
    }

    pub fn rtl_copy_memory(&mut self, args: &[WindowsValue]) -> WindowsOutcome {
        if args.len() < 3 {
            return WindowsOutcome::partial(0.0);
        }
        let dst = native_usize(&args[0], 0.0);
        let size = native_usize(&args[2], args[1].bytes.len() as f64);
        let Some(source) = self.copy_source_bytes(&args[1], size) else {
            return WindowsOutcome::partial(0.0);
        };
        let ok = self.write_memory(dst, &source.bytes, size);
        WindowsOutcome {
            replacement_argument: source.replacement.map(|replacement| (1, replacement)),
            ..WindowsOutcome::memory_write(ok, 1)
        }
    }

    fn copy_memory(&mut self, args: &[WindowsValue]) -> WindowsOutcome {
        if args.len() < 3 {
            return WindowsOutcome::partial(0.0);
        }
        let size = native_usize(&args[2], args[1].bytes.len() as f64);
        let Some(source) = self.copy_source_bytes(&args[1], size) else {
            return WindowsOutcome::partial(0.0);
        };
        if let Some(dst) = args[0].number {
            let dst = dst as usize;
            let ok = self.write_memory(dst, &source.bytes, size);
            return WindowsOutcome {
                return_value: if ok { dst as f64 } else { 0.0 },
                replacement_argument: source.replacement.map(|replacement| (1, replacement)),
                ..WindowsOutcome::memory_write(ok, 1)
            };
        }
        WindowsOutcome::full(0.0)
    }

    fn copy_source_bytes(&self, source: &WindowsValue, size: usize) -> Option<CopySource> {
        if !source.bytes.is_empty() {
            return Some(CopySource {
                bytes: source.bytes[..size.min(source.bytes.len())].to_vec(),
                replacement: None,
            });
        }
        let src = source.number?;
        if src < 0.0 || src.fract() != 0.0 {
            return None;
        }
        if let Some(bytes) = self.read_memory_bytes(src as usize, size) {
            return Some(CopySource {
                bytes,
                replacement: None,
            });
        }
        // special case: if no source buffer resolves, use the scalar as the buffer
        // only for a one-byte copy.
        // sha256: 031b486981fb8797ae204b3ff84c9c9d4dc82082f9857d320d3c553f8f61fc6a
        (size == 1 && (0.0..=255.0).contains(&src)).then_some(CopySource {
            bytes: vec![src as u8],
            replacement: Some(WindowsRenderedArgument::Bytes(vec![src as u8])),
        })
    }

    pub fn write_process_memory(&mut self, args: &[WindowsValue]) -> WindowsOutcome {
        if args.len() < 5 {
            return WindowsOutcome::partial(0.0);
        }
        let dst = native_usize(&args[1], 0.0);
        let size = native_usize(&args[3], args[2].bytes.len() as f64);
        let buffer = if args[2].bytes.is_empty() {
            scalar_signed_byte_buffer(&args[2], size).unwrap_or_default()
        } else {
            args[2].bytes.clone()
        };
        let ok = self.write_memory(dst, &buffer, size);
        WindowsOutcome {
            status: if ok {
                WindowsStatus::FullEvaluation
            } else {
                WindowsStatus::Error
            },
            return_value: if ok { 1.0 } else { 0.0 },
            data_argument_index: Some(2),
            replacement_argument: (!buffer.is_empty())
                .then_some((2, WindowsRenderedArgument::Bytes(buffer))),
        }
    }

    fn write_file(&mut self, args: &[WindowsValue]) -> WindowsOutcome {
        if args.len() < 3 {
            return WindowsOutcome::partial(0.0);
        }
        let size = nonnegative_usize(&args[2], args[1].bytes.len() as f64);
        if !args[1].bytes.is_empty() {
            return WindowsOutcome {
                replacement_argument: Some((
                    1,
                    WindowsRenderedArgument::Bytes(
                        args[1].bytes[..size.min(args[1].bytes.len())].to_vec(),
                    ),
                )),
                ..WindowsOutcome::full(1.0)
            };
        }
        if let Some(byte) = scalar_byte_buffer(&args[1], size) {
            return WindowsOutcome {
                replacement_argument: Some((1, WindowsRenderedArgument::Bytes(vec![byte]))),
                ..WindowsOutcome::full(1.0)
            };
        }
        WindowsOutcome::full(1.0)
    }

    pub fn crypt_string_to_binary(&mut self, args: &[WindowsValue]) -> WindowsOutcome {
        if args.len() < 7 {
            return WindowsOutcome::partial(0.0);
        }
        let flags = native_usize(&args[2], 0.0) as u32;
        let Some(decoded) = decode_crypt_string_input(&args[0], &args[1], flags) else {
            return WindowsOutcome::partial(0.0);
        };
        let size = nonnegative_usize(&args[4], decoded.len() as f64).min(decoded.len());
        let decoded = decoded[..size].to_vec();
        let ok = self.write_memory(native_usize(&args[3], 0.0), &decoded, size);
        WindowsOutcome {
            status: if ok {
                WindowsStatus::FullEvaluation
            } else {
                WindowsStatus::Error
            },
            return_value: if ok { 1.0 } else { 0.0 },
            data_argument_index: None,
            replacement_argument: Some((0, WindowsRenderedArgument::Bytes(decoded))),
        }
    }

    fn fill_memory(&mut self, args: &[WindowsValue]) -> WindowsOutcome {
        if args.len() < 3 {
            return WindowsOutcome::partial(0.0);
        }
        let dst = native_usize(&args[0], 0.0);
        let size = native_usize(&args[1], 0.0);
        let value = native_usize(&args[2], 0.0) as u8;
        let ok = self.write_memory(dst, &vec![value; size], size);
        WindowsOutcome {
            status: if ok {
                WindowsStatus::FullEvaluation
            } else {
                WindowsStatus::Error
            },
            return_value: 0.0,
            data_argument_index: None,
            replacement_argument: None,
        }
    }

    fn successful_handle() -> WindowsOutcome {
        WindowsOutcome::full(1.0)
    }

    fn successful_pointer() -> WindowsOutcome {
        WindowsOutcome::full(4096.0)
    }

    pub fn call(
        &mut self,
        module: &str,
        procedure: &str,
        args: &[WindowsValue],
    ) -> Option<WindowsOutcome> {
        let module = normalized_module_name(module);
        let procedure = procedure.trim();
        if module.is_empty() || procedure.is_empty() {
            return None;
        }
        let outcome = if module.eq_ignore_ascii_case("kernel32")
            && procedure.eq_ignore_ascii_case("VirtualAlloc")
        {
            match (args.first(), args.get(1)) {
                (Some(base), Some(size)) => self.virtual_alloc(base, size),
                _ => WindowsOutcome::partial(0.0),
            }
        } else if module.eq_ignore_ascii_case("kernel32")
            && procedure.eq_ignore_ascii_case("VirtualAllocEx")
        {
            self.virtual_alloc_ex(args)
        } else if module.eq_ignore_ascii_case("kernel32")
            && matches_ignore_ascii_case(procedure, &["RtlCopyMemory", "RtlMoveMemory"])
        {
            self.rtl_copy_memory(args)
        } else if module.eq_ignore_ascii_case("msvcrt")
            && matches_ignore_ascii_case(procedure, &["memcpy", "memmove"])
        {
            self.copy_memory(args)
        } else if module.eq_ignore_ascii_case("kernel32")
            && procedure.eq_ignore_ascii_case("WriteProcessMemory")
        {
            self.write_process_memory(args)
        } else if module.eq_ignore_ascii_case("kernel32")
            && matches_ignore_ascii_case(procedure, &["LoadLibraryA", "LoadLibraryW"])
        {
            Self::successful_handle()
        } else if module.eq_ignore_ascii_case("kernel32")
            && procedure.eq_ignore_ascii_case("GetProcAddress")
        {
            Self::successful_pointer()
        } else if module.eq_ignore_ascii_case("kernel32")
            && matches_ignore_ascii_case(procedure, &["VirtualProtect", "VirtualProtectEx"])
        {
            WindowsOutcome::full(1.0)
        } else if module.eq_ignore_ascii_case("kernel32")
            && matches_ignore_ascii_case(
                procedure,
                &["CreateProcess", "CreateProcessA", "CreateProcessW"],
            )
        {
            WindowsOutcome::full(1.0)
        } else if module.eq_ignore_ascii_case("kernel32")
            && matches_ignore_ascii_case(procedure, &["CreateThread", "CreateRemoteThread"])
        {
            Self::successful_handle()
        } else if module.eq_ignore_ascii_case("kernel32")
            && matches_ignore_ascii_case(procedure, &["CreateDirectoryA", "CreateDirectoryW"])
        {
            WindowsOutcome::full(1.0)
        } else if module.eq_ignore_ascii_case("kernel32")
            && matches_ignore_ascii_case(
                procedure,
                &["GetTempPathA", "GetTempPathW", "GetTempPath"],
            )
        {
            // Win32 `GetTempPath*` returns the string length copied into the
            // caller-provided buffer. We do not mutate VBA ByRef buffers here;
            // keep a deterministic non-zero length so assignment flow can
            // continue without pretending that a real filesystem was queried.
            WindowsOutcome::full(16.0)
        } else if module.eq_ignore_ascii_case("kernel32")
            && matches_ignore_ascii_case(
                procedure,
                &["GetTempFileNameA", "GetTempFileNameW", "GetTempFileName"],
            )
        {
            // Win32 `GetTempFileName*` returns non-zero on success.
            WindowsOutcome::full(1.0)
        } else if module.eq_ignore_ascii_case("kernel32")
            && procedure.eq_ignore_ascii_case("GetTickCount")
        {
            // Win32 `GetTickCount` returns milliseconds since system startup.
            // Use a deterministic one-hour uptime so simple anti-sandbox
            // checks do not treat the emulated host as a just-booted machine.
            WindowsOutcome::full(3_600_000.0)
        } else if module.eq_ignore_ascii_case("kernel32")
            && matches_ignore_ascii_case(procedure, &["CreateFileA", "CreateFileW", "CreateFile"])
        {
            Self::successful_handle()
        } else if module.eq_ignore_ascii_case("kernel32")
            && procedure.eq_ignore_ascii_case("WriteFile")
        {
            self.write_file(args)
        } else if module.eq_ignore_ascii_case("kernel32")
            && procedure.eq_ignore_ascii_case("OpenProcess")
        {
            Self::successful_handle()
        } else if module.eq_ignore_ascii_case("kernel32")
            && matches_ignore_ascii_case(procedure, &["TerminateProcess", "CloseHandle"])
        {
            WindowsOutcome::full(1.0)
        } else if module.eq_ignore_ascii_case("kernel32")
            && procedure.eq_ignore_ascii_case("RtlFillMemory")
        {
            self.fill_memory(args)
        } else if module.eq_ignore_ascii_case("ntdll") && procedure.eq_ignore_ascii_case("memset") {
            self.memset(args)
        } else {
            WindowsOutcome::partial(0.0)
        };
        let signature = windows_function_signature(&module, procedure);
        let mut rendered_args = render_windows_args(args, signature, &self.memory);
        if let Some((index, replacement)) = outcome.replacement_argument.as_ref()
            && let Some(rendered) = rendered_args.get_mut(*index)
        {
            let name = signature
                .and_then(|sig| sig.args.get(*index))
                .map(|spec| spec.name);
            *rendered = render_replacement_argument(name, replacement);
        }
        self.calls.push(WindowsCall {
            module: module.to_ascii_lowercase(),
            procedure: procedure.to_string(),
            args: rendered_args,
            status: outcome.status.clone(),
            rendered_return_value: render_windows_return(outcome.return_value, signature),
            return_value: outcome.return_value,
        });
        Some(outcome)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WindowsArgumentKind {
    Buffer,
    Flags,
    Handle,
    Number,
    Pointer,
    Size,
}

#[derive(Clone, Copy, Debug)]
struct WindowsArgumentSpec {
    name: &'static str,
    kind: WindowsArgumentKind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WindowsReturnKind {
    Bool,
    Number,
    Pointer,
    Void,
}

#[derive(Clone, Copy, Debug)]
struct WindowsFunctionSignature {
    args: &'static [WindowsArgumentSpec],
    return_kind: WindowsReturnKind,
}

const VIRTUAL_ALLOC_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "lpAddress",
        kind: WindowsArgumentKind::Pointer,
    },
    WindowsArgumentSpec {
        name: "dwSize",
        kind: WindowsArgumentKind::Size,
    },
    WindowsArgumentSpec {
        name: "flAllocationType",
        kind: WindowsArgumentKind::Flags,
    },
    WindowsArgumentSpec {
        name: "flProtect",
        kind: WindowsArgumentKind::Flags,
    },
];

// Win32 `VirtualAllocEx`:
// https://learn.microsoft.com/windows/win32/api/memoryapi/nf-memoryapi-virtualallocex
const VIRTUAL_ALLOC_EX_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "hProcess",
        kind: WindowsArgumentKind::Handle,
    },
    WindowsArgumentSpec {
        name: "lpAddress",
        kind: WindowsArgumentKind::Pointer,
    },
    WindowsArgumentSpec {
        name: "dwSize",
        kind: WindowsArgumentKind::Size,
    },
    WindowsArgumentSpec {
        name: "flAllocationType",
        kind: WindowsArgumentKind::Flags,
    },
    WindowsArgumentSpec {
        name: "flProtect",
        kind: WindowsArgumentKind::Flags,
    },
];

const RTL_COPY_MEMORY_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "Destination",
        kind: WindowsArgumentKind::Pointer,
    },
    WindowsArgumentSpec {
        name: "Source",
        kind: WindowsArgumentKind::Buffer,
    },
    WindowsArgumentSpec {
        name: "Length",
        kind: WindowsArgumentKind::Size,
    },
];

const WRITE_PROCESS_MEMORY_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "hProcess",
        kind: WindowsArgumentKind::Handle,
    },
    WindowsArgumentSpec {
        name: "lpBaseAddress",
        kind: WindowsArgumentKind::Pointer,
    },
    WindowsArgumentSpec {
        name: "lpBuffer",
        kind: WindowsArgumentKind::Buffer,
    },
    WindowsArgumentSpec {
        name: "nSize",
        kind: WindowsArgumentKind::Size,
    },
    WindowsArgumentSpec {
        name: "lpNumberOfBytesWritten",
        kind: WindowsArgumentKind::Pointer,
    },
];

const MEMSET_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "dest",
        kind: WindowsArgumentKind::Pointer,
    },
    WindowsArgumentSpec {
        name: "c",
        kind: WindowsArgumentKind::Number,
    },
    WindowsArgumentSpec {
        name: "count",
        kind: WindowsArgumentKind::Size,
    },
];

const LOAD_LIBRARY_ARGS: &[WindowsArgumentSpec] = &[WindowsArgumentSpec {
    name: "lpLibFileName",
    kind: WindowsArgumentKind::Number,
}];

const GET_PROC_ADDRESS_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "hModule",
        kind: WindowsArgumentKind::Handle,
    },
    WindowsArgumentSpec {
        name: "lpProcName",
        kind: WindowsArgumentKind::Number,
    },
];

const VIRTUAL_PROTECT_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "lpAddress",
        kind: WindowsArgumentKind::Pointer,
    },
    WindowsArgumentSpec {
        name: "dwSize",
        kind: WindowsArgumentKind::Size,
    },
    WindowsArgumentSpec {
        name: "flNewProtect",
        kind: WindowsArgumentKind::Flags,
    },
    WindowsArgumentSpec {
        name: "lpflOldProtect",
        kind: WindowsArgumentKind::Pointer,
    },
];

const OPEN_PROCESS_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "dwDesiredAccess",
        kind: WindowsArgumentKind::Flags,
    },
    WindowsArgumentSpec {
        name: "bInheritHandle",
        kind: WindowsArgumentKind::Number,
    },
    WindowsArgumentSpec {
        name: "dwProcessId",
        kind: WindowsArgumentKind::Number,
    },
];

// Win32 `CreateThread`:
// https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-createthread
const CREATE_THREAD_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "lpThreadAttributes",
        kind: WindowsArgumentKind::Pointer,
    },
    WindowsArgumentSpec {
        name: "dwStackSize",
        kind: WindowsArgumentKind::Size,
    },
    WindowsArgumentSpec {
        name: "lpStartAddress",
        kind: WindowsArgumentKind::Pointer,
    },
    WindowsArgumentSpec {
        name: "lpParameter",
        kind: WindowsArgumentKind::Pointer,
    },
    WindowsArgumentSpec {
        name: "dwCreationFlags",
        kind: WindowsArgumentKind::Flags,
    },
    WindowsArgumentSpec {
        name: "lpThreadId",
        kind: WindowsArgumentKind::Pointer,
    },
];

// Win32 `CreateRemoteThread`:
// https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-createremotethread
const CREATE_REMOTE_THREAD_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "hProcess",
        kind: WindowsArgumentKind::Handle,
    },
    WindowsArgumentSpec {
        name: "lpThreadAttributes",
        kind: WindowsArgumentKind::Pointer,
    },
    WindowsArgumentSpec {
        name: "dwStackSize",
        kind: WindowsArgumentKind::Size,
    },
    WindowsArgumentSpec {
        name: "lpStartAddress",
        kind: WindowsArgumentKind::Pointer,
    },
    WindowsArgumentSpec {
        name: "lpParameter",
        kind: WindowsArgumentKind::Pointer,
    },
    WindowsArgumentSpec {
        name: "dwCreationFlags",
        kind: WindowsArgumentKind::Flags,
    },
    WindowsArgumentSpec {
        name: "lpThreadId",
        kind: WindowsArgumentKind::Pointer,
    },
];

const CREATE_DIRECTORY_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "lpPathName",
        kind: WindowsArgumentKind::Number,
    },
    WindowsArgumentSpec {
        name: "lpSecurityAttributes",
        kind: WindowsArgumentKind::Pointer,
    },
];

const GET_TEMP_PATH_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "nBufferLength",
        kind: WindowsArgumentKind::Size,
    },
    WindowsArgumentSpec {
        name: "lpBuffer",
        kind: WindowsArgumentKind::Buffer,
    },
];

const GET_TEMP_FILE_NAME_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "lpPathName",
        kind: WindowsArgumentKind::Number,
    },
    WindowsArgumentSpec {
        name: "lpPrefixString",
        kind: WindowsArgumentKind::Number,
    },
    WindowsArgumentSpec {
        name: "uUnique",
        kind: WindowsArgumentKind::Number,
    },
    WindowsArgumentSpec {
        name: "lpTempFileName",
        kind: WindowsArgumentKind::Buffer,
    },
];

const CREATE_FILE_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "lpFileName",
        kind: WindowsArgumentKind::Number,
    },
    WindowsArgumentSpec {
        name: "dwDesiredAccess",
        kind: WindowsArgumentKind::Flags,
    },
    WindowsArgumentSpec {
        name: "dwShareMode",
        kind: WindowsArgumentKind::Flags,
    },
    WindowsArgumentSpec {
        name: "lpSecurityAttributes",
        kind: WindowsArgumentKind::Pointer,
    },
    WindowsArgumentSpec {
        name: "dwCreationDisposition",
        kind: WindowsArgumentKind::Number,
    },
    WindowsArgumentSpec {
        name: "dwFlagsAndAttributes",
        kind: WindowsArgumentKind::Flags,
    },
    WindowsArgumentSpec {
        name: "hTemplateFile",
        kind: WindowsArgumentKind::Handle,
    },
];

const WRITE_FILE_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "hFile",
        kind: WindowsArgumentKind::Handle,
    },
    WindowsArgumentSpec {
        name: "lpBuffer",
        kind: WindowsArgumentKind::Buffer,
    },
    WindowsArgumentSpec {
        name: "nNumberOfBytesToWrite",
        kind: WindowsArgumentKind::Size,
    },
    WindowsArgumentSpec {
        name: "lpNumberOfBytesWritten",
        kind: WindowsArgumentKind::Pointer,
    },
    WindowsArgumentSpec {
        name: "lpOverlapped",
        kind: WindowsArgumentKind::Pointer,
    },
];

const HANDLE_BOOL_ARGS: &[WindowsArgumentSpec] = &[WindowsArgumentSpec {
    name: "hObject",
    kind: WindowsArgumentKind::Handle,
}];

const RTL_FILL_MEMORY_ARGS: &[WindowsArgumentSpec] = &[
    WindowsArgumentSpec {
        name: "Destination",
        kind: WindowsArgumentKind::Pointer,
    },
    WindowsArgumentSpec {
        name: "Length",
        kind: WindowsArgumentKind::Size,
    },
    WindowsArgumentSpec {
        name: "Fill",
        kind: WindowsArgumentKind::Number,
    },
];

fn windows_function_signature(module: &str, procedure: &str) -> Option<WindowsFunctionSignature> {
    if module.eq_ignore_ascii_case("kernel32") && procedure.eq_ignore_ascii_case("VirtualAlloc") {
        Some(WindowsFunctionSignature {
            args: VIRTUAL_ALLOC_ARGS,
            return_kind: WindowsReturnKind::Pointer,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && procedure.eq_ignore_ascii_case("VirtualAllocEx")
    {
        Some(WindowsFunctionSignature {
            args: VIRTUAL_ALLOC_EX_ARGS,
            return_kind: WindowsReturnKind::Pointer,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && matches_ignore_ascii_case(procedure, &["RtlCopyMemory", "RtlMoveMemory"])
    {
        Some(WindowsFunctionSignature {
            args: RTL_COPY_MEMORY_ARGS,
            return_kind: WindowsReturnKind::Void,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && procedure.eq_ignore_ascii_case("WriteProcessMemory")
    {
        Some(WindowsFunctionSignature {
            args: WRITE_PROCESS_MEMORY_ARGS,
            return_kind: WindowsReturnKind::Bool,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && matches_ignore_ascii_case(procedure, &["LoadLibraryA", "LoadLibraryW"])
    {
        Some(WindowsFunctionSignature {
            args: LOAD_LIBRARY_ARGS,
            return_kind: WindowsReturnKind::Pointer,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && procedure.eq_ignore_ascii_case("GetProcAddress")
    {
        Some(WindowsFunctionSignature {
            args: GET_PROC_ADDRESS_ARGS,
            return_kind: WindowsReturnKind::Pointer,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && matches_ignore_ascii_case(procedure, &["VirtualProtect", "VirtualProtectEx"])
    {
        Some(WindowsFunctionSignature {
            args: VIRTUAL_PROTECT_ARGS,
            return_kind: WindowsReturnKind::Bool,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && matches_ignore_ascii_case(
            procedure,
            &["CreateProcess", "CreateProcessA", "CreateProcessW"],
        )
    {
        Some(WindowsFunctionSignature {
            args: &[],
            return_kind: WindowsReturnKind::Bool,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && procedure.eq_ignore_ascii_case("CreateThread")
    {
        Some(WindowsFunctionSignature {
            args: CREATE_THREAD_ARGS,
            return_kind: WindowsReturnKind::Pointer,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && procedure.eq_ignore_ascii_case("CreateRemoteThread")
    {
        Some(WindowsFunctionSignature {
            args: CREATE_REMOTE_THREAD_ARGS,
            return_kind: WindowsReturnKind::Pointer,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && matches_ignore_ascii_case(procedure, &["CreateDirectoryA", "CreateDirectoryW"])
    {
        Some(WindowsFunctionSignature {
            args: CREATE_DIRECTORY_ARGS,
            return_kind: WindowsReturnKind::Bool,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && matches_ignore_ascii_case(procedure, &["GetTempPathA", "GetTempPathW", "GetTempPath"])
    {
        Some(WindowsFunctionSignature {
            args: GET_TEMP_PATH_ARGS,
            return_kind: WindowsReturnKind::Number,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && matches_ignore_ascii_case(
            procedure,
            &["GetTempFileNameA", "GetTempFileNameW", "GetTempFileName"],
        )
    {
        Some(WindowsFunctionSignature {
            args: GET_TEMP_FILE_NAME_ARGS,
            return_kind: WindowsReturnKind::Bool,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && procedure.eq_ignore_ascii_case("GetTickCount")
    {
        Some(WindowsFunctionSignature {
            args: &[],
            return_kind: WindowsReturnKind::Number,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && matches_ignore_ascii_case(procedure, &["CreateFileA", "CreateFileW", "CreateFile"])
    {
        Some(WindowsFunctionSignature {
            args: CREATE_FILE_ARGS,
            return_kind: WindowsReturnKind::Pointer,
        })
    } else if module.eq_ignore_ascii_case("kernel32") && procedure.eq_ignore_ascii_case("WriteFile")
    {
        Some(WindowsFunctionSignature {
            args: WRITE_FILE_ARGS,
            return_kind: WindowsReturnKind::Bool,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && procedure.eq_ignore_ascii_case("OpenProcess")
    {
        Some(WindowsFunctionSignature {
            args: OPEN_PROCESS_ARGS,
            return_kind: WindowsReturnKind::Pointer,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && matches_ignore_ascii_case(procedure, &["TerminateProcess", "CloseHandle"])
    {
        Some(WindowsFunctionSignature {
            args: HANDLE_BOOL_ARGS,
            return_kind: WindowsReturnKind::Bool,
        })
    } else if module.eq_ignore_ascii_case("kernel32")
        && procedure.eq_ignore_ascii_case("RtlFillMemory")
    {
        Some(WindowsFunctionSignature {
            args: RTL_FILL_MEMORY_ARGS,
            return_kind: WindowsReturnKind::Void,
        })
    } else if module.eq_ignore_ascii_case("ntdll") && procedure.eq_ignore_ascii_case("memset") {
        Some(WindowsFunctionSignature {
            args: MEMSET_ARGS,
            return_kind: WindowsReturnKind::Pointer,
        })
    } else {
        None
    }
}

fn render_windows_args(
    args: &[WindowsValue],
    signature: Option<WindowsFunctionSignature>,
    memory: &[MemoryRecord],
) -> Vec<String> {
    args.iter()
        .enumerate()
        .map(|(index, value)| {
            if let Some(spec) = signature.and_then(|sig| sig.args.get(index)) {
                format!(
                    "{}={}",
                    spec.name,
                    render_windows_arg(value, spec.kind, memory)
                )
            } else {
                render_windows_arg(value, WindowsArgumentKind::Number, memory)
            }
        })
        .collect()
}

fn render_windows_arg(
    value: &WindowsValue,
    kind: WindowsArgumentKind,
    memory: &[MemoryRecord],
) -> String {
    match kind {
        WindowsArgumentKind::Buffer => render_windows_buffer_arg(value, memory),
        WindowsArgumentKind::Flags => value
            .number
            .map(format_hex_number)
            .unwrap_or_else(|| render_windows_scalar(value)),
        WindowsArgumentKind::Handle | WindowsArgumentKind::Number | WindowsArgumentKind::Size => {
            render_windows_scalar(value)
        }
        WindowsArgumentKind::Pointer => value
            .number
            .map(format_pointer_number)
            .unwrap_or_else(|| render_windows_scalar(value)),
    }
}

fn render_windows_buffer_arg(value: &WindowsValue, memory: &[MemoryRecord]) -> String {
    if !value.bytes.is_empty() {
        return format_bytes_literal(&value.bytes);
    }
    if let Some(number) = value.number {
        let pointer = format_pointer_number(number);
        if let Some(text) = read_c_string(memory, number) {
            return format!("{pointer} -> {text:?}");
        }
        return pointer;
    }
    render_windows_scalar(value)
}

fn render_replacement_argument(
    name: Option<&str>,
    replacement: &WindowsRenderedArgument,
) -> String {
    let value = match replacement {
        WindowsRenderedArgument::Bytes(bytes) => format_bytes_literal(bytes),
    };
    match name {
        Some(name) => format!("{name}={value}"),
        None => value,
    }
}

fn render_windows_return(value: f64, signature: Option<WindowsFunctionSignature>) -> String {
    match signature.map(|sig| sig.return_kind) {
        Some(WindowsReturnKind::Bool) => {
            if value == 0.0 {
                "FALSE".to_string()
            } else {
                "TRUE".to_string()
            }
        }
        Some(WindowsReturnKind::Number) => format_number(value),
        Some(WindowsReturnKind::Pointer) => format_pointer_number(value),
        Some(WindowsReturnKind::Void) => "void".to_string(),
        None => format_number(value),
    }
}

fn render_windows_scalar(value: &WindowsValue) -> String {
    if let Some(number) = value.number {
        return format_number(number);
    }
    if !value.text.is_empty() {
        value.text.clone()
    } else if !value.bytes.is_empty() {
        format_bytes_literal(&value.bytes)
    } else {
        String::new()
    }
}

fn read_c_string(memory: &[MemoryRecord], address: f64) -> Option<String> {
    if address < 0.0 || address.fract() != 0.0 {
        return None;
    }
    let address = address as usize;
    for record in memory {
        let offset = address.checked_sub(record.base)?;
        if offset >= record.data.len() {
            continue;
        }
        let bytes = &record.data[offset..];
        let len = bytes
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(bytes.len());
        if len == 0 {
            return None;
        }
        let candidate = &bytes[..len.min(4096)];
        if candidate
            .iter()
            .all(|byte| matches!(*byte, b'\t' | b'\r' | b'\n' | 0x20..=0x7e))
        {
            return Some(String::from_utf8_lossy(candidate).into_owned());
        }
    }
    None
}

fn format_bytes_literal(bytes: &[u8]) -> String {
    if bytes.len() > BYTE_LITERAL_PREVIEW_LIMIT {
        let digest = Sha256::digest(bytes);
        let preview = bytes
            .iter()
            .take(32)
            .map(|byte| format!("{byte:02X}"))
            .collect::<Vec<_>>()
            .join(" ");
        return format!(
            "BYTES[{}](sha256={}, preview={preview})",
            bytes.len(),
            hex_lower(&digest)
        );
    }
    let hex = bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ");
    format!("BYTES[{}]({hex})", bytes.len())
}

fn hex_lower(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
}

fn format_pointer_number(value: f64) -> String {
    if value < 0.0 || value.fract() != 0.0 {
        format_number(value)
    } else {
        format!("0x{:x}", value as usize)
    }
}

fn format_hex_number(value: f64) -> String {
    if value < 0.0 || value.fract() != 0.0 {
        format_number(value)
    } else {
        format!("0x{:x}", value as usize)
    }
}

fn format_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}

fn matches_ignore_ascii_case(value: &str, candidates: &[&str]) -> bool {
    candidates
        .iter()
        .any(|candidate| value.eq_ignore_ascii_case(candidate))
}

fn normalized_module_name(module: &str) -> &str {
    let module = module.trim();
    let suffix_start = module.len().saturating_sub(4);
    let has_dll_suffix = module
        .as_bytes()
        .get(suffix_start..)
        .is_some_and(|suffix| suffix.eq_ignore_ascii_case(b".dll"));
    if has_dll_suffix {
        module.get(..suffix_start).unwrap_or(module)
    } else {
        module
    }
}

pub fn virtual_alloc_region_size(base_addr: usize, size: usize) -> usize {
    if size == 0 {
        return PAGE_SIZE;
    }
    // Windows VirtualAlloc allocates whole pages covering the requested byte
    // range: https://learn.microsoft.com/windows/win32/api/memoryapi/nf-memoryapi-virtualalloc
    let start_page = base_addr / PAGE_SIZE * PAGE_SIZE;
    let Some(end_addr) = base_addr.checked_add(size) else {
        return size;
    };
    let end_page = end_addr.div_ceil(PAGE_SIZE) * PAGE_SIZE;
    end_page.saturating_sub(start_page).max(PAGE_SIZE)
}

fn native_usize(value: &WindowsValue, default: f64) -> usize {
    value.number.unwrap_or(default) as usize
}

fn nonnegative_usize(value: &WindowsValue, default: f64) -> usize {
    value.number.unwrap_or(default).max(0.0) as usize
}

fn scalar_byte_buffer(value: &WindowsValue, size: usize) -> Option<u8> {
    let byte = value.number?;
    // special case: a by-reference byte can reach the simulated write as a scalar.
    // Accept it as a buffer only for a one-byte write.
    // sha256: 0078fae36152dda270609a143aa492798288c232c43f9331dfea29251569cdfe
    (size == 1 && byte.fract() == 0.0 && (0.0..=255.0).contains(&byte)).then_some(byte as u8)
}

fn scalar_signed_byte_buffer(value: &WindowsValue, size: usize) -> Option<Vec<u8>> {
    let byte = value.number?;
    // special case: the simulated one-byte write may receive a signed scalar
    // rather than a buffer. Preserve its low byte within the observed range.
    // sha256: 98fefc24267f4e3e1b1da59c9d1868f446879f2a8d99e63e6300922468880bcd
    (size == 1 && byte.fract() == 0.0 && (-128.0..=255.0).contains(&byte))
        .then_some(vec![(byte as i16 & 0xff) as u8])
}

fn decode_crypt_string_input(
    source: &WindowsValue,
    source_len: &WindowsValue,
    flags: u32,
) -> Option<Vec<u8>> {
    const CRYPT_STRING_BASE64: u32 = 0x1;
    if flags != CRYPT_STRING_BASE64 {
        return None;
    }
    let mut text = source.unwrapped_text.clone();
    if let Some(len) = source_len.number
        && len > 0.0
    {
        text = text.chars().take(len as usize).collect();
    }
    general_purpose::STANDARD.decode(text.as_bytes()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalized_module_name_is_utf8_safe() {
        assert_eq!(normalized_module_name(" kernel32.DLL "), "kernel32");
        assert_eq!(
            normalized_module_name("api-ms-win-core.dll"),
            "api-ms-win-core"
        );
        assert_eq!(normalized_module_name("\u{8b}\u{8b}"), "\u{8b}\u{8b}");
    }

    #[test]
    fn kernel32_library_lookup_defaults_return_stable_pointers() {
        let mut runtime = WindowsRuntime::default();
        let outcome = runtime
            .call(
                "kernel32.dll",
                "LoadLibraryA",
                &[WindowsValue::new(
                    "\"amsi.dll\"",
                    "amsi.dll",
                    None,
                    Vec::new(),
                )],
            )
            .expect("known call");
        assert_eq!(outcome.status, WindowsStatus::FullEvaluation);
        assert_eq!(outcome.return_value, 1.0);

        let calls = runtime.drain_calls();
        assert_eq!(calls[0].module, "kernel32");
        assert_eq!(calls[0].procedure, "LoadLibraryA");
        assert_eq!(calls[0].rendered_return_value, "0x1");

        let outcome = runtime
            .call(
                "kernel32",
                "GetProcAddress",
                &[
                    WindowsValue::new("1", "1", Some(1.0), Vec::new()),
                    WindowsValue::new(
                        "\"AmsiUacInitialize\"",
                        "AmsiUacInitialize",
                        None,
                        Vec::new(),
                    ),
                ],
            )
            .expect("known call");
        assert_eq!(outcome.status, WindowsStatus::FullEvaluation);
        assert_eq!(outcome.return_value, 4096.0);
        assert_eq!(runtime.drain_calls()[0].rendered_return_value, "0x1000");
    }

    #[test]
    fn write_process_memory_returns_bool_after_null_base_allocation() {
        let mut runtime = WindowsRuntime::default();
        let alloc = runtime
            .call(
                "kernel32",
                "VirtualAlloc",
                &[
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                    WindowsValue::new("900", "900", Some(900.0), Vec::new()),
                    WindowsValue::new("4096", "4096", Some(4096.0), Vec::new()),
                    WindowsValue::new("64", "64", Some(64.0), Vec::new()),
                ],
            )
            .expect("known call");
        assert_eq!(alloc.return_value, 4096.0);

        let write = runtime
            .call(
                "kernel32",
                "WriteProcessMemory",
                &[
                    WindowsValue::new("-1", "-1", Some(-1.0), Vec::new()),
                    WindowsValue::new("4096", "4096", Some(4096.0), Vec::new()),
                    WindowsValue::new("BYTES[2](50 51)", "", None, vec![0x50, 0x51]),
                    WindowsValue::new("2", "2", Some(2.0), Vec::new()),
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                ],
            )
            .expect("known call");

        assert_eq!(write.status, WindowsStatus::FullEvaluation);
        assert_eq!(write.return_value, 1.0);
        let calls = runtime.drain_calls();
        assert_eq!(calls[1].rendered_return_value, "TRUE");
    }

    #[test]
    fn write_process_memory_accepts_signed_scalar_byte_after_virtual_alloc_ex() {
        let mut runtime = WindowsRuntime::default();
        let alloc = runtime
            .call(
                "kernel32",
                "VirtualAllocEx",
                &[
                    WindowsValue::new("1", "1", Some(1.0), Vec::new()),
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                    WindowsValue::new("835", "835", Some(835.0), Vec::new()),
                    WindowsValue::new("4096", "4096", Some(4096.0), Vec::new()),
                    WindowsValue::new("64", "64", Some(64.0), Vec::new()),
                ],
            )
            .expect("known call");
        assert_eq!(alloc.return_value, 4096.0);

        let write = runtime
            .call(
                "kernel32",
                "WriteProcessMemory",
                &[
                    WindowsValue::new("1", "1", Some(1.0), Vec::new()),
                    WindowsValue::new("4096", "4096", Some(4096.0), Vec::new()),
                    WindowsValue::new("-4", "-4", Some(-4.0), Vec::new()),
                    WindowsValue::new("1", "1", Some(1.0), Vec::new()),
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                ],
            )
            .expect("known call");

        assert_eq!(write.status, WindowsStatus::FullEvaluation);
        assert_eq!(write.return_value, 1.0);
        let calls = runtime.drain_calls();
        assert_eq!(calls[0].rendered_return_value, "0x1000");
        assert!(
            calls[1]
                .args
                .iter()
                .any(|arg| arg == "lpBuffer=BYTES[1](FC)")
        );
    }

    #[test]
    fn thread_and_directory_apis_have_lightweight_success_semantics() {
        let mut runtime = WindowsRuntime::default();
        let thread = runtime
            .call(
                "kernel32",
                "CreateThread",
                &[
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                    WindowsValue::new("4096", "4096", Some(4096.0), Vec::new()),
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                ],
            )
            .expect("known call");
        let directory = runtime
            .call(
                "kernel32",
                "CreateDirectoryA",
                &[
                    WindowsValue::new("\"C:\\\\Temp\"", "C:\\Temp", None, Vec::new()),
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                ],
            )
            .expect("known call");

        assert_eq!(thread.return_value, 1.0);
        assert_eq!(directory.return_value, 1.0);
        let calls = runtime.drain_calls();
        assert_eq!(calls[0].rendered_return_value, "0x1");
        assert_eq!(calls[0].args[2], "lpStartAddress=0x1000");
        assert_eq!(calls[1].rendered_return_value, "TRUE");
        assert_eq!(calls[1].args[0], "lpPathName=\"C:\\\\Temp\"");
    }

    #[test]
    fn file_and_temp_path_apis_have_lightweight_success_semantics() {
        let mut runtime = WindowsRuntime::default();
        let temp_path = runtime
            .call(
                "kernel32",
                "GetTempPath",
                &[
                    WindowsValue::new("260", "260", Some(260.0), Vec::new()),
                    WindowsValue::new("strTempPath", "strTempPath", None, Vec::new()),
                ],
            )
            .expect("known call");
        let temp_file = runtime
            .call(
                "kernel32",
                "GetTempFileName",
                &[
                    WindowsValue::new("\"C:\\\\Temp\"", "C:\\Temp", None, Vec::new()),
                    WindowsValue::new("\"bk_\"", "bk_", None, Vec::new()),
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                    WindowsValue::new("strTempFileName", "strTempFileName", None, Vec::new()),
                ],
            )
            .expect("known call");
        let file = runtime
            .call(
                "kernel32",
                "CreateFile",
                &[
                    WindowsValue::new("strTempFileName", "strTempFileName", None, Vec::new()),
                    WindowsValue::new("1073741824", "1073741824", Some(1073741824.0), Vec::new()),
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                    WindowsValue::new("2", "2", Some(2.0), Vec::new()),
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                ],
            )
            .expect("known call");
        let write = runtime
            .call(
                "kernel32",
                "WriteFile",
                &[
                    WindowsValue::new("1", "1", Some(1.0), Vec::new()),
                    WindowsValue::new("BYTES[1](41)", "", None, vec![0x41]),
                    WindowsValue::new("1", "1", Some(1.0), Vec::new()),
                    WindowsValue::new("written", "written", None, Vec::new()),
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                ],
            )
            .expect("known call");

        assert_eq!(temp_path.return_value, 16.0);
        assert_eq!(temp_file.return_value, 1.0);
        assert_eq!(file.return_value, 1.0);
        assert_eq!(write.return_value, 1.0);
        let calls = runtime.drain_calls();
        assert_eq!(calls[0].rendered_return_value, "16");
        assert_eq!(calls[1].rendered_return_value, "TRUE");
        assert_eq!(calls[2].rendered_return_value, "0x1");
        assert_eq!(calls[3].rendered_return_value, "TRUE");
        assert_eq!(calls[3].args[1], "lpBuffer=BYTES[1](41)");
    }

    #[test]
    fn get_tick_count_returns_stable_nonzero_uptime() {
        let mut runtime = WindowsRuntime::default();
        let outcome = runtime
            .call("kernel32", "GetTickCount", &[])
            .expect("known call");

        assert_eq!(outcome.status, WindowsStatus::FullEvaluation);
        assert_eq!(outcome.return_value, 3_600_000.0);
        assert_eq!(runtime.drain_calls()[0].rendered_return_value, "3600000");
    }

    #[test]
    fn write_file_renders_scalar_byte_buffers() {
        let mut runtime = WindowsRuntime::default();
        let outcome = runtime
            .call(
                "kernel32",
                "WriteFile",
                &[
                    WindowsValue::new("1", "1", Some(1.0), Vec::new()),
                    WindowsValue::new("buffer", "buffer", Some(0x4d as f64), Vec::new()),
                    WindowsValue::new("1", "1", Some(1.0), Vec::new()),
                    WindowsValue::new("written", "written", None, Vec::new()),
                    WindowsValue::new("0", "0", Some(0.0), Vec::new()),
                ],
            )
            .expect("known call");

        assert_eq!(outcome.status, WindowsStatus::FullEvaluation);
        let calls = runtime.drain_calls();
        assert_eq!(calls[0].args[1], "lpBuffer=BYTES[1](4D)");
    }

    #[test]
    fn rtl_move_memory_uses_copy_memory_signature_and_semantics() {
        let mut runtime = WindowsRuntime::default();
        runtime.allocate_memory(4096, 16);
        let outcome = runtime
            .call(
                "kernel32",
                "RtlMoveMemory",
                &[
                    WindowsValue::new("4096", "4096", Some(4096.0), Vec::new()),
                    WindowsValue::new("BYTES[2](41 42)", "", None, vec![0x41, 0x42]),
                    WindowsValue::new("2", "2", Some(2.0), Vec::new()),
                ],
            )
            .expect("known call");

        assert_eq!(outcome.status, WindowsStatus::FullEvaluation);
        let calls = runtime.drain_calls();
        assert_eq!(calls[0].procedure, "RtlMoveMemory");
        assert_eq!(calls[0].args[0], "Destination=0x1000");
        assert_eq!(calls[0].args[1], "Source=BYTES[2](41 42)");
        assert_eq!(calls[0].rendered_return_value, "void");
    }

    #[test]
    fn rtl_move_memory_renders_scalar_byte_source_as_bytes() {
        let mut runtime = WindowsRuntime::default();
        runtime.allocate_memory(4096, 16);
        let outcome = runtime
            .call(
                "kernel32",
                "RtlMoveMemory",
                &[
                    WindowsValue::new("4096", "4096", Some(4096.0), Vec::new()),
                    WindowsValue::new("byteValue", "byteValue", Some(0xe8 as f64), Vec::new()),
                    WindowsValue::new("1", "1", Some(1.0), Vec::new()),
                ],
            )
            .expect("known call");

        assert_eq!(outcome.status, WindowsStatus::FullEvaluation);
        let calls = runtime.drain_calls();
        assert_eq!(calls[0].args[1], "Source=BYTES[1](E8)");
    }
}
