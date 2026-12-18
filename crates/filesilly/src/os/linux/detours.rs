use crate::{
    Filesilly, StatResult, Stream,
    os::linux::{
        WrappedFd,
        util::{mark_errno, resolve_path, system_time_to_timespec},
    },
    recursion_guard::RecursionGuard,
};
use libc::{FILE, c_char, c_int, off64_t, size_t, ssize_t, stat64};
use std::{
    ffi::{CStr, OsStr, OsString},
    io::SeekFrom,
    mem::MaybeUninit,
    os::{raw::c_void, unix::ffi::OsStrExt},
    path::PathBuf,
    slice,
    sync::LazyLock,
};
use tracing::{error, field, trace, trace_span};

thread_local! {
    static RECURSION_GUARD: RecursionGuard = const { RecursionGuard::new() };
}

fn resolve<T>(version: &CStr, export: &CStr) -> T {
    unsafe {
        let libc = libc::dlopen(c"libc.so".as_ptr(), libc::RTLD_LAZY);
        let result = libc::dlvsym(libc, export.as_ptr(), version.as_ptr());

        if result.is_null() {
            panic!("failed to resolve export")
        }

        std::mem::transmute_copy::<_, T>(&result)
    }
}

type OpenFn = unsafe extern "C" fn(filename: *const c_char, flags: c_int, args: ...) -> c_int;
pub static OPEN_ORIGINAL: LazyLock<OpenFn> = LazyLock::new(|| resolve(c"GLIBC_2.2.5", c"open64"));

#[unsafe(no_mangle)]
unsafe extern "C" fn open64(filename: *const c_char, flags: c_int, mut args: ...) -> c_int {
    let span = trace_span!(target: "filesilly::hooks", parent: None, "open");
    let _entered = span.enter();

    let mode = if flags & libc::O_CREAT != 0 || flags & libc::O_TMPFILE == libc::O_TMPFILE {
        unsafe { args.next_arg::<c_int>() }
    } else {
        0
    };

    let Some(result) = RECURSION_GUARD
        .try_with(|r| match r.acquire() {
            Some(_guard) => unsafe { open_handler(filename) },
            None => {
                trace!("re-entrant call to open");
                None
            }
        })
        .ok()
        .flatten()
    else {
        // forward unmodified call
        unsafe { return (OPEN_ORIGINAL)(filename, flags, mode) }
    };

    match result {
        Ok(fd) => {
            span.record("fd", field::debug(fd));
            fd
        }

        Err(errno) => {
            span.record("errno", field::debug(errno));
            mark_errno(errno);
            -1
        }
    }
}

type FOpenFn =
    unsafe extern "system" fn(filename: *const c_char, mode: *const c_char) -> *mut libc::FILE;
pub static FOPEN_ORIGINAL: LazyLock<FOpenFn> =
    LazyLock::new(|| resolve(c"GLIBC_2.2.5", c"fopen64"));

#[unsafe(no_mangle)]
unsafe extern "system" fn fopen64(filename: *const c_char, mode: *const c_char) -> *mut libc::FILE {
    let span = trace_span!(target: "filesilly::hooks", parent: None, "fopen");
    let _entered = span.enter();

    let Some(result) = RECURSION_GUARD
        .try_with(|r| match r.acquire() {
            Some(_guard) => unsafe { open_handler(filename) },
            None => {
                trace!("re-entrant call to fopen");
                None
            }
        })
        .ok()
        .flatten()
    else {
        // forward unmodified call
        unsafe { return (FOPEN_ORIGINAL)(filename, mode) }
    };

    match result {
        Ok(fd) => {
            span.record("fd", field::debug(fd));
            // always provide our own mode as it's not relevant to filesilly
            unsafe { libc::fdopen(fd, c"rw".as_ptr()) }
        }

        Err(errno) => {
            span.record("errno", field::debug(errno));
            mark_errno(errno);
            std::ptr::null_mut()
        }
    }
}

