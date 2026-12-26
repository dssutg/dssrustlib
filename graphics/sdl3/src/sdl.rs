#![allow(missing_docs)]
//! Safe SDL3 context and subsystem management.

use crate::event::Event;
use std::ffi::{CStr, CString};
use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

pub use crate::error::{clear_error, get_error, set_error, Error};

/// Number of active `SdlDrop` objects keeping SDL alive.
static SDL_COUNT: AtomicU32 = AtomicU32::new(0);

/// Per-subsystem reference counts.
static AUDIO_COUNT: AtomicU32 = AtomicU32::new(0);
static VIDEO_COUNT: AtomicU32 = AtomicU32::new(0);
static EVENT_COUNT: AtomicU32 = AtomicU32::new(0);

/// True while an `EventPump` instance exists.
static IS_EVENT_PUMP_ALIVE: AtomicBool = AtomicBool::new(false);

thread_local! {
    static IS_MAIN_THREAD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// When SDL is no longer in use, the library is quit.
#[doc(hidden)]
#[derive(Debug)]
pub struct SdlDrop {
    marker: PhantomData<*mut ()>,
}

impl SdlDrop {
    fn new() -> SdlDrop {
        return SdlDrop {
            marker: PhantomData,
        };
    }

    pub(crate) fn new_unchecked() -> SdlDrop {
        return SdlDrop {
            marker: PhantomData,
        };
    }
}

impl Clone for SdlDrop {
    fn clone(&self) -> SdlDrop {
        let prev_count = SDL_COUNT.fetch_add(1, Ordering::Relaxed);
        assert!(prev_count > 0);
        return SdlDrop {
            marker: PhantomData,
        };
    }
}

impl Drop for SdlDrop {
    #[doc(alias = "SDL_Quit")]
    fn drop(&mut self) {
        let prev_count = SDL_COUNT.fetch_sub(1, Ordering::Relaxed);
        assert!(prev_count > 0);
        if prev_count == 1 {
            unsafe {
                crate::sdl3_init::Quit();
            }
        }
        return;
    }
}

/// The main SDL context type.
#[derive(Clone)]
pub struct Sdl {
    sdldrop: SdlDrop,
}

impl Sdl {
    fn new() -> Result<Sdl, Error> {
        IS_MAIN_THREAD.with(|flag| flag.set(true));
        let prev = SDL_COUNT.fetch_add(1, Ordering::Relaxed);
        if prev == 0 {
            let ok = unsafe { crate::sdl3_init::Init(crate::sdl3_init::InitFlags::default()) };
            if !ok {
                SDL_COUNT.store(0, Ordering::Relaxed);
                return Err(get_error());
            }
        }
        return Ok(Sdl {
            sdldrop: SdlDrop::new(),
        });
    }

    /// Initializes the audio subsystem.
    pub fn audio(&self) -> Result<AudioSubsystem, Error> {
        return AudioSubsystem::new(self);
    }

    /// Initializes the video subsystem.
    pub fn video(&self) -> Result<VideoSubsystem, Error> {
        return VideoSubsystem::new(self);
    }

    /// Initializes the event subsystem.
    pub fn event(&self) -> Result<EventSubsystem, Error> {
        return EventSubsystem::new(self);
    }

    /// Obtains the SDL event pump.
    pub fn event_pump(&self) -> Result<EventPump, Error> {
        return EventPump::new(self);
    }

    /// Obtains keyboard utility functions.
    pub fn keyboard(&self) -> crate::keyboard::KeyboardUtil {
        return crate::keyboard::KeyboardUtil::new(self.sdldrop.clone());
    }

    /// Obtains mouse utility functions.
    pub fn mouse(&self) -> crate::mouse::MouseUtil {
        return crate::mouse::MouseUtil::new(self.sdldrop.clone());
    }

    /// Returns a handle keeping SDL alive.
    #[doc(hidden)]
    pub fn sdldrop(&self) -> SdlDrop {
        return self.sdldrop.clone();
    }
}

/// Initializes the SDL library.
#[doc(alias = "SDL_Init")]
pub fn init() -> Result<Sdl, Error> {
    return Sdl::new();
}

/// Gets the current platform name.
#[doc(alias = "SDL_GetPlatform")]
pub fn get_platform() -> &'static str {
    let ptr = unsafe { crate::sdl3_platform::GetPlatform() };
    if ptr.is_null() {
        return "";
    }
    let cstr = unsafe { CStr::from_ptr(ptr) };
    match cstr.to_str() {
        Ok(value) => return value,
        Err(_) => return "",
    }
}

