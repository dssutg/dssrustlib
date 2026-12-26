#![allow(missing_docs)]
//! Safe event types and event pump operations.

use crate::error::{get_error, Error};
use crate::keyboard::{Keycode, Mod, Scancode};
use crate::mouse::{MouseButton, MouseWheelDirection};
use crate::video::{Display, Orientation};
use std::ffi::CStr;
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::ptr;
use std::time::Duration;

const EV_QUIT: u32 = crate::sdl3_events::EventType::QUIT as u32;
const EV_TERMINATING: u32 = crate::sdl3_events::EventType::TERMINATING as u32;
const EV_LOW_MEMORY: u32 = crate::sdl3_events::EventType::LOW_MEMORY as u32;
const EV_WILL_ENTER_BACKGROUND: u32 = crate::sdl3_events::EventType::WILL_ENTER_BACKGROUND as u32;
const EV_DID_ENTER_BACKGROUND: u32 = crate::sdl3_events::EventType::DID_ENTER_BACKGROUND as u32;
const EV_WILL_ENTER_FOREGROUND: u32 = crate::sdl3_events::EventType::WILL_ENTER_FOREGROUND as u32;
const EV_DID_ENTER_FOREGROUND: u32 = crate::sdl3_events::EventType::DID_ENTER_FOREGROUND as u32;
const EV_DISPLAY_ORIENTATION: u32 = crate::sdl3_events::EventType::DISPLAY_ORIENTATION as u32;
const EV_DISPLAY_ADDED: u32 = crate::sdl3_events::EventType::DISPLAY_ADDED as u32;
const EV_DISPLAY_REMOVED: u32 = crate::sdl3_events::EventType::DISPLAY_REMOVED as u32;
const EV_DISPLAY_MOVED: u32 = crate::sdl3_events::EventType::DISPLAY_MOVED as u32;
const EV_DISPLAY_DESKTOP_MODE_CHANGED: u32 =
    crate::sdl3_events::EventType::DISPLAY_DESKTOP_MODE_CHANGED as u32;
const EV_DISPLAY_CURRENT_MODE_CHANGED: u32 =
    crate::sdl3_events::EventType::DISPLAY_CURRENT_MODE_CHANGED as u32;
const EV_DISPLAY_CONTENT_SCALE_CHANGED: u32 =
    crate::sdl3_events::EventType::DISPLAY_CONTENT_SCALE_CHANGED as u32;
const EV_WINDOW_SHOWN: u32 = crate::sdl3_events::EventType::WINDOW_SHOWN as u32;
const EV_WINDOW_HIDDEN: u32 = crate::sdl3_events::EventType::WINDOW_HIDDEN as u32;
const EV_WINDOW_EXPOSED: u32 = crate::sdl3_events::EventType::WINDOW_EXPOSED as u32;
const EV_WINDOW_MOVED: u32 = crate::sdl3_events::EventType::WINDOW_MOVED as u32;
const EV_WINDOW_RESIZED: u32 = crate::sdl3_events::EventType::WINDOW_RESIZED as u32;
const EV_WINDOW_PIXEL_SIZE_CHANGED: u32 =
    crate::sdl3_events::EventType::WINDOW_PIXEL_SIZE_CHANGED as u32;
const EV_WINDOW_MINIMIZED: u32 = crate::sdl3_events::EventType::WINDOW_MINIMIZED as u32;
const EV_WINDOW_MAXIMIZED: u32 = crate::sdl3_events::EventType::WINDOW_MAXIMIZED as u32;
const EV_WINDOW_RESTORED: u32 = crate::sdl3_events::EventType::WINDOW_RESTORED as u32;
const EV_WINDOW_MOUSE_ENTER: u32 = crate::sdl3_events::EventType::WINDOW_MOUSE_ENTER as u32;
const EV_WINDOW_MOUSE_LEAVE: u32 = crate::sdl3_events::EventType::WINDOW_MOUSE_LEAVE as u32;
const EV_WINDOW_FOCUS_GAINED: u32 = crate::sdl3_events::EventType::WINDOW_FOCUS_GAINED as u32;
const EV_WINDOW_FOCUS_LOST: u32 = crate::sdl3_events::EventType::WINDOW_FOCUS_LOST as u32;
const EV_WINDOW_CLOSE_REQUESTED: u32 = crate::sdl3_events::EventType::WINDOW_CLOSE_REQUESTED as u32;
const EV_WINDOW_HIT_TEST: u32 = crate::sdl3_events::EventType::WINDOW_HIT_TEST as u32;
const EV_WINDOW_ICCPROF_CHANGED: u32 = crate::sdl3_events::EventType::WINDOW_ICCPROF_CHANGED as u32;
const EV_WINDOW_DISPLAY_CHANGED: u32 = crate::sdl3_events::EventType::WINDOW_DISPLAY_CHANGED as u32;
const EV_WINDOW_ENTER_FULLSCREEN: u32 =
    crate::sdl3_events::EventType::WINDOW_ENTER_FULLSCREEN as u32;
const EV_WINDOW_LEAVE_FULLSCREEN: u32 =
    crate::sdl3_events::EventType::WINDOW_LEAVE_FULLSCREEN as u32;
const EV_WINDOW_OCCLUDED: u32 = crate::sdl3_events::EventType::WINDOW_OCCLUDED as u32;
const EV_KEY_DOWN: u32 = crate::sdl3_events::EventType::KEY_DOWN as u32;
const EV_KEY_UP: u32 = crate::sdl3_events::EventType::KEY_UP as u32;
const EV_TEXT_EDITING: u32 = crate::sdl3_events::EventType::TEXT_EDITING as u32;
const EV_TEXT_INPUT: u32 = crate::sdl3_events::EventType::TEXT_INPUT as u32;
const EV_MOUSE_MOTION: u32 = crate::sdl3_events::EventType::MOUSE_MOTION as u32;
const EV_MOUSE_BUTTON_DOWN: u32 = crate::sdl3_events::EventType::MOUSE_BUTTON_DOWN as u32;
const EV_MOUSE_BUTTON_UP: u32 = crate::sdl3_events::EventType::MOUSE_BUTTON_UP as u32;
const EV_MOUSE_WHEEL: u32 = crate::sdl3_events::EventType::MOUSE_WHEEL as u32;
const EV_FINGER_DOWN: u32 = crate::sdl3_events::EventType::FINGER_DOWN as u32;
const EV_FINGER_UP: u32 = crate::sdl3_events::EventType::FINGER_UP as u32;
const EV_FINGER_MOTION: u32 = crate::sdl3_events::EventType::FINGER_MOTION as u32;
const EV_FINGER_CANCELED: u32 = crate::sdl3_events::EventType::FINGER_CANCELED as u32;
const EV_PINCH_BEGIN: u32 = crate::sdl3_events::EventType::PINCH_BEGIN as u32;
const EV_PINCH_UPDATE: u32 = crate::sdl3_events::EventType::PINCH_UPDATE as u32;
const EV_PINCH_END: u32 = crate::sdl3_events::EventType::PINCH_END as u32;
const EV_CLIPBOARD_UPDATE: u32 = crate::sdl3_events::EventType::CLIPBOARD_UPDATE as u32;
const EV_DROP_FILE: u32 = crate::sdl3_events::EventType::DROP_FILE as u32;
const EV_DROP_TEXT: u32 = crate::sdl3_events::EventType::DROP_TEXT as u32;
const EV_DROP_BEGIN: u32 = crate::sdl3_events::EventType::DROP_BEGIN as u32;
const EV_DROP_COMPLETE: u32 = crate::sdl3_events::EventType::DROP_COMPLETE as u32;
const EV_DROP_POSITION: u32 = crate::sdl3_events::EventType::DROP_POSITION as u32;
const EV_AUDIO_DEVICE_ADDED: u32 = crate::sdl3_events::EventType::AUDIO_DEVICE_ADDED as u32;
const EV_AUDIO_DEVICE_REMOVED: u32 = crate::sdl3_events::EventType::AUDIO_DEVICE_REMOVED as u32;
const EV_RENDER_TARGETS_RESET: u32 = crate::sdl3_events::EventType::RENDER_TARGETS_RESET as u32;
const EV_RENDER_DEVICE_RESET: u32 = crate::sdl3_events::EventType::RENDER_DEVICE_RESET as u32;
const EV_RENDER_DEVICE_LOST: u32 = crate::sdl3_events::EventType::RENDER_DEVICE_LOST as u32;
const EV_USER: u32 = crate::sdl3_events::EventType::USER as u32;
const EV_LAST: u32 = crate::sdl3_events::EventType::LAST as u32;