unsafe fn open_handler(filename: *const c_char) -> Option<Result<c_int, c_int>> {
    let path = unsafe {
        let str = CStr::from_ptr(filename);
        OsStr::from_bytes(str.to_bytes())
    };
    let path: PathBuf = OsString::from(path).into();
    let path = resolve_path(&path)?;
    let result = Filesilly::factory_opt()?.open(&path);

    match result {
        Ok(None) => None,
        Ok(Some(stream)) => Some(
            match Filesilly::platform_opt()?.allocate_fd_for_stream(stream) {
                Ok(fd) => Ok(fd.0),
                Err(err) => {
                    error!(?err, "failed to generate fake file descriptor");
                    return Some(Err(libc::EINVAL));
                }
            },
        ),
        Err(err) => {
            error!(?err, "stream factory returned an error");
            let status = err.raw_os_error().unwrap_or(libc::EINVAL);
            Some(Err(status))
        }
    }
}

type CloseFn = unsafe extern "system" fn(stream: *mut FILE) -> c_int;
pub static CLOSE_ORIGINAL: LazyLock<CloseFn> = LazyLock::new(|| resolve(c"GLIBC_2.2.5", c"fclose"));

#[unsafe(no_mangle)]
unsafe extern "system" fn fclose(stream: *mut FILE) -> c_int {
    let fd = unsafe { libc::fileno(stream) };

    let span = trace_span!(
        target: "filesilly::hooks", parent: None, "close",
        fd = ?fd
    );
    let _entered = span.enter();

    if let Some(platform) = Filesilly::platform_opt()
        && let Some((_, stream)) = platform.file_descriptors.remove(&WrappedFd(fd))
    {
        trace!("closed handle");
        drop(stream);
    }

    unsafe { (CLOSE_ORIGINAL)(stream) }
}

type ReadFn = unsafe extern "system" fn(
    ptr: *mut c_void,
    size: size_t,
    nobj: size_t,
    stream: *mut FILE,
) -> ssize_t;
pub static READ_ORIGINAL: LazyLock<ReadFn> = LazyLock::new(|| resolve(c"GLIBC_2.2.5", c"fread"));

#[unsafe(no_mangle)]
unsafe extern "system" fn fread(
    ptr: *mut c_void,
    size: size_t,
    nobj: size_t,
    stream: *mut FILE,
) -> ssize_t {
    let fd = unsafe { libc::fileno(stream) };

    let span = trace_span!(
        target: "filesilly::hooks", parent: None, "read",
        fd = ?fd, size = %size
    );
    let _entered = span.enter();

    let Some(result) = (unsafe {
        read_write_file_handler(ptr, size, nobj, fd, |stream, buffer| stream.read(buffer))
    }) else {
        // forward unmodified call
        unsafe { return (READ_ORIGINAL)(ptr, size, nobj, stream) }
    };

    match result {
        Ok(read) => read as ssize_t,
        Err(errno) => {
            span.record("errno", field::debug(errno));
            mark_errno(errno);
            -1
        }
    }
}

type WriteFn = unsafe extern "system" fn(
    ptr: *mut c_void,
    size: size_t,
    nobj: size_t,
    stream: *mut FILE,
) -> ssize_t;
pub static WRITE_ORIGINAL: LazyLock<WriteFn> = LazyLock::new(|| resolve(c"GLIBC_2.2.5", c"fwrite"));

#[unsafe(no_mangle)]
unsafe extern "system" fn fwrite(
    ptr: *mut c_void,
    size: size_t,
    nobj: size_t,
    stream: *mut FILE,
) -> ssize_t {
    let fd = unsafe { libc::fileno(stream) };

    let span = trace_span!(
        target: "filesilly::hooks", parent: None, "write",
        fd = ?fd, size = %size
    );
    let _entered = span.enter();

    let Some(result) = (unsafe {
        read_write_file_handler(ptr, size, nobj, fd, |stream, buffer| stream.write(buffer))
    }) else {
        // forward unmodified call
        unsafe { return (WRITE_ORIGINAL)(ptr, size, nobj, stream) }
    };

    match result {
        Ok(wrote) => wrote as ssize_t,
        Err(errno) => {
            span.record("errno", field::debug(errno));
            mark_errno(errno);
            -1
        }
    }
}

