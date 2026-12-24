use super::{BackendError, BackendResult};
use crate::backend::GpuCaptureStatus;
use libloading::os::windows::Library;
use renderdoc_sys::{RENDERDOC_API_1_0_0, eRENDERDOC_API_Version_1_0_0, pRENDERDOC_GetAPI};
use std::sync::Mutex;

static API_LOCK: Mutex<()> = Mutex::new(());

pub(super) struct RenderDoc {
    _library: Library,
    api: CaptureApi,
}

struct CaptureApi {
    trigger: unsafe extern "C" fn(),
    capturing: unsafe extern "C" fn() -> u32,
    completed: unsafe extern "C" fn() -> u32,
}

impl RenderDoc {
    pub fn attached() -> Option<Self> {
        let library = Library::open_already_loaded("renderdoc.dll").ok()?;
        let _guard = API_LOCK.lock().ok()?;
        let api = unsafe {
            let get = (*library
                .get::<pRENDERDOC_GetAPI>(b"RENDERDOC_GetAPI\0")
                .ok()?)?;
            let mut table = std::ptr::null_mut();
            if get(eRENDERDOC_API_Version_1_0_0, &mut table) != 1 || table.is_null() {
                return None;
            }
            let table = table.cast::<RENDERDOC_API_1_0_0>();
            CaptureApi {
                trigger: (*table).TriggerCapture?,
                capturing: (*table).IsFrameCapturing?,
                completed: (*table).GetNumCaptures?,
            }
        };
        Some(Self {
            _library: library,
            api,
        })
    }
    pub fn status(&self) -> GpuCaptureStatus {
        self.api.status()
    }
    pub fn request(&self) -> BackendResult<()> {
        self.api.request()
    }
}
impl CaptureApi {
    fn status(&self) -> GpuCaptureStatus {
        GpuCaptureStatus {
            tool: "RenderDoc",
            capturing: unsafe { (self.capturing)() != 0 },
            completed: unsafe { (self.completed)() },
        }
    }
    fn request(&self) -> BackendResult<()> {
        if unsafe { (self.capturing)() != 0 } {
            return Err(BackendError(
                "A RenderDoc capture is already in progress".into(),
            ));
        }
        unsafe { (self.trigger)() };
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    static REQUESTS: AtomicU32 = AtomicU32::new(0);
    extern "C" fn trigger() {
        REQUESTS.fetch_add(1, Ordering::Relaxed);
    }
    extern "C" fn idle() -> u32 {
        0
    }
    extern "C" fn busy() -> u32 {
        1
    }
    extern "C" fn count() -> u32 {
        7
    }
    #[test]
    fn request_does_not_imply_completion() {
        let mut api = CaptureApi {
            trigger,
            capturing: idle,
            completed: count,
        };
        api.request().unwrap();
        assert_eq!(REQUESTS.load(Ordering::Relaxed), 1);
        assert_eq!(api.status().completed, 7);
        api.capturing = busy;
        assert!(api.status().capturing);
        assert!(api.request().is_err());
        assert_eq!(REQUESTS.load(Ordering::Relaxed), 1);
    }
}