fn c_string_to_string(ptr: *const crate::c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let cstr = unsafe { CStr::from_ptr(ptr) };
    return cstr.to_string_lossy().into_owned();
}

unsafe fn raw_event_type(raw: &crate::Event) -> u32 {
    return unsafe { *(raw as *const crate::Event as *const u32) };
}

/// A window-related event kind.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum WindowEvent {
    None,
    Shown,
    Hidden,
    Exposed,
    Moved(i32, i32),
    Resized(i32, i32),
    PixelSizeChanged(i32, i32),
    Minimized,
    Maximized,
    Occluded,
    Restored,
    MouseEnter,
    MouseLeave,
    FocusGained,
    FocusLost,
    CloseRequested,
    HitTest(i32, i32),
    ICCProfChanged,
    DisplayChanged(i32),
    EnterFullscreen,
    LeaveFullscreen,
}

impl WindowEvent {
    /// Converts raw window event fields to a typed window event.
    pub fn from_raw(id: u32, data1: i32, data2: i32) -> WindowEvent {
        return match id {
            EV_WINDOW_SHOWN => WindowEvent::Shown,
            EV_WINDOW_HIDDEN => WindowEvent::Hidden,
            EV_WINDOW_EXPOSED => WindowEvent::Exposed,
            EV_WINDOW_MOVED => WindowEvent::Moved(data1, data2),
            EV_WINDOW_RESIZED => WindowEvent::Resized(data1, data2),
            EV_WINDOW_PIXEL_SIZE_CHANGED => WindowEvent::PixelSizeChanged(data1, data2),
            EV_WINDOW_MINIMIZED => WindowEvent::Minimized,
            EV_WINDOW_MAXIMIZED => WindowEvent::Maximized,
            EV_WINDOW_OCCLUDED => WindowEvent::Occluded,
            EV_WINDOW_RESTORED => WindowEvent::Restored,
            EV_WINDOW_MOUSE_ENTER => WindowEvent::MouseEnter,
            EV_WINDOW_MOUSE_LEAVE => WindowEvent::MouseLeave,
            EV_WINDOW_FOCUS_GAINED => WindowEvent::FocusGained,
            EV_WINDOW_FOCUS_LOST => WindowEvent::FocusLost,
            EV_WINDOW_CLOSE_REQUESTED => WindowEvent::CloseRequested,
            EV_WINDOW_HIT_TEST => WindowEvent::HitTest(data1, data2),
            EV_WINDOW_ICCPROF_CHANGED => WindowEvent::ICCProfChanged,
            EV_WINDOW_DISPLAY_CHANGED => WindowEvent::DisplayChanged(data1),
            EV_WINDOW_ENTER_FULLSCREEN => WindowEvent::EnterFullscreen,
            EV_WINDOW_LEAVE_FULLSCREEN => WindowEvent::LeaveFullscreen,
            _ => WindowEvent::None,
        };
    }

    fn to_ll(self) -> Option<(crate::sdl3_events::EventType, i32, i32)> {
        use crate::sdl3_events::EventType as T;
        return match self {
            WindowEvent::None => None,
            WindowEvent::Shown => Some((T::WINDOW_SHOWN, 0, 0)),
            WindowEvent::Hidden => Some((T::WINDOW_HIDDEN, 0, 0)),
            WindowEvent::Exposed => Some((T::WINDOW_EXPOSED, 0, 0)),
            WindowEvent::Moved(x, y) => Some((T::WINDOW_MOVED, x, y)),
            WindowEvent::Resized(w, h) => Some((T::WINDOW_RESIZED, w, h)),
            WindowEvent::PixelSizeChanged(w, h) => Some((T::WINDOW_PIXEL_SIZE_CHANGED, w, h)),
            WindowEvent::Minimized => Some((T::WINDOW_MINIMIZED, 0, 0)),
            WindowEvent::Maximized => Some((T::WINDOW_MAXIMIZED, 0, 0)),
            WindowEvent::Occluded => Some((T::WINDOW_OCCLUDED, 0, 0)),
            WindowEvent::Restored => Some((T::WINDOW_RESTORED, 0, 0)),
            WindowEvent::MouseEnter => Some((T::WINDOW_MOUSE_ENTER, 0, 0)),
            WindowEvent::MouseLeave => Some((T::WINDOW_MOUSE_LEAVE, 0, 0)),
            WindowEvent::FocusGained => Some((T::WINDOW_FOCUS_GAINED, 0, 0)),
            WindowEvent::FocusLost => Some((T::WINDOW_FOCUS_LOST, 0, 0)),
            WindowEvent::CloseRequested => Some((T::WINDOW_CLOSE_REQUESTED, 0, 0)),
            WindowEvent::HitTest(x, y) => Some((T::WINDOW_HIT_TEST, x, y)),
            WindowEvent::ICCProfChanged => Some((T::WINDOW_ICCPROF_CHANGED, 0, 0)),
            WindowEvent::DisplayChanged(display) => Some((T::WINDOW_DISPLAY_CHANGED, display, 0)),
            WindowEvent::EnterFullscreen => Some((T::WINDOW_ENTER_FULLSCREEN, 0, 0)),
            WindowEvent::LeaveFullscreen => Some((T::WINDOW_LEAVE_FULLSCREEN, 0, 0)),
        };
    }

    pub fn is_same_kind_as(&self, other: &WindowEvent) -> bool {
        return core::mem::discriminant(self) == core::mem::discriminant(other);
    }
}

/// A display-related event kind.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum DisplayEvent {
    None,
    Orientation(Orientation),
    Added,
    Removed,
    Moved,
    DesktopModeChanged,
    CurrentModeChanged,
    ContentScaleChanged,
}

impl DisplayEvent {
    fn from_raw(id: u32, data1: i32) -> DisplayEvent {
        return match id {
            EV_DISPLAY_ORIENTATION => {
                let value = crate::sdl3_video::DisplayOrientation::from_i32(data1);
                match value {
                    Some(orientation) => {
                        DisplayEvent::Orientation(Orientation::from_ll(orientation))
                    }
                    None => DisplayEvent::None,
                }
            }
            EV_DISPLAY_ADDED => DisplayEvent::Added,
            EV_DISPLAY_REMOVED => DisplayEvent::Removed,
            EV_DISPLAY_MOVED => DisplayEvent::Moved,
            EV_DISPLAY_DESKTOP_MODE_CHANGED => DisplayEvent::DesktopModeChanged,
            EV_DISPLAY_CURRENT_MODE_CHANGED => DisplayEvent::CurrentModeChanged,
            EV_DISPLAY_CONTENT_SCALE_CHANGED => DisplayEvent::ContentScaleChanged,
            _ => DisplayEvent::None,
        };
    }