unsafe fn read_write_file_handler<F>(
    ptr: *mut c_void,
    size: size_t,
    nobj: size_t,
    fd: c_int,
    callback: F,
) -> Option<Result<usize, c_int>>
where
    F: FnOnce(&mut dyn Stream, &mut [u8]) -> std::io::Result<usize>,
{
    let stream = Filesilly::platform_opt()?.get_stream(fd)?;

    if ptr.is_null() {
        return Some(Ok(0));
    }

    let res = {
        let mut guard = stream.lock();
        // FIXME(jules): this is subtly wrong, it should attempt to read *up to* size elements of nobj size
        let length = size * nobj;
        let slice = unsafe { slice::from_raw_parts_mut(ptr as *mut u8, length) };
        callback(&mut *guard, slice)
    };

    Some(res.map_err(|error| {
        error!(?error, "failed to read/write fake fd");
        error.raw_os_error().unwrap_or(libc::EINVAL)
    }))
}

type SeekFn = unsafe extern "system" fn(stream: *mut FILE, offset: off64_t, whence: c_int) -> c_int;
pub static SEEK_ORIGINAL: LazyLock<SeekFn> = LazyLock::new(|| resolve(c"GLIBC_2.2.5", c"fseeko64"));

#[unsafe(no_mangle)]
unsafe extern "system" fn fseeko64(stream: *mut FILE, offset: off64_t, whence: c_int) -> c_int {
    let fd = unsafe { libc::fileno(stream) };

    let span = trace_span!(
        target: "filesilly::hooks", parent: None, "seek",
        fd = ?fd, offset = %offset
    );
    let _entered = span.enter();

    let Some(result) = (unsafe { seek_handler(fd, offset, whence) }) else {
        // forward unmodified call
        unsafe { return (SEEK_ORIGINAL)(stream, offset, whence) }
    };

    match result {
        Ok(_) => 0,
        Err(errno) => {
            span.record("errno", field::debug(errno));
            mark_errno(errno);
            -1
        }
    }
}

unsafe fn seek_handler(fd: c_int, offset: off64_t, whence: c_int) -> Option<Result<u64, c_int>> {
    let stream = Filesilly::platform_opt()?.get_stream(fd)?;

    let from = match whence {
        libc::SEEK_SET => SeekFrom::Start(offset as u64),
        libc::SEEK_CUR => SeekFrom::Current(offset),
        libc::SEEK_END => SeekFrom::End(offset),
        _ => {
            return Some(Err(libc::EINVAL));
        }
    };

    let res = {
        let mut guard = stream.lock();
        guard.seek(from)
    };

    Some(res.map_err(|error| {
        error!(?error, "failed to seek fake fd");
        error.raw_os_error().unwrap_or(libc::EINVAL)
    }))
}

type TellFn = unsafe extern "system" fn(stream: *mut FILE) -> off64_t;
pub static TELL_ORIGINAL: LazyLock<TellFn> = LazyLock::new(|| resolve(c"GLIBC_2.2.5", c"ftello64"));

#[unsafe(no_mangle)]
unsafe extern "system" fn ftello64(stream: *mut FILE) -> off64_t {
    let fd = unsafe { libc::fileno(stream) };

    let span = trace_span!(
        target: "filesilly::hooks", parent: None, "tell",
        fd = ?fd
    );
    let _entered = span.enter();

    let Some(result) = (unsafe { tell_handler(fd) }) else {
        // forward unmodified call
        unsafe { return (TELL_ORIGINAL)(stream) }
    };

    match result {
        Ok(pos) => pos as off64_t,
        Err(errno) => {
            span.record("errno", field::debug(errno));
            mark_errno(errno);
            -1
        }
    }
}

unsafe fn tell_handler(fd: c_int) -> Option<Result<u64, c_int>> {
    let stream = Filesilly::platform_opt()?.get_stream(fd)?;

    let res = {
        let mut guard = stream.lock();
        guard.stream_position()
    };

    Some(res.map_err(|error| {
        error!(?error, "failed to tell fake fd");
        error.raw_os_error().unwrap_or(libc::EINVAL)
    }))
}

type StatFn =
    unsafe extern "system" fn(ver: c_int, filename: *const c_char, buf: *mut stat64) -> c_int;
pub static STAT_ORIGINAL: LazyLock<StatFn> =
    LazyLock::new(|| resolve(c"GLIBC_2.2.5", c"__xstat64"));