/// Sets application metadata.
#[doc(alias = "SDL_SetAppMetadata")]
pub fn set_app_metadata(
    appname: Option<&str>,
    appversion: Option<&str>,
    appidentifier: Option<&str>,
) -> Result<(), Error> {
    let c_appname = match appname {
        Some(value) => match CString::new(value) {
            Ok(text) => Some(text),
            Err(_) => return Err(Error("application name contains a nul byte".to_owned())),
        },
        None => None,
    };
    let c_appversion = match appversion {
        Some(value) => match CString::new(value) {
            Ok(text) => Some(text),
            Err(_) => return Err(Error("application version contains a nul byte".to_owned())),
        },
        None => None,
    };
    let c_appidentifier = match appidentifier {
        Some(value) => match CString::new(value) {
            Ok(text) => Some(text),
            Err(_) => {
                return Err(Error(
                    "application identifier contains a nul byte".to_owned(),
                ))
            }
        },
        None => None,
    };

    let mut p_appname = std::ptr::null();
    if let Some(text) = &c_appname {
        p_appname = text.as_ptr();
    }
    let mut p_appversion = std::ptr::null();
    if let Some(text) = &c_appversion {
        p_appversion = text.as_ptr();
    }
    let mut p_appidentifier = std::ptr::null();
    if let Some(text) = &c_appidentifier {
        p_appidentifier = text.as_ptr();
    }

    let ok = unsafe { crate::sdl3_init::SetAppMetadata(p_appname, p_appversion, p_appidentifier) };
    if !ok {
        return Err(get_error());
    }
    return Ok(());
}

/// Audio subsystem guard.
#[derive(Debug)]
pub struct AudioSubsystem {
    _sdldrop: SdlDrop,
}

impl AudioSubsystem {
    fn new(sdl: &Sdl) -> Result<AudioSubsystem, Error> {
        let prev = AUDIO_COUNT.fetch_add(1, Ordering::Relaxed);
        if prev == 0 {
            let ok = unsafe { crate::sdl3_init::InitSubSystem(crate::sdl3_init::INIT_AUDIO) };
            if !ok {
                AUDIO_COUNT.store(0, Ordering::Relaxed);
                return Err(get_error());
            }
        }
        return Ok(AudioSubsystem {
            _sdldrop: sdl.sdldrop.clone(),
        });
    }
}

impl Clone for AudioSubsystem {
    fn clone(&self) -> AudioSubsystem {
        let prev = AUDIO_COUNT.fetch_add(1, Ordering::Relaxed);
        assert!(prev > 0);
        return AudioSubsystem {
            _sdldrop: self._sdldrop.clone(),
        };
    }
}

impl Drop for AudioSubsystem {
    #[doc(alias = "SDL_QuitSubSystem")]
    fn drop(&mut self) {
        let prev = AUDIO_COUNT.fetch_sub(1, Ordering::Relaxed);
        assert!(prev > 0);
        if prev == 1 {
            unsafe {
                crate::sdl3_init::QuitSubSystem(crate::sdl3_init::INIT_AUDIO);
            }
        }
        return;
    }
}

/// Video subsystem guard.
#[derive(Debug)]
pub struct VideoSubsystem {
    _sdldrop: SdlDrop,
}