    pub fn is_same_kind_as(&self, other: &DisplayEvent) -> bool {
        return core::mem::discriminant(self) == core::mem::discriminant(other);
    }
}

trait DisplayOrientationExt {
    fn from_i32(value: i32) -> Option<crate::sdl3_video::DisplayOrientation>;
}

impl DisplayOrientationExt for crate::sdl3_video::DisplayOrientation {
    fn from_i32(value: i32) -> Option<crate::sdl3_video::DisplayOrientation> {
        return match value {
            0 => Some(crate::sdl3_video::DisplayOrientation::UNKNOWN),
            1 => Some(crate::sdl3_video::DisplayOrientation::LANDSCAPE),
            2 => Some(crate::sdl3_video::DisplayOrientation::LANDSCAPE_FLIPPED),
            3 => Some(crate::sdl3_video::DisplayOrientation::PORTRAIT),
            4 => Some(crate::sdl3_video::DisplayOrientation::PORTRAIT_FLIPPED),
            _ => None,
        };
    }
}

/// A typed SDL event.
#[derive(Clone, PartialEq, Debug)]
pub enum Event {
    Quit {
        timestamp: u64,
    },
    AppTerminating {
        timestamp: u64,
    },
    AppLowMemory {
        timestamp: u64,
    },
    AppWillEnterBackground {
        timestamp: u64,
    },
    AppDidEnterBackground {
        timestamp: u64,
    },
    AppWillEnterForeground {
        timestamp: u64,
    },
    AppDidEnterForeground {
        timestamp: u64,
    },
    Display {
        timestamp: u64,
        display: Display,
        display_event: DisplayEvent,
    },
    Window {
        timestamp: u64,
        window_id: u32,
        win_event: WindowEvent,
    },
    KeyDown {
        timestamp: u64,
        window_id: u32,
        keycode: Option<Keycode>,
        scancode: Option<Scancode>,
        keymod: Mod,
        repeat: bool,
        which: u32,
        raw: u16,
    },
    KeyUp {
        timestamp: u64,
        window_id: u32,
        keycode: Option<Keycode>,
        scancode: Option<Scancode>,
        keymod: Mod,
        repeat: bool,
        which: u32,
        raw: u16,
    },
    TextEditing {
        timestamp: u64,
        window_id: u32,
        text: String,
        start: i32,
        length: i32,
    },
    TextInput {
        timestamp: u64,
        window_id: u32,
        text: String,
    },
    MouseMotion {
        timestamp: u64,
        window_id: u32,
        which: u32,
        x: f32,
        y: f32,
        xrel: f32,
        yrel: f32,
    },
    MouseButtonDown {
        timestamp: u64,
        window_id: u32,
        which: u32,
        mouse_btn: MouseButton,
        clicks: u8,
        x: f32,
        y: f32,
    },
    MouseButtonUp {
        timestamp: u64,
        window_id: u32,
        which: u32,
        mouse_btn: MouseButton,
        clicks: u8,
        x: f32,
        y: f32,
    },
    MouseWheel {
        timestamp: u64,
        window_id: u32,
        which: u32,
        x: f32,
        y: f32,
        direction: MouseWheelDirection,
    },
    FingerDown {
        timestamp: u64,
        touch_id: u64,
        finger_id: u64,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        pressure: f32,
        window_id: u32,
    },
    FingerUp {
        timestamp: u64,
        touch_id: u64,
        finger_id: u64,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        pressure: f32,
        window_id: u32,
    },
    FingerMotion {
        timestamp: u64,
        touch_id: u64,
        finger_id: u64,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        pressure: f32,
        window_id: u32,
    },
    FingerCanceled {
        timestamp: u64,
        touch_id: u64,
        finger_id: u64,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        pressure: f32,
        window_id: u32,
    },
    PinchBegin {
        timestamp: u64,
        scale: f32,
        window_id: u32,
    },
    PinchUpdate {
        timestamp: u64,
        scale: f32,
        window_id: u32,
    },
    PinchEnd {
        timestamp: u64,
        scale: f32,
        window_id: u32,
    },
    ClipboardUpdate {
        timestamp: u64,
    },
    DropFile {
        timestamp: u64,
        window_id: u32,
        filename: String,
    },
    DropText {
        timestamp: u64,
        window_id: u32,
        filename: String,
    },
    DropBegin {
        timestamp: u64,
        window_id: u32,
    },
    DropComplete {
        timestamp: u64,
        window_id: u32,
    },
    DropPosition {
        timestamp: u64,
        window_id: u32,
        x: f32,
        y: f32,
    },
    AudioDeviceAdded {
        timestamp: u64,
        which: u32,
        iscapture: bool,
    },
    AudioDeviceRemoved {
        timestamp: u64,
        which: u32,
        iscapture: bool,
    },
    RenderTargetsReset {
        timestamp: u64,
    },
    RenderDeviceReset {
        timestamp: u64,
    },
    RenderDeviceLost {
        timestamp: u64,
    },
    User {
        timestamp: u64,
        window_id: u32,
        type_: u32,
        code: i32,
        data1: *mut crate::c_void,
        data2: *mut crate::c_void,
    },
    Unknown {
        timestamp: u64,
        type_: u32,
    },
}

unsafe impl Send for Event {}
unsafe impl Sync for Event {}

impl Event {
    /// Converts a raw SDL event into a typed event.
    ///
    /// # Safety
    /// The raw event must be fully initialized with the payload matching its type.
    pub unsafe fn from_ll(raw: crate::Event) -> Event {
        return unsafe { Event::from_raw(&raw) };
    }

    /// Converts a raw SDL event reference into a typed event.
    pub fn from_raw(raw: &crate::Event) -> Event {
        let type_ = unsafe { raw_event_type(raw) };
        let timestamp = unsafe { raw.common.timestamp };
        return unsafe { Event::from_raw_unchecked(raw, type_, timestamp) };
    }

