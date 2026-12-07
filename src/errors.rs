use minidump_processor::ProcessError;
use pyo3::create_exception;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use symbolic_cfi::CfiErrorKind;
use symbolic_symcache::ErrorKind as SymCacheErrorKind;

macro_rules! exceptions {
    ($($name:ident: $base:ty),+ $(,)?) => {
        $(create_exception!(symalot, $name, $base);)+

        pub fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
            $(module.add(stringify!($name), module.py().get_type::<$name>())?;)+
            Ok(())
        }
    };
}

exceptions!(
    SymalotError: PyValueError,
    SymbolicError: SymalotError,
    ObjectError: SymbolicError,
    ParseDebugIdError: SymbolicError,
    CfiError: SymbolicError,
    CfiErrorMissingDebugInfo: CfiError,
    CfiErrorUnsupportedDebugFormat: CfiError,
    CfiErrorBadDebugInfo: CfiError,
    CfiErrorUnsupportedArch: CfiError,
    CfiErrorInvalidAddress: CfiError,
    CfiErrorWriteFailed: CfiError,
    CfiErrorBadFileMagic: CfiError,
    CfiErrorExceededUnwindChainLength: CfiError,
    SymCacheError: SymbolicError,
    SymCacheErrorBadFileMagic: SymCacheError,
    SymCacheErrorBadFileHeader: SymCacheError,
    SymCacheErrorUnsupportedVersion: SymCacheError,
    SymCacheErrorBadDebugFile: SymCacheError,
    SymbolError: SymalotError,
    IoError: SymalotError,
    RuntimeInitializationError: SymalotError,
    SystemTimeError: SymalotError,
    MinidumpError: SymalotError,
    InvalidMinidumpError: MinidumpError,
    MinidumpReadError: InvalidMinidumpError,
    MissingSystemInfoError: InvalidMinidumpError,
    MissingThreadListError: InvalidMinidumpError,
    MinidumpProcessorError: MinidumpError,
);

pub fn cfi_error(error: symbolic_cfi::CfiError) -> PyErr {
    let message = error.to_string();
    match error.kind() {
        CfiErrorKind::MissingDebugInfo => CfiErrorMissingDebugInfo::new_err(message),
        CfiErrorKind::UnsupportedDebugFormat => CfiErrorUnsupportedDebugFormat::new_err(message),
        CfiErrorKind::BadDebugInfo => CfiErrorBadDebugInfo::new_err(message),
        CfiErrorKind::UnsupportedArch => CfiErrorUnsupportedArch::new_err(message),
        CfiErrorKind::InvalidAddress => CfiErrorInvalidAddress::new_err(message),
        CfiErrorKind::WriteFailed => CfiErrorWriteFailed::new_err(message),
        CfiErrorKind::BadFileMagic => CfiErrorBadFileMagic::new_err(message),
        CfiErrorKind::ExceededUnwindChainLength => {
            CfiErrorExceededUnwindChainLength::new_err(message)
        }
        _ => CfiError::new_err(message),
    }
}

pub fn symcache_error(error: symbolic_symcache::Error) -> PyErr {
    let message = error.to_string();
    match error.kind() {
        SymCacheErrorKind::WrongFormat => SymCacheErrorBadFileMagic::new_err(message),
        SymCacheErrorKind::HeaderTooSmall | SymCacheErrorKind::InvalidHeader => {
            SymCacheErrorBadFileHeader::new_err(message)
        }
        SymCacheErrorKind::WrongVersion => SymCacheErrorUnsupportedVersion::new_err(message),
        SymCacheErrorKind::BadDebugFile => SymCacheErrorBadDebugFile::new_err(message),
        _ => SymCacheError::new_err(message),
    }
}

pub fn minidump_read_error(error: minidump::Error) -> PyErr {
    MinidumpReadError::new_err(error.to_string())
}

pub fn minidump_process_error(error: ProcessError) -> PyErr {
    match error {
        ProcessError::MinidumpReadError(source) => minidump_read_error(source),
        ProcessError::MissingSystemInfo => MissingSystemInfoError::new_err(error.to_string()),
        ProcessError::MissingThreadList => MissingThreadListError::new_err(error.to_string()),
        ProcessError::UnknownError => MinidumpProcessorError::new_err(error.to_string()),
    }
}