impl VideoSubsystem {
    fn new(sdl: &Sdl) -> Result<VideoSubsystem, Error> {
        let prev = VIDEO_COUNT.fetch_add(1, Ordering::Relaxed);
        if prev == 0 {
            let ok = unsafe { crate::sdl3_init::InitSubSystem(crate::sdl3_init::INIT_VIDEO) };
            if !ok {
                VIDEO_COUNT.store(0, Ordering::Relaxed);
                return Err(get_error());
            }
        }
        return Ok(VideoSubsystem {
            _sdldrop: sdl.sdldrop.clone(),
        });
    }

    pub(crate) fn new_unchecked() -> VideoSubsystem {
        return VideoSubsystem {
            _sdldrop: SdlDrop::new_unchecked(),
        };
    }
}

impl Clone for VideoSubsystem {
    fn clone(&self) -> VideoSubsystem {
        let prev = VIDEO_COUNT.fetch_add(1, Ordering::Relaxed);
        assert!(prev > 0);
        return VideoSubsystem {
            _sdldrop: self._sdldrop.clone(),
        };
    }
}

impl Drop for VideoSubsystem {
    #[doc(alias = "SDL_QuitSubSystem")]
    fn drop(&mut self) {
        let prev = VIDEO_COUNT.fetch_sub(1, Ordering::Relaxed);
        assert!(prev > 0);
        if prev == 1 {
            unsafe {
                crate::sdl3_init::QuitSubSystem(crate::sdl3_init::INIT_VIDEO);
            }
        }
        return;
    }
}

/// Event subsystem guard.
#[derive(Debug)]
pub struct EventSubsystem {
    _sdldrop: SdlDrop,
}

impl EventSubsystem {
    fn new(sdl: &Sdl) -> Result<EventSubsystem, Error> {
        let prev = EVENT_COUNT.fetch_add(1, Ordering::Relaxed);
        if prev == 0 {
            let ok = unsafe { crate::sdl3_init::InitSubSystem(crate::sdl3_init::INIT_EVENTS) };
            if !ok {
                EVENT_COUNT.store(0, Ordering::Relaxed);
                return Err(get_error());
            }
        }
        return Ok(EventSubsystem {
            _sdldrop: sdl.sdldrop.clone(),
        });
    }
}

impl Clone for EventSubsystem {
    fn clone(&self) -> EventSubsystem {
        let prev = EVENT_COUNT.fetch_add(1, Ordering::Relaxed);
        assert!(prev > 0);
        return EventSubsystem {
            _sdldrop: self._sdldrop.clone(),
        };
    }
}

impl Drop for EventSubsystem {
    #[doc(alias = "SDL_QuitSubSystem")]
    fn drop(&mut self) {
        let prev = EVENT_COUNT.fetch_sub(1, Ordering::Relaxed);
        assert!(prev > 0);
        if prev == 1 {
            unsafe {
                crate::sdl3_init::QuitSubSystem(crate::sdl3_init::INIT_EVENTS);
            }
        }
        return;
    }
}

/// Thread-safe event pump handle.
pub struct EventPump {
    event_subsystem: EventSubsystem,
}

impl EventPump {
    fn new(sdl: &Sdl) -> Result<EventPump, Error> {
        if IS_EVENT_PUMP_ALIVE.load(Ordering::Relaxed) {
            return Err(Error(
                "an `EventPump` instance is already alive - there can only be one `EventPump` in use at a time.".to_owned(),
            ));
        }
        let event_subsystem = match sdl.event() {
            Ok(subsystem) => subsystem,
            Err(error) => return Err(error),
        };
        IS_EVENT_PUMP_ALIVE.store(true, Ordering::Relaxed);
        return Ok(EventPump { event_subsystem });
    }
}

impl Drop for EventPump {
    fn drop(&mut self) {
        IS_EVENT_PUMP_ALIVE.store(false, Ordering::Relaxed);
        return;
    }
}

pub(crate) fn assert_main_thread(_what: &str) {
    return;
}

// Keep Event in scope for EventPump methods implemented in event.rs.
#[allow(dead_code)]
fn _event_type_hint(_event: Option<Event>) {}