    unsafe fn from_raw_unchecked(raw: &crate::Event, type_: u32, fallback_timestamp: u64) -> Event {
        return match type_ {
            EV_QUIT => {
                let event = unsafe { raw.quit };
                Event::Quit {
                    timestamp: event.commonEvent.timestamp,
                }
            }
            EV_TERMINATING => Event::AppTerminating {
                timestamp: fallback_timestamp,
            },
            EV_LOW_MEMORY => Event::AppLowMemory {
                timestamp: fallback_timestamp,
            },
            EV_WILL_ENTER_BACKGROUND => Event::AppWillEnterBackground {
                timestamp: fallback_timestamp,
            },
            EV_DID_ENTER_BACKGROUND => Event::AppDidEnterBackground {
                timestamp: fallback_timestamp,
            },
            EV_WILL_ENTER_FOREGROUND => Event::AppWillEnterForeground {
                timestamp: fallback_timestamp,
            },
            EV_DID_ENTER_FOREGROUND => Event::AppDidEnterForeground {
                timestamp: fallback_timestamp,
            },
            EV_DISPLAY_ORIENTATION
            | EV_DISPLAY_ADDED
            | EV_DISPLAY_REMOVED
            | EV_DISPLAY_MOVED
            | EV_DISPLAY_DESKTOP_MODE_CHANGED
            | EV_DISPLAY_CURRENT_MODE_CHANGED
            | EV_DISPLAY_CONTENT_SCALE_CHANGED => {
                let event = unsafe { raw.display };
                Event::Display {
                    timestamp: event.commonEvent.timestamp,
                    display: Display::from_ll(event.displayID),
                    display_event: DisplayEvent::from_raw(type_, event.data1),
                }
            }
            EV_WINDOW_SHOWN
            | EV_WINDOW_HIDDEN
            | EV_WINDOW_EXPOSED
            | EV_WINDOW_MOVED
            | EV_WINDOW_RESIZED
            | EV_WINDOW_PIXEL_SIZE_CHANGED
            | EV_WINDOW_MINIMIZED
            | EV_WINDOW_MAXIMIZED
            | EV_WINDOW_OCCLUDED
            | EV_WINDOW_RESTORED
            | EV_WINDOW_MOUSE_ENTER
            | EV_WINDOW_MOUSE_LEAVE
            | EV_WINDOW_FOCUS_GAINED
            | EV_WINDOW_FOCUS_LOST
            | EV_WINDOW_CLOSE_REQUESTED
            | EV_WINDOW_HIT_TEST
            | EV_WINDOW_ICCPROF_CHANGED
            | EV_WINDOW_DISPLAY_CHANGED
            | EV_WINDOW_ENTER_FULLSCREEN
            | EV_WINDOW_LEAVE_FULLSCREEN => {
                let event = unsafe { raw.window };
                Event::Window {
                    timestamp: event.commonEvent.timestamp,
                    window_id: event.windowID.0,
                    win_event: WindowEvent::from_raw(type_, event.data1, event.data2),
                }
            }
            EV_KEY_DOWN | EV_KEY_UP => {
                let event = unsafe { raw.key };
                let keycode = Keycode::from_u32(event.key.0);
                let scancode = Scancode::from_i32(event.scancode as i32);
                let keymod = Mod::from_ll(event.r#mod);
                if type_ == EV_KEY_DOWN {
                    Event::KeyDown {
                        timestamp: event.commonEvent.timestamp,
                        window_id: event.windowID.0,
                        keycode,
                        scancode,
                        keymod,
                        repeat: event.repeat,
                        which: event.which.0,
                        raw: event.raw,
                    }
                } else {
                    Event::KeyUp {
                        timestamp: event.commonEvent.timestamp,
                        window_id: event.windowID.0,
                        keycode,
                        scancode,
                        keymod,
                        repeat: event.repeat,
                        which: event.which.0,
                        raw: event.raw,
                    }
                }
            }
            EV_TEXT_EDITING => {
                let event = unsafe { raw.edit };
                Event::TextEditing {
                    timestamp: event.commonEvent.timestamp,
                    window_id: event.windowID.0,
                    text: c_string_to_string(event.text),
                    start: event.start,
                    length: event.length,
                }
            }
            EV_TEXT_INPUT => {
                let event = unsafe { raw.text };
                Event::TextInput {
                    timestamp: event.commonEvent.timestamp,
                    window_id: event.windowID.0,
                    text: c_string_to_string(event.text),
                }
            }
            EV_MOUSE_MOTION => {
                let event = unsafe { raw.motion };
                Event::MouseMotion {
                    timestamp: event.commonEvent.timestamp,
                    window_id: event.windowID.0,
                    which: event.which.0,
                    x: event.x,
                    y: event.y,
                    xrel: event.xrel,
                    yrel: event.yrel,
                }
            }
            EV_MOUSE_BUTTON_DOWN | EV_MOUSE_BUTTON_UP => {
                let event = unsafe { raw.button };
                let mouse_btn = MouseButton::from_ll(event.button);
                if type_ == EV_MOUSE_BUTTON_DOWN {
                    Event::MouseButtonDown {
                        timestamp: event.commonEvent.timestamp,
                        window_id: event.windowID.0,
                        which: event.which.0,
                        mouse_btn,
                        clicks: event.clicks,
                        x: event.x,
                        y: event.y,
                    }
                } else {
                    Event::MouseButtonUp {
                        timestamp: event.commonEvent.timestamp,
                        window_id: event.windowID.0,
                        which: event.which.0,
                        mouse_btn,
                        clicks: event.clicks,
                        x: event.x,
                        y: event.y,
                    }
                }
            }
            EV_MOUSE_WHEEL => {
                let event = unsafe { raw.wheel };
                Event::MouseWheel {
                    timestamp: event.commonEvent.timestamp,
                    window_id: event.windowID.0,
                    which: event.which.0,
                    x: event.x,
                    y: event.y,
                    direction: MouseWheelDirection::from(event.direction),
                }
            }
            EV_FINGER_DOWN | EV_FINGER_UP | EV_FINGER_MOTION | EV_FINGER_CANCELED => {
                let event = unsafe { raw.tfinger };
                if type_ == EV_FINGER_DOWN {
                    Event::FingerDown {
                        timestamp: event.commonEvent.timestamp,
                        touch_id: event.touchID.0,
                        finger_id: event.fingerID.0,
                        x: event.x,
                        y: event.y,
                        dx: event.dx,
                        dy: event.dy,
                        pressure: event.pressure,
                        window_id: event.windowID.0,
                    }
                } else if type_ == EV_FINGER_UP {
                    Event::FingerUp {
                        timestamp: event.commonEvent.timestamp,
                        touch_id: event.touchID.0,
                        finger_id: event.fingerID.0,
                        x: event.x,
                        y: event.y,
                        dx: event.dx,
                        dy: event.dy,
                        pressure: event.pressure,
                        window_id: event.windowID.0,
                    }
                } else if type_ == EV_FINGER_MOTION {
                    Event::FingerMotion {
                        timestamp: event.commonEvent.timestamp,
                        touch_id: event.touchID.0,
                        finger_id: event.fingerID.0,
                        x: event.x,
                        y: event.y,
                        dx: event.dx,
                        dy: event.dy,
                        pressure: event.pressure,
                        window_id: event.windowID.0,
                    }
                } else {
                    Event::FingerCanceled {
                        timestamp: event.commonEvent.timestamp,
                        touch_id: event.touchID.0,
                        finger_id: event.fingerID.0,
                        x: event.x,
                        y: event.y,
                        dx: event.dx,
                        dy: event.dy,
                        pressure: event.pressure,
                        window_id: event.windowID.0,
                    }
                }
            }
            EV_PINCH_BEGIN | EV_PINCH_UPDATE | EV_PINCH_END => {
                let event = unsafe { raw.pinch };
                if type_ == EV_PINCH_BEGIN {
                    Event::PinchBegin {
                        timestamp: event.commonEvent.timestamp,
                        scale: event.scale,
                        window_id: event.windowID.0,
                    }
                } else if type_ == EV_PINCH_UPDATE {
                    Event::PinchUpdate {
                        timestamp: event.commonEvent.timestamp,
                        scale: event.scale,
                        window_id: event.windowID.0,
                    }
                } else {
                    Event::PinchEnd {
                        timestamp: event.commonEvent.timestamp,
                        scale: event.scale,
                        window_id: event.windowID.0,
                    }
                }
            }
            EV_CLIPBOARD_UPDATE => {
                let event = unsafe { raw.clipboard };
                Event::ClipboardUpdate {
                    timestamp: event.commonEvent.timestamp,
                }
            }
            EV_DROP_FILE => {
                let event = unsafe { raw.drop };
                Event::DropFile {
                    timestamp: event.commonEvent.timestamp,
                    window_id: event.windowID.0,
                    filename: c_string_to_string(event.data),
                }
            }
            EV_DROP_TEXT => {
                let event = unsafe { raw.drop };
                Event::DropText {
                    timestamp: event.commonEvent.timestamp,
                    window_id: event.windowID.0,
                    filename: c_string_to_string(event.data),
                }
            }
            EV_DROP_BEGIN => {
                let event = unsafe { raw.drop };
                Event::DropBegin {
                    timestamp: event.commonEvent.timestamp,
                    window_id: event.windowID.0,
                }
            }
            EV_DROP_COMPLETE => {
                let event = unsafe { raw.drop };
                Event::DropComplete {
                    timestamp: event.commonEvent.timestamp,
                    window_id: event.windowID.0,
                }
            }
            EV_DROP_POSITION => {
                let event = unsafe { raw.drop };
                Event::DropPosition {
                    timestamp: event.commonEvent.timestamp,
                    window_id: event.windowID.0,
                    x: event.x,
                    y: event.y,
                }
            }
            EV_AUDIO_DEVICE_ADDED => {
                let event = unsafe { raw.adevice };
                Event::AudioDeviceAdded {
                    timestamp: event.commonEvent.timestamp,
                    which: event.which.0,
                    iscapture: event.recording,
                }
            }
            EV_AUDIO_DEVICE_REMOVED => {
                let event = unsafe { raw.adevice };
                Event::AudioDeviceRemoved {
                    timestamp: event.commonEvent.timestamp,
                    which: event.which.0,
                    iscapture: event.recording,
                }
            }
            EV_RENDER_TARGETS_RESET => {
                let event = unsafe { raw.render };
                Event::RenderTargetsReset {
                    timestamp: event.commonEvent.timestamp,
                }
            }
            EV_RENDER_DEVICE_RESET => {
                let event = unsafe { raw.render };
                Event::RenderDeviceReset {
                    timestamp: event.commonEvent.timestamp,
                }
            }
            EV_RENDER_DEVICE_LOST => {
                let event = unsafe { raw.render };
                Event::RenderDeviceLost {
                    timestamp: event.commonEvent.timestamp,
                }
            }
            _ => {
                if type_ >= EV_USER && type_ <= EV_LAST {
                    let event = unsafe { raw.user };
                    return Event::User {
                        timestamp: event.commonEvent.timestamp,
                        window_id: event.windowID.0,
                        type_: type_,
                        code: event.code,
                        data1: event.data1,
                        data2: event.data2,
                    };
                }
                Event::Unknown {
                    timestamp: fallback_timestamp,
                    type_,
                }
            }
        };
    }

    /// Converts this event into a raw SDL event when possible.
    pub fn to_ll(&self) -> Option<crate::Event> {
        let mut out: crate::Event = unsafe { MaybeUninit::zeroed().assume_init() };
        return match self {
            Event::Quit { timestamp } => {
                let event = crate::sdl3_events::QuitEvent {
                    commonEvent: crate::sdl3_events::CommonEvent {
                        r#type: crate::sdl3_events::EventType::QUIT,
                        _pad0: 0,
                        timestamp: *timestamp,
                    },
                };
                unsafe {
                    out.quit = event;
                }
                Some(out)
            }
            Event::Window {
                timestamp,
                window_id,
                win_event,
            } => {
                let tuple = match win_event.to_ll() {
                    Some(value) => value,
                    None => return None,
                };
                let event = crate::sdl3_events::WindowEvent {
                    commonEvent: crate::sdl3_events::CommonEvent {
                        r#type: tuple.0,
                        _pad0: 0,
                        timestamp: *timestamp,
                    },
                    windowID: crate::sdl3_video::WindowID(*window_id),
                    data1: tuple.1,
                    data2: tuple.2,
                };
                unsafe {
                    out.window = event;
                }
                Some(out)
            }
            Event::KeyDown {
                timestamp,
                window_id,
                keycode,
                scancode,
                keymod,
                repeat,
                which,
                raw,
            } => {
                let scancode = match scancode {
                    Some(value) => value.into_raw(),
                    None => return None,
                };
                let key = match keycode {
                    Some(value) => value.to_ll(),
                    None => crate::sdl3_keycode::Keycode(0),
                };
                let event = crate::sdl3_events::KeyboardEvent {
                    commonEvent: crate::sdl3_events::CommonEvent {
                        r#type: crate::sdl3_events::EventType::KEY_DOWN,
                        _pad0: 0,
                        timestamp: *timestamp,
                    },
                    windowID: crate::sdl3_video::WindowID(*window_id),
                    which: crate::sdl3_keyboard::KeyboardID(*which),
                    scancode,
                    key,
                    r#mod: crate::sdl3_keycode::Keymod(keymod.bits()),
                    raw: *raw,
                    down: true,
                    repeat: *repeat,
                };
                unsafe {
                    out.key = event;
                }
                Some(out)
            }
            Event::KeyUp {
                timestamp,
                window_id,
                keycode,
                scancode,
                keymod,
                repeat,
                which,
                raw,
            } => {
                let scancode = match scancode {
                    Some(value) => value.into_raw(),
                    None => return None,
                };
                let key = match keycode {
                    Some(value) => value.to_ll(),
                    None => crate::sdl3_keycode::Keycode(0),
                };
                let event = crate::sdl3_events::KeyboardEvent {
                    commonEvent: crate::sdl3_events::CommonEvent {
                        r#type: crate::sdl3_events::EventType::KEY_UP,
                        _pad0: 0,
                        timestamp: *timestamp,
                    },
                    windowID: crate::sdl3_video::WindowID(*window_id),
                    which: crate::sdl3_keyboard::KeyboardID(*which),
                    scancode,
                    key,
                    r#mod: crate::sdl3_keycode::Keymod(keymod.bits()),
                    raw: *raw,
                    down: false,
                    repeat: *repeat,
                };
                unsafe {
                    out.key = event;
                }
                Some(out)
            }
            Event::MouseMotion {
                timestamp,
                window_id,
                which,
                x,
                y,
                xrel,
                yrel,
            } => {
                let event = crate::sdl3_events::MouseMotionEvent {
                    commonEvent: crate::sdl3_events::CommonEvent {
                        r#type: crate::sdl3_events::EventType::MOUSE_MOTION,
                        _pad0: 0,
                        timestamp: *timestamp,
                    },
                    windowID: crate::sdl3_video::WindowID(*window_id),
                    which: crate::sdl3_mouse::MouseID(*which),
                    state: crate::sdl3_mouse::MouseButtonFlags(0),
                    x: *x,
                    y: *y,
                    xrel: *xrel,
                    yrel: *yrel,
                };
                unsafe {
                    out.motion = event;
                }
                Some(out)
            }
            Event::MouseButtonDown {
                timestamp,
                window_id,
                which,
                mouse_btn,
                clicks,
                x,
                y,
            } => {
                let event = crate::sdl3_events::MouseButtonEvent {
                    commonEvent: crate::sdl3_events::CommonEvent {
                        r#type: crate::sdl3_events::EventType::MOUSE_BUTTON_DOWN,
                        _pad0: 0,
                        timestamp: *timestamp,
                    },
                    windowID: crate::sdl3_video::WindowID(*window_id),
                    which: crate::sdl3_mouse::MouseID(*which),
                    button: mouse_btn.to_ll(),
                    down: true,
                    clicks: *clicks,
                    _pad0: 0,
                    x: *x,
                    y: *y,
                };
                unsafe {
                    out.button = event;
                }
                Some(out)
            }
            Event::MouseButtonUp {
                timestamp,
                window_id,
                which,
                mouse_btn,
                clicks,
                x,
                y,
            } => {
                let event = crate::sdl3_events::MouseButtonEvent {
                    commonEvent: crate::sdl3_events::CommonEvent {
                        r#type: crate::sdl3_events::EventType::MOUSE_BUTTON_UP,
                        _pad0: 0,
                        timestamp: *timestamp,
                    },
                    windowID: crate::sdl3_video::WindowID(*window_id),
                    which: crate::sdl3_mouse::MouseID(*which),
                    button: mouse_btn.to_ll(),
                    down: false,
                    clicks: *clicks,
                    _pad0: 0,
                    x: *x,
                    y: *y,
                };
                unsafe {
                    out.button = event;
                }
                Some(out)
            }
            Event::MouseWheel {
                timestamp,
                window_id,
                which,
                x,
                y,
                direction,
            } => {
                let event = crate::sdl3_events::MouseWheelEvent {
                    commonEvent: crate::sdl3_events::CommonEvent {
                        r#type: crate::sdl3_events::EventType::MOUSE_WHEEL,
                        _pad0: 0,
                        timestamp: *timestamp,
                    },
                    windowID: crate::sdl3_video::WindowID(*window_id),
                    which: crate::sdl3_mouse::MouseID(*which),
                    x: *x,
                    y: *y,
                    direction: crate::sdl3_mouse::MouseWheelDirection::from(*direction),
                    mouse_x: 0.0,
                    mouse_y: 0.0,
                    integer_x: 0,
                    integer_y: 0,
                };
                unsafe {
                    out.wheel = event;
                }
                Some(out)
            }
            Event::User {
                timestamp,
                window_id,
                type_,
                code,
                data1,
                data2,
            } => {
                let raw_type = match raw_event_type_from_u32(*type_) {
                    Some(value) => value,
                    None => crate::sdl3_events::EventType::USER,
                };
                let event = crate::sdl3_events::UserEvent {
                    commonEvent: crate::sdl3_events::CommonEvent {
                        r#type: raw_type,
                        _pad0: 0,
                        timestamp: *timestamp,
                    },
                    windowID: crate::sdl3_video::WindowID(*window_id),
                    code: *code,
                    data1: *data1,
                    data2: *data2,
                };
                unsafe {
                    out.user = event;
                }
                Some(out)
            }
            _ => None,
        };
    }

    /// Returns true when both events have the same variant.
    pub fn is_same_kind_as(&self, other: &Event) -> bool {
        return core::mem::discriminant(self) == core::mem::discriminant(other);
    }

    /// Alias for [`Event::is_same_kind_as`].
    pub fn has_kind(&self, other: &Event) -> bool {
        return self.is_same_kind_as(other);
    }

    /// Returns the event timestamp in nanoseconds.
    pub fn get_timestamp(&self) -> u64 {
        return match self {
            Event::Quit { timestamp } => *timestamp,
            Event::AppTerminating { timestamp } => *timestamp,
            Event::AppLowMemory { timestamp } => *timestamp,
            Event::AppWillEnterBackground { timestamp } => *timestamp,
            Event::AppDidEnterBackground { timestamp } => *timestamp,
            Event::AppWillEnterForeground { timestamp } => *timestamp,
            Event::AppDidEnterForeground { timestamp } => *timestamp,
            Event::Display { timestamp, .. } => *timestamp,
            Event::Window { timestamp, .. } => *timestamp,
            Event::KeyDown { timestamp, .. } => *timestamp,
            Event::KeyUp { timestamp, .. } => *timestamp,
            Event::TextEditing { timestamp, .. } => *timestamp,
            Event::TextInput { timestamp, .. } => *timestamp,
            Event::MouseMotion { timestamp, .. } => *timestamp,
            Event::MouseButtonDown { timestamp, .. } => *timestamp,
            Event::MouseButtonUp { timestamp, .. } => *timestamp,
            Event::MouseWheel { timestamp, .. } => *timestamp,
            Event::FingerDown { timestamp, .. } => *timestamp,
            Event::FingerUp { timestamp, .. } => *timestamp,
            Event::FingerMotion { timestamp, .. } => *timestamp,
            Event::FingerCanceled { timestamp, .. } => *timestamp,
            Event::PinchBegin { timestamp, .. } => *timestamp,
            Event::PinchUpdate { timestamp, .. } => *timestamp,
            Event::PinchEnd { timestamp, .. } => *timestamp,
            Event::ClipboardUpdate { timestamp } => *timestamp,
            Event::DropFile { timestamp, .. } => *timestamp,
            Event::DropText { timestamp, .. } => *timestamp,
            Event::DropBegin { timestamp, .. } => *timestamp,
            Event::DropComplete { timestamp, .. } => *timestamp,
            Event::DropPosition { timestamp, .. } => *timestamp,
            Event::AudioDeviceAdded { timestamp, .. } => *timestamp,
            Event::AudioDeviceRemoved { timestamp, .. } => *timestamp,
            Event::RenderTargetsReset { timestamp } => *timestamp,
            Event::RenderDeviceReset { timestamp } => *timestamp,
            Event::RenderDeviceLost { timestamp } => *timestamp,
            Event::User { timestamp, .. } => *timestamp,
            Event::Unknown { timestamp, .. } => *timestamp,
        };
    }

    /// Returns the associated window id when present.
    pub fn get_window_id(&self) -> Option<u32> {
        return match self {
            Event::Window { window_id, .. } => Some(*window_id),
            Event::KeyDown { window_id, .. } => Some(*window_id),
            Event::KeyUp { window_id, .. } => Some(*window_id),
            Event::TextEditing { window_id, .. } => Some(*window_id),
            Event::TextInput { window_id, .. } => Some(*window_id),
            Event::MouseMotion { window_id, .. } => Some(*window_id),
            Event::MouseButtonDown { window_id, .. } => Some(*window_id),
            Event::MouseButtonUp { window_id, .. } => Some(*window_id),
            Event::MouseWheel { window_id, .. } => Some(*window_id),
            Event::FingerDown { window_id, .. } => Some(*window_id),
            Event::FingerUp { window_id, .. } => Some(*window_id),
            Event::FingerMotion { window_id, .. } => Some(*window_id),
            Event::FingerCanceled { window_id, .. } => Some(*window_id),
            Event::PinchBegin { window_id, .. } => Some(*window_id),
            Event::PinchUpdate { window_id, .. } => Some(*window_id),
            Event::PinchEnd { window_id, .. } => Some(*window_id),
            Event::DropFile { window_id, .. } => Some(*window_id),
            Event::DropText { window_id, .. } => Some(*window_id),
            Event::DropBegin { window_id, .. } => Some(*window_id),
            Event::DropComplete { window_id, .. } => Some(*window_id),
            Event::DropPosition { window_id, .. } => Some(*window_id),
            Event::User { window_id, .. } => Some(*window_id),
            _ => None,
        };
    }

    pub fn is_keyboard(&self) -> bool {
        return match self {
            Event::KeyDown { .. } | Event::KeyUp { .. } => true,
            _ => false,
        };
    }

    pub fn is_text(&self) -> bool {
        return match self {
            Event::TextEditing { .. } | Event::TextInput { .. } => true,
            _ => false,
        };
    }

    pub fn is_mouse(&self) -> bool {
        return match self {
            Event::MouseMotion { .. }
            | Event::MouseButtonDown { .. }
            | Event::MouseButtonUp { .. }
            | Event::MouseWheel { .. } => true,
            _ => false,
        };
    }

    pub fn is_user(&self) -> bool {
        return match self {
            Event::User { .. } => true,
            _ => false,
        };
    }

    pub fn is_unknown(&self) -> bool {
        return match self {
            Event::Unknown { .. } => true,
            _ => false,
        };
    }
}

fn raw_event_type_from_u32(value: u32) -> Option<crate::sdl3_events::EventType> {
    let raw = match value {
        EV_QUIT => crate::sdl3_events::EventType::QUIT,
        EV_KEY_DOWN => crate::sdl3_events::EventType::KEY_DOWN,
        EV_KEY_UP => crate::sdl3_events::EventType::KEY_UP,
        EV_MOUSE_MOTION => crate::sdl3_events::EventType::MOUSE_MOTION,
        EV_MOUSE_BUTTON_DOWN => crate::sdl3_events::EventType::MOUSE_BUTTON_DOWN,
        EV_MOUSE_BUTTON_UP => crate::sdl3_events::EventType::MOUSE_BUTTON_UP,
        EV_MOUSE_WHEEL => crate::sdl3_events::EventType::MOUSE_WHEEL,
        EV_WINDOW_SHOWN => crate::sdl3_events::EventType::WINDOW_SHOWN,
        EV_WINDOW_HIDDEN => crate::sdl3_events::EventType::WINDOW_HIDDEN,
        EV_WINDOW_EXPOSED => crate::sdl3_events::EventType::WINDOW_EXPOSED,
        EV_WINDOW_MOVED => crate::sdl3_events::EventType::WINDOW_MOVED,
        EV_WINDOW_RESIZED => crate::sdl3_events::EventType::WINDOW_RESIZED,
        EV_WINDOW_PIXEL_SIZE_CHANGED => crate::sdl3_events::EventType::WINDOW_PIXEL_SIZE_CHANGED,
        EV_WINDOW_MINIMIZED => crate::sdl3_events::EventType::WINDOW_MINIMIZED,
        EV_WINDOW_MAXIMIZED => crate::sdl3_events::EventType::WINDOW_MAXIMIZED,
        EV_WINDOW_RESTORED => crate::sdl3_events::EventType::WINDOW_RESTORED,
        EV_WINDOW_OCCLUDED => crate::sdl3_events::EventType::WINDOW_OCCLUDED,
        EV_WINDOW_MOUSE_ENTER => crate::sdl3_events::EventType::WINDOW_MOUSE_ENTER,
        EV_WINDOW_MOUSE_LEAVE => crate::sdl3_events::EventType::WINDOW_MOUSE_LEAVE,
        EV_WINDOW_FOCUS_GAINED => crate::sdl3_events::EventType::WINDOW_FOCUS_GAINED,
        EV_WINDOW_FOCUS_LOST => crate::sdl3_events::EventType::WINDOW_FOCUS_LOST,
        EV_WINDOW_CLOSE_REQUESTED => crate::sdl3_events::EventType::WINDOW_CLOSE_REQUESTED,
        EV_WINDOW_HIT_TEST => crate::sdl3_events::EventType::WINDOW_HIT_TEST,
        EV_WINDOW_ICCPROF_CHANGED => crate::sdl3_events::EventType::WINDOW_ICCPROF_CHANGED,
        EV_WINDOW_DISPLAY_CHANGED => crate::sdl3_events::EventType::WINDOW_DISPLAY_CHANGED,
        EV_WINDOW_ENTER_FULLSCREEN => crate::sdl3_events::EventType::WINDOW_ENTER_FULLSCREEN,
        EV_WINDOW_LEAVE_FULLSCREEN => crate::sdl3_events::EventType::WINDOW_LEAVE_FULLSCREEN,
        EV_USER => crate::sdl3_events::EventType::USER,
        _ => return None,
    };
    return Some(raw);
}

unsafe fn poll_event_raw() -> Option<Event> {
    let mut raw = MaybeUninit::<crate::Event>::uninit();
    let has_pending = unsafe { crate::sdl3_events::PollEvent(raw.as_mut_ptr()) };
    if !has_pending {
        return None;
    }
    let raw = unsafe { raw.assume_init() };
    return Some(Event::from_raw(&raw));
}

unsafe fn wait_event_raw() -> Event {
    let mut raw = MaybeUninit::<crate::Event>::uninit();
    let success = unsafe { crate::sdl3_events::WaitEvent(raw.as_mut_ptr()) };
    if !success {
        panic!("{}", get_error());
    }
    let raw = unsafe { raw.assume_init() };
    return Event::from_raw(&raw);
}

unsafe fn wait_event_timeout_raw(timeout_ms: u32) -> Option<Event> {
    let mut raw = MaybeUninit::<crate::Event>::uninit();
    let timeout = if timeout_ms > i32::MAX as u32 {
        i32::MAX
    } else {
        timeout_ms as i32
    };
    let success = unsafe { crate::sdl3_events::WaitEventTimeout(raw.as_mut_ptr(), timeout) };
    if !success {
        return None;
    }
    let raw = unsafe { raw.assume_init() };
    return Some(Event::from_raw(&raw));
}

impl crate::EventPump {
    /// Polls for the next pending event.
    pub fn poll_event(&mut self) -> Option<Event> {
        return unsafe { poll_event_raw() };
    }