#[unsafe(no_mangle)]
unsafe extern "system" fn __xstat64(
    ver: c_int,
    filename: *const c_char,
    buf: *mut stat64,
) -> c_int {
    let span = trace_span!(target: "filesilly::hooks", parent: None, "stat");
    let _entered = span.enter();

    let Some(result) = RECURSION_GUARD
        .try_with(|r| match r.acquire() {
            Some(_guard) => unsafe { stat_handler(filename) },
            None => {
                trace!("re-entrant call to stat");
                None
            }
        })
        .ok()
        .flatten()
    else {
        // forward unmodified call
        unsafe { return (STAT_ORIGINAL)(ver, filename, buf) }
    };

    match result {
        Ok(stat) => {
            unsafe {
                *buf = stat;
            }

            0
        }

        Err(errno) => {
            span.record("errno", field::debug(errno));
            mark_errno(errno);
            -1
        }
    }
}

unsafe fn stat_handler(filename: *const c_char) -> Option<Result<stat64, c_int>> {
    let path = unsafe {
        let str = CStr::from_ptr(filename);
        OsStr::from_bytes(str.to_bytes())
    };
    let path: PathBuf = OsString::from(path).into();
    let path = resolve_path(&path)?;

    let result = Filesilly::factory_opt()?.stat(&path);
    match result {
        Ok(StatResult::Passthrough) => None,
        Ok(StatResult::DoesntExist) => Some(Err(libc::ENOENT)),
        Ok(StatResult::Exists(info)) => {
            let stat = MaybeUninit::<stat64>::zeroed();
            let mut stat = unsafe { stat.assume_init() };

            stat.st_mode = libc::S_IFREG;
            stat.st_size = info.size as i64;

            let access_time = system_time_to_timespec(info.access_time);
            stat.st_atime = access_time.0;
            stat.st_atime_nsec = access_time.1;

            let modification_time = system_time_to_timespec(info.modification_time);
            stat.st_mtime = modification_time.0;
            stat.st_mtime_nsec = modification_time.1;

            let change_time = system_time_to_timespec(info.change_time);
            stat.st_ctime = change_time.0;
            stat.st_ctime_nsec = change_time.1;

            Some(Ok(stat))
        }
        Err(err) => {
            error!(?err, "stream factory returned an error");
            let status = err.raw_os_error().unwrap_or(libc::EINVAL);
            Some(Err(status))
        }
    }
}

type AccessFn = unsafe extern "system" fn(filename: *const c_char, r#typ: c_int) -> c_int;
pub static ACCESS_ORIGINAL: LazyLock<AccessFn> =
    LazyLock::new(|| resolve(c"GLIBC_2.2.5", c"access"));

#[unsafe(no_mangle)]
unsafe extern "system" fn access(filename: *const c_char, typ: c_int) -> c_int {
    let span = trace_span!(target: "filesilly::hooks", parent: None, "access");
    let _entered = span.enter();

    let Some(result) = RECURSION_GUARD
        .try_with(|r| match r.acquire() {
            Some(_guard) => unsafe { access_handler(filename) },
            None => {
                trace!("re-entrant call to access");
                None
            }
        })
        .ok()
        .flatten()
    else {
        // forward unmodified call
        unsafe { return (ACCESS_ORIGINAL)(filename, typ) }
    };

    match result {
        Ok(()) => 0,

        Err(errno) => {
            span.record("errno", field::debug(errno));
            mark_errno(errno);
            -1
        }
    }
}

unsafe fn access_handler(filename: *const c_char) -> Option<Result<(), c_int>> {
    let path = unsafe {
        let str = CStr::from_ptr(filename);
        OsStr::from_bytes(str.to_bytes())
    };
    let path: PathBuf = OsString::from(path).into();
    let path = resolve_path(&path)?;

    let result = Filesilly::factory_opt()?.stat(&path);
    match result {
        Ok(StatResult::Passthrough) => None,
        Ok(StatResult::DoesntExist) => Some(Err(libc::ENOENT)),
        Ok(StatResult::Exists(_)) => Some(Ok(())),
        Err(err) => {
            error!(?err, "stream factory returned an error");
            let status = err.raw_os_error().unwrap_or(libc::EINVAL);
            Some(Err(status))
        }
    }
}