    /// Returns an iterator over currently pending events.
    pub fn poll_iter(&mut self) -> EventPollIterator<'_> {
        return EventPollIterator {
            _marker: PhantomData,
        };
    }

    /// Pumps the event loop.
    #[doc(alias = "SDL_PumpEvents")]
    pub fn pump_events(&mut self) {
        unsafe {
            crate::sdl3_events::PumpEvents();
        }
        return;
    }

    /// Waits indefinitely for the next event.
    pub fn wait_event(&mut self) -> Event {
        return unsafe { wait_event_raw() };
    }

    /// Waits up to `timeout` for the next event.
    pub fn wait_event_timeout(&mut self, timeout: Duration) -> Option<Event> {
        let millis = timeout.as_millis();
        let clamped = if millis > i32::MAX as u128 {
            u32::MAX
        } else {
            millis as u32
        };
        return unsafe { wait_event_timeout_raw(clamped) };
    }

    /// Waits up to `timeout_ms` milliseconds for the next event.
    pub fn wait_event_timeout_ms(&mut self, timeout_ms: u32) -> Option<Event> {
        return unsafe { wait_event_timeout_raw(timeout_ms) };
    }

    /// Returns an iterator that waits for events.
    pub fn wait_iter(&mut self) -> EventWaitIterator<'_> {
        return EventWaitIterator {
            _marker: PhantomData,
        };
    }

    /// Returns an iterator that waits with a timeout for events.
    pub fn wait_timeout_iter(&mut self, timeout: Duration) -> EventWaitTimeoutIterator<'_> {
        let millis = timeout.as_millis();
        let clamped = if millis > i32::MAX as u128 {
            u32::MAX
        } else {
            millis as u32
        };
        return EventWaitTimeoutIterator {
            timeout_ms: clamped,
            _marker: PhantomData,
        };
    }

    /// Returns an iterator that waits with a timeout in milliseconds for events.
    pub fn wait_timeout_iter_ms(&mut self, timeout_ms: u32) -> EventWaitTimeoutIterator<'_> {
        return EventWaitTimeoutIterator {
            timeout_ms,
            _marker: PhantomData,
        };
    }

    /// Pushes an event into the queue.
    pub fn push_event(&mut self, event: Event) -> Result<(), Error> {
        return push_event_raw(event);
    }

    /// Flushes a range of raw event types from the queue.
    #[doc(alias = "SDL_FlushEvents")]
    pub fn flush_events(&mut self, min_type: u32, max_type: u32) {
        let min = match raw_event_type_from_u32(min_type) {
            Some(value) => value,
            None => crate::sdl3_events::EventType::FIRST,
        };
        let max = match raw_event_type_from_u32(max_type) {
            Some(value) => value,
            None => crate::sdl3_events::EventType::LAST,
        };
        unsafe {
            crate::sdl3_events::FlushEvents(min, max);
        }
        return;
    }

    /// Returns a snapshot of keyboard state.
    pub fn keyboard_state(&self) -> crate::keyboard::KeyboardState {
        return crate::keyboard::KeyboardState::new(self);
    }

    /// Returns a snapshot of mouse state.
    pub fn mouse_state(&self) -> crate::mouse::MouseState {
        return crate::mouse::MouseState::new(self);
    }
}

fn push_event_raw(event: Event) -> Result<(), Error> {
    let mut raw = match event.to_ll() {
        Some(value) => value,
        None => return Err(Error("event cannot be converted to raw form".to_owned())),
    };
    let ok = unsafe { crate::sdl3_events::PushEvent(&mut raw) };
    if !ok {
        return Err(get_error());
    }
    return Ok(());
}

impl crate::EventSubsystem {
    /// Pushes an event into the event queue.
    pub fn push_event(&self, event: Event) -> Result<(), Error> {
        return push_event_raw(event);
    }

    /// Flushes a range of raw event types.
    #[doc(alias = "SDL_FlushEvents")]
    pub fn flush_events(&self, min_type: u32, max_type: u32) {
        let min = match raw_event_type_from_u32(min_type) {
            Some(value) => value,
            None => crate::sdl3_events::EventType::FIRST,
        };
        let max = match raw_event_type_from_u32(max_type) {
            Some(value) => value,
            None => crate::sdl3_events::EventType::LAST,
        };
        unsafe {
            crate::sdl3_events::FlushEvents(min, max);
        }
        return;
    }
}

/// Iterator returned by [`crate::EventPump::poll_iter`].
pub struct EventPollIterator<'a> {
    _marker: PhantomData<&'a mut crate::EventPump>,
}

impl Iterator for EventPollIterator<'_> {
    type Item = Event;
    fn next(&mut self) -> Option<Event> {
        return unsafe { poll_event_raw() };
    }
}

/// Iterator returned by [`crate::EventPump::wait_iter`].
pub struct EventWaitIterator<'a> {
    _marker: PhantomData<&'a mut crate::EventPump>,
}

impl Iterator for EventWaitIterator<'_> {
    type Item = Event;
    fn next(&mut self) -> Option<Event> {
        return Some(unsafe { wait_event_raw() });
    }
}

/// Iterator returned by [`crate::EventPump::wait_timeout_iter`].
pub struct EventWaitTimeoutIterator<'a> {
    timeout_ms: u32,
    _marker: PhantomData<&'a mut crate::EventPump>,
}

impl Iterator for EventWaitTimeoutIterator<'_> {
    type Item = Event;
    fn next(&mut self) -> Option<Event> {
        return unsafe { wait_event_timeout_raw(self.timeout_ms) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    fn raw_zeroed() -> crate::Event {
        return unsafe { MaybeUninit::<crate::Event>::zeroed().assume_init() };
    }

    #[test]
    fn converts_quit_and_window_events() {
        let mut raw = raw_zeroed();
        raw.quit = crate::sdl3_events::QuitEvent {
            commonEvent: crate::sdl3_events::CommonEvent {
                r#type: crate::sdl3_events::EventType::QUIT,
                _pad0: 0,
                timestamp: 11,
            },
        };
        let event = Event::from_raw(&raw);
        assert_eq!(event, Event::Quit { timestamp: 11 }, "quit conversion");

        let mut raw = raw_zeroed();
        raw.window = crate::sdl3_events::WindowEvent {
            commonEvent: crate::sdl3_events::CommonEvent {
                r#type: crate::sdl3_events::EventType::WINDOW_RESIZED,
                _pad0: 0,
                timestamp: 22,
            },
            windowID: crate::sdl3_video::WindowID(7),
            data1: 800,
            data2: 600,
        };
        let event = Event::from_raw(&raw);
        assert_eq!(
            event,
            Event::Window {
                timestamp: 22,
                window_id: 7,
                win_event: WindowEvent::Resized(800, 600),
            },
            "window conversion"
        );
    }

    #[test]
    fn converts_key_and_text_events() {
        let mut raw = raw_zeroed();
        raw.key = crate::sdl3_events::KeyboardEvent {
            commonEvent: crate::sdl3_events::CommonEvent {
                r#type: crate::sdl3_events::EventType::KEY_DOWN,
                _pad0: 0,
                timestamp: 33,
            },
            windowID: crate::sdl3_video::WindowID(2),
            which: crate::sdl3_keyboard::KeyboardID(1),
            scancode: crate::sdl3_scancode::Scancode::A,
            key: crate::sdl3_keycode::Keycode(97),
            r#mod: crate::sdl3_keycode::Keymod(1),
            raw: 30,
            down: true,
            repeat: false,
        };
        let event = Event::from_raw(&raw);
        assert_eq!(
            event,
            Event::KeyDown {
                timestamp: 33,
                window_id: 2,
                keycode: Some(Keycode::A),
                scancode: Some(Scancode::A),
                keymod: Mod::LSHIFTMOD,
                repeat: false,
                which: 1,
                raw: 30,
            },
            "key conversion"
        );

        let text = CString::new("hello").unwrap();
        let mut raw = raw_zeroed();
        raw.text = crate::sdl3_events::TextInputEvent {
            commonEvent: crate::sdl3_events::CommonEvent {
                r#type: crate::sdl3_events::EventType::TEXT_INPUT,
                _pad0: 0,
                timestamp: 44,
            },
            windowID: crate::sdl3_video::WindowID(4),
            text: text.as_ptr(),
        };
        let event = Event::from_raw(&raw);
        assert_eq!(
            event,
            Event::TextInput {
                timestamp: 44,
                window_id: 4,
                text: String::from("hello"),
            },
            "text conversion"
        );
    }

    #[test]
    fn converts_mouse_events_and_kinds() {
        let mut raw = raw_zeroed();
        raw.button = crate::sdl3_events::MouseButtonEvent {
            commonEvent: crate::sdl3_events::CommonEvent {
                r#type: crate::sdl3_events::EventType::MOUSE_BUTTON_DOWN,
                _pad0: 0,
                timestamp: 55,
            },
            windowID: crate::sdl3_video::WindowID(5),
            which: crate::sdl3_mouse::MouseID(2),
            button: 1,
            down: true,
            clicks: 2,
            _pad0: 0,
            x: 3.5,
            y: 4.5,
        };
        let event = Event::from_raw(&raw);
        assert_eq!(
            event,
            Event::MouseButtonDown {
                timestamp: 55,
                window_id: 5,
                which: 2,
                mouse_btn: MouseButton::Left,
                clicks: 2,
                x: 3.5,
                y: 4.5,
            },
            "mouse button conversion"
        );
        assert!(event.is_mouse(), "mouse event predicate");
        let same = Event::MouseButtonDown {
            timestamp: 99,
            window_id: 0,
            which: 0,
            mouse_btn: MouseButton::Right,
            clicks: 1,
            x: 0.0,
            y: 0.0,
        };
        assert!(event.is_same_kind_as(&same), "kind comparison");
        assert!(
            !event.is_same_kind_as(&Event::Quit { timestamp: 0 }),
            "different kind"
        );
    }
}
