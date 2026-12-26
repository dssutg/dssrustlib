use crate::*;

/// SDL enum `EventType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum EventType {
    /// Unused (do not remove)
    FIRST = 0,
    /// Application events
    /// User-requested quit
    QUIT = 256,
    /// These application events have special meaning on iOS and Android, see README-ios.md and README-android.md for details
    TERMINATING = 257,
    /// The application is being terminated by the OS. This event must be handled in a callback set with SDL_AddEventWatch(). Called on iOS in applicationWillTerminate() Called on Android in onDestroy()
    LOW_MEMORY = 258,
    /// The application is low on memory, free memory if possible. This event must be handled in a callback set with SDL_AddEventWatch(). Called on iOS in applicationDidReceiveMemoryWarning() Called on Android in onTrimMemory()
    WILL_ENTER_BACKGROUND = 259,
    /// The application is about to enter the background. This event must be handled in a callback set with SDL_AddEventWatch(). Called on iOS in applicationWillResignActive() Called on Android in onPause()
    DID_ENTER_BACKGROUND = 260,
    /// The application did enter the background and may not get CPU for some time. This event must be handled in a callback set with SDL_AddEventWatch(). Called on iOS in applicationDidEnterBackground() Called on Android in onPause()
    WILL_ENTER_FOREGROUND = 261,
    /// The application is about to enter the foreground. This event must be handled in a callback set with SDL_AddEventWatch(). Called on iOS in applicationWillEnterForeground() Called on Android in onResume()
    DID_ENTER_FOREGROUND = 262,
    /// The application is now interactive. This event must be handled in a callback set with SDL_AddEventWatch(). Called on iOS in applicationDidBecomeActive() Called on Android in onResume()
    LOCALE_CHANGED = 263,
    /// The user's locale preferences have changed.
    SYSTEM_THEME_CHANGED = 264,
    /// The system theme changed
    /// Display events
    /// 0x150 was SDL_DISPLAYEVENT, reserve the number for sdl2-compat
    /// Display orientation has changed to data1
    DISPLAY_ORIENTATION = 337,
    /// Enumerator `DISPLAY_ADDED`.
    DISPLAY_ADDED = 338,
    /// Display has been added to the system
    DISPLAY_REMOVED = 339,
    /// Display has been removed from the system
    DISPLAY_MOVED = 340,
    /// Display has changed position
    DISPLAY_DESKTOP_MODE_CHANGED = 341,
    /// Display has changed desktop mode
    DISPLAY_CURRENT_MODE_CHANGED = 342,
    /// Display has changed current mode
    DISPLAY_CONTENT_SCALE_CHANGED = 343,
    /// Display has changed usable bounds
    DISPLAY_USABLE_BOUNDS_CHANGED = 344,
    /// Window events
    /// 0x200 was SDL_WINDOWEVENT, reserve the number for sdl2-compat
    /// 0x201 was SYSWM, reserve the number for sdl2-compat
    /// Window has been shown
    WINDOW_SHOWN = 514,
    /// Enumerator `WINDOW_HIDDEN`.
    WINDOW_HIDDEN = 515,
    /// Window has been hidden
    WINDOW_EXPOSED = 516,
    /// Window has been exposed and should be redrawn, and can be redrawn directly from event watchers for this event
    WINDOW_MOVED = 517,
    /// Window has been moved to data1, data2
    WINDOW_RESIZED = 518,
    /// Window has been resized to data1xdata2
    WINDOW_PIXEL_SIZE_CHANGED = 519,
    /// The pixel size of the window has changed to data1xdata2
    WINDOW_METAL_VIEW_RESIZED = 520,
    /// The pixel size of a Metal view associated with the window has changed
    WINDOW_MINIMIZED = 521,
    /// Window has been minimized
    WINDOW_MAXIMIZED = 522,
    /// Window has been maximized
    WINDOW_RESTORED = 523,
    /// Window has been restored to normal size and position
    WINDOW_MOUSE_ENTER = 524,
    /// Window has gained mouse focus
    WINDOW_MOUSE_LEAVE = 525,
    /// Window has lost mouse focus
    WINDOW_FOCUS_GAINED = 526,
    /// Window has gained keyboard focus
    WINDOW_FOCUS_LOST = 527,
    /// Window has lost keyboard focus
    WINDOW_CLOSE_REQUESTED = 528,
    /// The window manager requests that the window be closed
    WINDOW_HIT_TEST = 529,
    /// Window had a hit test that wasn't SDL_HITTEST_NORMAL
    WINDOW_ICCPROF_CHANGED = 530,
    /// The ICC profile of the window's display has changed
    WINDOW_DISPLAY_CHANGED = 531,
    /// Window has been moved to display data1
    WINDOW_DISPLAY_SCALE_CHANGED = 532,
    /// Window display scale has been changed
    WINDOW_SAFE_AREA_CHANGED = 533,
    /// The window safe area has been changed
    WINDOW_OCCLUDED = 534,
    /// The window has been occluded
    WINDOW_ENTER_FULLSCREEN = 535,
    /// The window has entered fullscreen mode
    WINDOW_LEAVE_FULLSCREEN = 536,
    /// The window has left fullscreen mode
    WINDOW_DESTROYED = 537,
    /// The window with the associated ID is being or has been destroyed. If this message is being handled in an event watcher, the window handle is still valid and can still be used to retrieve any properties associated with the window. Otherwise, the handle has already been destroyed and all resources associated with it are invalid
    WINDOW_HDR_STATE_CHANGED = 538,
    /// Keyboard events
    /// Key pressed
    KEY_DOWN = 768,
    /// Enumerator `KEY_UP`.
    KEY_UP = 769,
    /// Key released
    TEXT_EDITING = 770,
    /// Keyboard text editing (composition)
    TEXT_INPUT = 771,
    /// Keyboard text input
    KEYMAP_CHANGED = 772,
    /// Keymap changed due to a system event such as an input language or keyboard layout change.
    KEYBOARD_ADDED = 773,
    /// A new keyboard has been inserted into the system
    KEYBOARD_REMOVED = 774,
    /// A keyboard has been removed
    TEXT_EDITING_CANDIDATES = 775,
    /// Keyboard text editing candidates
    SCREEN_KEYBOARD_SHOWN = 776,
    /// The on-screen keyboard has been shown
    SCREEN_KEYBOARD_HIDDEN = 777,
    /// The on-screen keyboard has been hidden
    /// Mouse events
    /// Mouse moved
    MOUSE_MOTION = 1024,
    /// Enumerator `MOUSE_BUTTON_DOWN`.
    MOUSE_BUTTON_DOWN = 1025,
    /// Mouse button pressed
    MOUSE_BUTTON_UP = 1026,
    /// Mouse button released
    MOUSE_WHEEL = 1027,
    /// Mouse wheel motion
    MOUSE_ADDED = 1028,
    /// A new mouse has been inserted into the system
    MOUSE_REMOVED = 1029,
    /// A mouse has been removed
    /// Joystick events
    /// Joystick axis motion
    JOYSTICK_AXIS_MOTION = 1536,
    /// Enumerator `JOYSTICK_BALL_MOTION`.
    JOYSTICK_BALL_MOTION = 1537,
    /// Joystick trackball motion
    JOYSTICK_HAT_MOTION = 1538,
    /// Joystick hat position change
    JOYSTICK_BUTTON_DOWN = 1539,
    /// Joystick button pressed
    JOYSTICK_BUTTON_UP = 1540,
    /// Joystick button released
    JOYSTICK_ADDED = 1541,
    /// A new joystick has been inserted into the system
    JOYSTICK_REMOVED = 1542,
    /// An opened joystick has been removed
    JOYSTICK_BATTERY_UPDATED = 1543,
    /// Joystick battery level change
    JOYSTICK_UPDATE_COMPLETE = 1544,
    /// Joystick update is complete
    /// Gamepad events
    /// Gamepad axis motion
    GAMEPAD_AXIS_MOTION = 1616,
    /// Enumerator `GAMEPAD_BUTTON_DOWN`.
    GAMEPAD_BUTTON_DOWN = 1617,
    /// Gamepad button pressed
    GAMEPAD_BUTTON_UP = 1618,
    /// Gamepad button released
    GAMEPAD_ADDED = 1619,
    /// A new gamepad has been inserted into the system
    GAMEPAD_REMOVED = 1620,
    /// A gamepad has been removed
    GAMEPAD_REMAPPED = 1621,
    /// The gamepad mapping was updated
    GAMEPAD_TOUCHPAD_DOWN = 1622,
    /// Gamepad touchpad was touched
    GAMEPAD_TOUCHPAD_MOTION = 1623,
    /// Gamepad touchpad finger was moved
    GAMEPAD_TOUCHPAD_UP = 1624,
    /// Gamepad touchpad finger was lifted
    GAMEPAD_SENSOR_UPDATE = 1625,
    /// Gamepad sensor was updated
    GAMEPAD_UPDATE_COMPLETE = 1626,
    /// Gamepad update is complete
    GAMEPAD_STEAM_HANDLE_UPDATED = 1627,
    /// Gamepad Steam handle has changed
    /// Touch events
    FINGER_DOWN = 1792,
    /// Enumerator `FINGER_UP`.
    FINGER_UP = 1793,
    /// Enumerator `FINGER_MOTION`.
    FINGER_MOTION = 1794,
    /// Enumerator `FINGER_CANCELED`.
    FINGER_CANCELED = 1795,
    /// Pinch events
    /// Pinch gesture started
    PINCH_BEGIN = 1808,
    /// Enumerator `PINCH_UPDATE`.
    PINCH_UPDATE = 1809,
    /// Pinch gesture updated
    PINCH_END = 1810,
    /// Pinch gesture ended
    /// 0x800, 0x801, and 0x802 were the Gesture events from SDL2. Do not reuse these values! sdl2-compat needs them!
    /// Clipboard events
    /// The clipboard changed
    CLIPBOARD_UPDATE = 2304,
    /// Drag and drop events
    /// The system requests a file open
    DROP_FILE = 4096,
    /// Enumerator `DROP_TEXT`.
    DROP_TEXT = 4097,
    /// text/plain drag-and-drop event
    DROP_BEGIN = 4098,
    /// A new set of drops is beginning (NULL filename)
    DROP_COMPLETE = 4099,
    /// Current set of drops is now complete (NULL filename)
    DROP_POSITION = 4100,
    /// Position while moving over the window
    /// Audio hotplug events
    /// A new audio device is available
    AUDIO_DEVICE_ADDED = 4352,
    /// Enumerator `AUDIO_DEVICE_REMOVED`.
    AUDIO_DEVICE_REMOVED = 4353,
    /// An audio device has been removed.
    AUDIO_DEVICE_FORMAT_CHANGED = 4354,
    /// An audio device's format has been changed by the system.
    /// Sensor events
    /// A sensor was updated
    SENSOR_UPDATE = 4608,
    /// Pressure-sensitive pen events
    /// Pressure-sensitive pen has become available
    PEN_PROXIMITY_IN = 4864,
    /// Enumerator `PEN_PROXIMITY_OUT`.
    PEN_PROXIMITY_OUT = 4865,
    /// Pressure-sensitive pen has become unavailable
    PEN_DOWN = 4866,
    /// Pressure-sensitive pen touched drawing surface
    PEN_UP = 4867,
    /// Pressure-sensitive pen stopped touching drawing surface
    PEN_BUTTON_DOWN = 4868,
    /// Pressure-sensitive pen button pressed
    PEN_BUTTON_UP = 4869,
    /// Pressure-sensitive pen button released
    PEN_MOTION = 4870,
    /// Pressure-sensitive pen is moving on the tablet
    PEN_AXIS = 4871,
    /// Pressure-sensitive pen angle/pressure/etc changed
    /// Camera hotplug events
    /// A new camera device is available
    CAMERA_DEVICE_ADDED = 5120,
    /// Enumerator `CAMERA_DEVICE_REMOVED`.
    CAMERA_DEVICE_REMOVED = 5121,
    /// A camera device has been removed.
    CAMERA_DEVICE_APPROVED = 5122,
    /// A camera device has been approved for use by the user.
    CAMERA_DEVICE_DENIED = 5123,
    /// A camera device has been denied for use by the user.
    /// Render events
    /// The render targets have been reset and their contents need to be updated
    RENDER_TARGETS_RESET = 8192,
    /// Enumerator `RENDER_DEVICE_RESET`.
    RENDER_DEVICE_RESET = 8193,
    /// The device has been reset and all textures need to be recreated
    RENDER_DEVICE_LOST = 8194,
    /// The device has been lost and can't be recovered.
    /// Reserved events for private platforms
    PRIVATE0 = 16384,
    /// Enumerator `PRIVATE1`.
    PRIVATE1 = 16385,
    /// Enumerator `PRIVATE2`.
    PRIVATE2 = 16386,
    /// Enumerator `PRIVATE3`.
    PRIVATE3 = 16387,
    /// Internal events
    /// Signals the end of an event poll cycle
    POLL_SENTINEL = 32512,
    /// Events USER through LAST are for your use, and should be allocated with SDL_RegisterEvents()
    USER = 32768,
    /// This last event is only for bounding internal arrays
    LAST = 65535,
}
impl EventType {
    /// Enumerator `DISPLAY_FIRST`.
    pub const DISPLAY_FIRST: Self = Self::DISPLAY_ORIENTATION;
    /// Enumerator `DISPLAY_LAST`.
    pub const DISPLAY_LAST: Self = Self::DISPLAY_USABLE_BOUNDS_CHANGED;
    /// Window HDR properties have changed
    pub const WINDOW_FIRST: Self = Self::WINDOW_SHOWN;
    /// Enumerator `WINDOW_LAST`.
    pub const WINDOW_LAST: Self = Self::WINDOW_HDR_STATE_CHANGED;
}

/// SDL struct `CommonEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CommonEvent {
    /// Event type, shared with all events, Uint32 to cover user events which are not in the SDL_EventType enumeration
    pub r#type: EventType,
    ///
    pub _pad0: u32,
    /// In nanoseconds, populated using SDL_GetTicksNS()
    pub timestamp: u64,
}

/// SDL struct `DisplayEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayEvent {
    /// SDL_DISPLAYEVENT_*
    pub commonEvent: CommonEvent,
    /// The associated display
    pub displayID: DisplayID,
    /// event dependent data
    pub data1: i32,
    /// event dependent data
    pub data2: i32,
}

/// SDL struct `WindowEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowEvent {
    /// SDL_EVENT_WINDOW_*
    pub commonEvent: CommonEvent,
    /// The associated window
    pub windowID: WindowID,
    /// event dependent data
    pub data1: i32,
    /// event dependent data
    pub data2: i32,
}

/// SDL struct `KeyboardDeviceEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyboardDeviceEvent {
    /// SDL_EVENT_KEYBOARD_ADDED or SDL_EVENT_KEYBOARD_REMOVED
    pub commonEvent: CommonEvent,
    /// The keyboard instance id
    pub which: KeyboardID,
}

/// SDL struct `KeyboardEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyboardEvent {
    /// SDL_EVENT_KEY_DOWN or SDL_EVENT_KEY_UP
    pub commonEvent: CommonEvent,
    /// The window with keyboard focus, if any
    pub windowID: WindowID,
    /// The keyboard instance id, or 0 if unknown or virtual
    pub which: KeyboardID,
    /// SDL physical key code
    pub scancode: Scancode,
    /// SDL virtual key code
    pub key: Keycode,
    /// current key modifiers
    pub r#mod: Keymod,
    /// The platform dependent scancode for this event
    pub raw: u16,
    /// true if the key is pressed
    pub down: bool,
    /// true if this is a key repeat
    pub repeat: bool,
}

/// SDL struct `TextEditingEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextEditingEvent {
    /// SDL_EVENT_TEXT_EDITING
    pub commonEvent: CommonEvent,
    /// The window with keyboard focus, if any
    pub windowID: WindowID,
    /// The editing text
    pub text: *const c_char,
    /// The start cursor of selected editing text, or -1 if not set
    pub start: i32,
    /// The length of selected editing text, or -1 if not set
    pub length: i32,
}

/// SDL struct `TextEditingCandidatesEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextEditingCandidatesEvent {
    /// SDL_EVENT_TEXT_EDITING_CANDIDATES
    pub commonEvent: CommonEvent,
    /// The window with keyboard focus, if any
    pub windowID: WindowID,
    /// The list of candidates, or NULL if there are no candidates available
    pub candidates: *mut *const c_char,
    /// The number of strings in `candidates`
    pub num_candidates: i32,
    /// The index of the selected candidate, or -1 if no candidate is selected
    pub selected_candidate: i32,
    /// true if the list is horizontal, false if it's vertical
    pub horizontal: bool,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
    ///
    pub _pad2: u8,
}

/// SDL struct `TextInputEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextInputEvent {
    /// SDL_EVENT_TEXT_INPUT
    pub commonEvent: CommonEvent,
    /// The window with keyboard focus, if any
    pub windowID: WindowID,
    /// The input text, UTF-8 encoded
    pub text: *const c_char,
}

/// SDL struct `MouseDeviceEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MouseDeviceEvent {
    /// SDL_EVENT_MOUSE_ADDED or SDL_EVENT_MOUSE_REMOVED
    pub commonEvent: CommonEvent,
    /// The mouse instance id
    pub which: MouseID,
}

/// SDL struct `MouseMotionEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MouseMotionEvent {
    /// SDL_EVENT_MOUSE_MOTION
    pub commonEvent: CommonEvent,
    /// The window with mouse focus, if any
    pub windowID: WindowID,
    /// The mouse instance id in relative mode, SDL_TOUCH_MOUSEID for touch events, or 0
    pub which: MouseID,
    /// The current button state
    pub state: MouseButtonFlags,
    /// X coordinate, relative to window
    pub x: f32,
    /// Y coordinate, relative to window
    pub y: f32,
    /// The relative motion in the X direction
    pub xrel: f32,
    /// The relative motion in the Y direction
    pub yrel: f32,
}

/// SDL struct `MouseButtonEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MouseButtonEvent {
    /// SDL_EVENT_MOUSE_BUTTON_DOWN or SDL_EVENT_MOUSE_BUTTON_UP
    pub commonEvent: CommonEvent,
    /// The window with mouse focus, if any
    pub windowID: WindowID,
    /// The mouse instance id in relative mode, SDL_TOUCH_MOUSEID for touch events, or 0
    pub which: MouseID,
    /// The mouse button index
    pub button: u8,
    /// true if the button is pressed
    pub down: bool,
    /// 1 for single-click, 2 for double-click, etc.
    pub clicks: u8,
    ///
    pub _pad0: u8,
    /// X coordinate, relative to window
    pub x: f32,
    /// Y coordinate, relative to window
    pub y: f32,
}

/// SDL struct `MouseWheelEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MouseWheelEvent {
    /// SDL_EVENT_MOUSE_WHEEL
    pub commonEvent: CommonEvent,
    /// The window with mouse focus, if any
    pub windowID: WindowID,
    /// The mouse instance id in relative mode or 0
    pub which: MouseID,
    /// The amount scrolled horizontally, positive to the right and negative to the left
    pub x: f32,
    /// The amount scrolled vertically, positive away from the user and negative toward the user
    pub y: f32,
    /// Set to one of the SDL_MOUSEWHEEL_* defines. When FLIPPED the values in X and Y will be opposite. Multiply by -1 to change them back
    pub direction: MouseWheelDirection,
    /// X coordinate, relative to window
    pub mouse_x: f32,
    /// Y coordinate, relative to window
    pub mouse_y: f32,
    /// The amount scrolled horizontally, accumulated to whole scroll "ticks" (added in 3.2.12)
    pub integer_x: i32,
    /// The amount scrolled vertically, accumulated to whole scroll "ticks" (added in 3.2.12)
    pub integer_y: i32,
}

/// SDL struct `JoyAxisEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JoyAxisEvent {
    /// SDL_EVENT_JOYSTICK_AXIS_MOTION
    pub commonEvent: CommonEvent,
    /// The joystick instance id
    pub which: JoystickID,
    /// The joystick axis index
    pub axis: u8,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
    ///
    pub _pad2: u8,
    /// The axis value (range: -32768 to 32767)
    pub value: i16,
    ///
    pub _pad3: u16,
}

/// SDL struct `JoyBallEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JoyBallEvent {
    /// SDL_EVENT_JOYSTICK_BALL_MOTION
    pub commonEvent: CommonEvent,
    /// The joystick instance id
    pub which: JoystickID,
    /// The joystick trackball index
    pub ball: u8,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
    ///
    pub _pad2: u8,
    /// The relative motion in the X direction
    pub xrel: i16,
    /// The relative motion in the Y direction
    pub yrel: i16,
}

/// SDL struct `JoyHatEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JoyHatEvent {
    /// SDL_EVENT_JOYSTICK_HAT_MOTION
    pub commonEvent: CommonEvent,
    /// The joystick instance id
    pub which: JoystickID,
    /// The joystick hat index
    pub hat: u8,
    /// The hat position value. \sa SDL_HAT_LEFTUP SDL_HAT_UP SDL_HAT_RIGHTUP \sa SDL_HAT_LEFT SDL_HAT_CENTERED SDL_HAT_RIGHT \sa SDL_HAT_LEFTDOWN SDL_HAT_DOWN SDL_HAT_RIGHTDOWN
    /// Note that zero means the POV is centered.
    pub value: u8,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
}

/// SDL struct `JoyButtonEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JoyButtonEvent {
    /// SDL_EVENT_JOYSTICK_BUTTON_DOWN or SDL_EVENT_JOYSTICK_BUTTON_UP
    pub commonEvent: CommonEvent,
    /// The joystick instance id
    pub which: JoystickID,
    /// The joystick button index
    pub button: u8,
    /// true if the button is pressed
    pub down: bool,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
}

/// SDL struct `JoyDeviceEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JoyDeviceEvent {
    /// SDL_EVENT_JOYSTICK_ADDED or SDL_EVENT_JOYSTICK_REMOVED or SDL_EVENT_JOYSTICK_UPDATE_COMPLETE
    pub commonEvent: CommonEvent,
    /// The joystick instance id
    pub which: JoystickID,
}

/// SDL struct `JoyBatteryEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JoyBatteryEvent {
    /// SDL_EVENT_JOYSTICK_BATTERY_UPDATED
    pub commonEvent: CommonEvent,
    /// The joystick instance id
    pub which: JoystickID,
    /// The joystick battery state
    pub state: PowerState,
    /// The joystick battery percent charge remaining
    pub percent: c_int,
}

/// SDL struct `GamepadAxisEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GamepadAxisEvent {
    /// SDL_EVENT_GAMEPAD_AXIS_MOTION
    pub commonEvent: CommonEvent,
    /// The joystick instance id
    pub which: JoystickID,
    /// The gamepad axis (SDL_GamepadAxis)
    pub axis: u8,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
    ///
    pub _pad2: u8,
    /// The axis value (range: -32768 to 32767)
    pub value: i16,
    ///
    pub _pad3: u16,
}

/// SDL struct `GamepadButtonEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GamepadButtonEvent {
    /// SDL_EVENT_GAMEPAD_BUTTON_DOWN or SDL_EVENT_GAMEPAD_BUTTON_UP
    pub commonEvent: CommonEvent,
    /// The joystick instance id
    pub which: JoystickID,
    /// The gamepad button (SDL_GamepadButton)
    pub button: u8,
    /// true if the button is pressed
    pub down: bool,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
}

/// SDL struct `GamepadDeviceEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GamepadDeviceEvent {
    /// SDL_EVENT_GAMEPAD_ADDED, SDL_EVENT_GAMEPAD_REMOVED, or SDL_EVENT_GAMEPAD_REMAPPED, SDL_EVENT_GAMEPAD_UPDATE_COMPLETE or SDL_EVENT_GAMEPAD_STEAM_HANDLE_UPDATED
    pub commonEvent: CommonEvent,
    /// The joystick instance id
    pub which: JoystickID,
}

/// SDL struct `GamepadTouchpadEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GamepadTouchpadEvent {
    /// SDL_EVENT_GAMEPAD_TOUCHPAD_DOWN or SDL_EVENT_GAMEPAD_TOUCHPAD_MOTION or SDL_EVENT_GAMEPAD_TOUCHPAD_UP
    pub commonEvent: CommonEvent,
    /// The joystick instance id
    pub which: JoystickID,
    /// The index of the touchpad
    pub touchpad: i32,
    /// The index of the finger on the touchpad
    pub finger: i32,
    /// Normalized in the range 0...1 with 0 being on the left
    pub x: f32,
    /// Normalized in the range 0...1 with 0 being at the top
    pub y: f32,
    /// Normalized in the range 0...1
    pub pressure: f32,
}

/// SDL struct `GamepadSensorEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GamepadSensorEvent {
    /// SDL_EVENT_GAMEPAD_SENSOR_UPDATE
    pub commonEvent: CommonEvent,
    /// The joystick instance id
    pub which: JoystickID,
    /// The type of the sensor, one of the values of SDL_SensorType
    pub sensor: i32,
    /// Up to 3 values from the sensor, as defined in SDL_sensor.h
    pub data: [f32; 3],
    /// The timestamp of the sensor reading in nanoseconds, not necessarily synchronized with the system clock
    pub sensor_timestamp: u64,
}

/// SDL struct `AudioDeviceEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AudioDeviceEvent {
    /// SDL_EVENT_AUDIO_DEVICE_ADDED, or SDL_EVENT_AUDIO_DEVICE_REMOVED, or SDL_EVENT_AUDIO_DEVICE_FORMAT_CHANGED
    pub commonEvent: CommonEvent,
    /// SDL_AudioDeviceID for the device being added or removed or changing
    pub which: AudioDeviceID,
    /// false if a playback device, true if a recording device.
    pub recording: bool,
    ///
    pub _pad0: u8,
    ///
    pub _pad1: u8,
    ///
    pub _pad2: u8,
}

/// SDL struct `CameraDeviceEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraDeviceEvent {
    /// SDL_EVENT_CAMERA_DEVICE_ADDED, SDL_EVENT_CAMERA_DEVICE_REMOVED, SDL_EVENT_CAMERA_DEVICE_APPROVED, SDL_EVENT_CAMERA_DEVICE_DENIED
    pub commonEvent: CommonEvent,
    /// SDL_CameraID for the device being added or removed or changing
    pub which: CameraID,
}

/// SDL struct `RenderEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderEvent {
    /// SDL_EVENT_RENDER_TARGETS_RESET, SDL_EVENT_RENDER_DEVICE_RESET, SDL_EVENT_RENDER_DEVICE_LOST
    pub commonEvent: CommonEvent,
    /// The window containing the renderer in question.
    pub windowID: WindowID,
}

/// SDL struct `TouchFingerEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchFingerEvent {
    /// SDL_EVENT_FINGER_DOWN, SDL_EVENT_FINGER_UP, SDL_EVENT_FINGER_MOTION, or SDL_EVENT_FINGER_CANCELED
    pub commonEvent: CommonEvent,
    /// The touch device id
    pub touchID: TouchID,
    /// Field `fingerID`.
    pub fingerID: FingerID,
    /// Normalized in the range 0...1
    pub x: f32,
    /// Normalized in the range 0...1
    pub y: f32,
    /// Normalized in the range -1...1
    pub dx: f32,
    /// Normalized in the range -1...1
    pub dy: f32,
    /// Normalized in the range 0...1
    pub pressure: f32,
    /// The window underneath the finger, if any
    pub windowID: WindowID,
}

/// SDL struct `PinchFingerEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PinchFingerEvent {
    /// Field `commonEvent`.
    pub commonEvent: CommonEvent,
    /// The scale change since the last SDL_EVENT_PINCH_UPDATE. Scale < 1 is "zoom out". Scale > 1 is "zoom in".
    pub scale: f32,
    /// The window underneath the finger, if any
    pub windowID: WindowID,
}

/// SDL struct `PenProximityEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PenProximityEvent {
    /// SDL_EVENT_PEN_PROXIMITY_IN or SDL_EVENT_PEN_PROXIMITY_OUT
    pub commonEvent: CommonEvent,
    /// The window with pen focus, if any
    pub windowID: WindowID,
    /// The pen instance id
    pub which: PenID,
    /// Complete pen input state at time of event (added in 3.4.16).
    pub pen_state: PenInputFlags,
    /// the device type of the pen, if known (added in 3.4.18).
    pub device_type: PenDeviceType,
}

/// SDL struct `PenMotionEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PenMotionEvent {
    /// SDL_EVENT_PEN_MOTION
    pub commonEvent: CommonEvent,
    /// The window with pen focus, if any
    pub windowID: WindowID,
    /// The pen instance id
    pub which: PenID,
    /// Complete pen input state at time of event
    pub pen_state: PenInputFlags,
    /// X coordinate, relative to window
    pub x: f32,
    /// Y coordinate, relative to window
    pub y: f32,
    /// the device type of the pen, if known (added in 3.4.18).
    pub device_type: PenDeviceType,
}

/// SDL struct `PenTouchEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PenTouchEvent {
    /// SDL_EVENT_PEN_DOWN or SDL_EVENT_PEN_UP
    pub commonEvent: CommonEvent,
    /// The window with pen focus, if any
    pub windowID: WindowID,
    /// The pen instance id
    pub which: PenID,
    /// Complete pen input state at time of event
    pub pen_state: PenInputFlags,
    /// X coordinate, relative to window
    pub x: f32,
    /// Y coordinate, relative to window
    pub y: f32,
    /// true if eraser end is used (not all pens support this).
    pub eraser: bool,
    /// true if the pen is touching or false if the pen is lifted off
    pub down: bool,
    /// the device type of the pen, if known (added in 3.4.18).
    pub device_type: PenDeviceType,
}

/// SDL struct `PenButtonEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PenButtonEvent {
    /// SDL_EVENT_PEN_BUTTON_DOWN or SDL_EVENT_PEN_BUTTON_UP
    pub commonEvent: CommonEvent,
    /// The window with mouse focus, if any
    pub windowID: WindowID,
    /// The pen instance id
    pub which: PenID,
    /// Complete pen input state at time of event
    pub pen_state: PenInputFlags,
    /// X coordinate, relative to window
    pub x: f32,
    /// Y coordinate, relative to window
    pub y: f32,
    /// The pen button index (first button is 1).
    pub button: u8,
    /// true if the button is pressed
    pub down: bool,
    /// the device type of the pen, if known (added in 3.4.18).
    pub device_type: PenDeviceType,
}

/// SDL struct `PenAxisEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PenAxisEvent {
    /// SDL_EVENT_PEN_AXIS
    pub commonEvent: CommonEvent,
    /// The window with pen focus, if any
    pub windowID: WindowID,
    /// The pen instance id
    pub which: PenID,
    /// Complete pen input state at time of event
    pub pen_state: PenInputFlags,
    /// X coordinate, relative to window
    pub x: f32,
    /// Y coordinate, relative to window
    pub y: f32,
    /// Axis that has changed
    pub axis: PenAxis,
    /// New value of axis
    pub value: f32,
    /// the device type of the pen, if known (added in 3.4.18).
    pub device_type: PenDeviceType,
}

/// SDL struct `DropEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DropEvent {
    /// SDL_EVENT_DROP_BEGIN or SDL_EVENT_DROP_FILE or SDL_EVENT_DROP_TEXT or SDL_EVENT_DROP_COMPLETE or SDL_EVENT_DROP_POSITION
    pub commonEvent: CommonEvent,
    /// The window that was dropped on, if any
    pub windowID: WindowID,
    /// X coordinate, relative to window (not on begin)
    pub x: f32,
    /// Y coordinate, relative to window (not on begin)
    pub y: f32,
    /// The source app that sent this drop event, or NULL if that isn't available
    pub source: *const c_char,
    /// The text for SDL_EVENT_DROP_TEXT and the file name for SDL_EVENT_DROP_FILE, NULL for other events
    pub data: *const c_char,
}

/// SDL struct `ClipboardEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipboardEvent {
    /// SDL_EVENT_CLIPBOARD_UPDATE
    pub commonEvent: CommonEvent,
    /// are we owning the clipboard (internal update)
    pub owner: bool,
    /// number of mime types
    pub num_mime_types: i32,
    /// current mime types
    pub mime_types: *mut *const c_char,
}

/// SDL struct `SensorEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SensorEvent {
    /// SDL_EVENT_SENSOR_UPDATE
    pub commonEvent: CommonEvent,
    /// The instance ID of the sensor
    pub which: SensorID,
    /// Up to 6 values from the sensor - additional values can be queried using SDL_GetSensorData()
    pub data: [f32; 6],
    /// The timestamp of the sensor reading in nanoseconds, not necessarily synchronized with the system clock
    pub sensor_timestamp: u64,
}

/// SDL struct `QuitEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuitEvent {
    /// SDL_EVENT_QUIT
    pub commonEvent: CommonEvent,
}

/// SDL struct `UserEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UserEvent {
    /// SDL_EVENT_USER through SDL_EVENT_LAST, Uint32 because these are not in the SDL_EventType enumeration
    pub commonEvent: CommonEvent,
    /// The associated window if any
    pub windowID: WindowID,
    /// User defined event code
    pub code: i32,
    /// User defined data pointer
    pub data1: *mut c_void,
    /// User defined data pointer
    pub data2: *mut c_void,
}

/// SDL union `Event`.
#[repr(C)]
#[derive(Clone, Copy)]
pub union Event {
    /// Event type, shared with all events, Uint32 to cover user events which are not in the SDL_EventType enumeration
    pub r#type: EventType,
    /// Common event data
    pub common: CommonEvent,
    /// Display event data
    pub display: DisplayEvent,
    /// Window event data
    pub window: WindowEvent,
    /// Keyboard device change event data
    pub kdevice: KeyboardDeviceEvent,
    /// Keyboard event data
    pub key: KeyboardEvent,
    /// Text editing event data
    pub edit: TextEditingEvent,
    /// Text editing candidates event data
    pub edit_candidates: TextEditingCandidatesEvent,
    /// Text input event data
    pub text: TextInputEvent,
    /// Mouse device change event data
    pub mdevice: MouseDeviceEvent,
    /// Mouse motion event data
    pub motion: MouseMotionEvent,
    /// Mouse button event data
    pub button: MouseButtonEvent,
    /// Mouse wheel event data
    pub wheel: MouseWheelEvent,
    /// Joystick device change event data
    pub jdevice: JoyDeviceEvent,
    /// Joystick axis event data
    pub jaxis: JoyAxisEvent,
    /// Joystick ball event data
    pub jball: JoyBallEvent,
    /// Joystick hat event data
    pub jhat: JoyHatEvent,
    /// Joystick button event data
    pub jbutton: JoyButtonEvent,
    /// Joystick battery event data
    pub jbattery: JoyBatteryEvent,
    /// Gamepad device event data
    pub gdevice: GamepadDeviceEvent,
    /// Gamepad axis event data
    pub gaxis: GamepadAxisEvent,
    /// Gamepad button event data
    pub gbutton: GamepadButtonEvent,
    /// Gamepad touchpad event data
    pub gtouchpad: GamepadTouchpadEvent,
    /// Gamepad sensor event data
    pub gsensor: GamepadSensorEvent,
    /// Audio device event data
    pub adevice: AudioDeviceEvent,
    /// Camera device event data
    pub cdevice: CameraDeviceEvent,
    /// Sensor event data
    pub sensor: SensorEvent,
    /// Quit request event data
    pub quit: QuitEvent,
    /// Custom event data
    pub user: UserEvent,
    /// Touch finger event data
    pub tfinger: TouchFingerEvent,
    /// Pinch event data
    pub pinch: PinchFingerEvent,
    /// Pen proximity event data
    pub pproximity: PenProximityEvent,
    /// Pen tip touching event data
    pub ptouch: PenTouchEvent,
    /// Pen motion event data
    pub pmotion: PenMotionEvent,
    /// Pen button event data
    pub pbutton: PenButtonEvent,
    /// Pen axis event data
    pub paxis: PenAxisEvent,
    /// Render event data
    pub render: RenderEvent,
    /// Drag and drop event data
    pub drop: DropEvent,
    /// Clipboard event data
    pub clipboard: ClipboardEvent,
    /// This is necessary for ABI compatibility between Visual C++ and GCC. Visual C++ will respect the push pack pragma and use 52 bytes (size of SDL_TextEditingEvent, the largest structure for 32-bit and 64-bit architectures) for this union, and GCC will use the alignment of the largest datatype within the union, which is 8 bytes on 64-bit architectures.
    /// So... we'll add _to force the size to be the same for both.
    /// On architectures where pointers are 16 bytes, this needs rounding up to the next multiple of 16, 64, and on architectures where pointers are even larger the size of SDL_UserEvent will dominate as being 3 pointers.
    pub padding: [u8; 128],
}

/// SDL enum `EventAction`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum EventAction {
    /// Enumerator `ADDEVENT`.
    ADDEVENT = 0,
    /// Add events to the back of the queue.
    PEEKEVENT = 1,
    /// Check but don't remove events from the queue front.
    GETEVENT = 2,
}

/// Callback type `EventFilter`.
pub type EventFilter =
    Option<unsafe extern "C" fn(userdata: *mut c_void, event: *mut Event) -> bool>;

unsafe extern "C" {
    /// SDL C binding `SDL_PumpEvents`.
    #[link_name = "SDL_PumpEvents"]
    pub fn PumpEvents();
    /// SDL C binding `SDL_PeepEvents`.
    #[link_name = "SDL_PeepEvents"]
    pub fn PeepEvents(
        events: *mut Event,
        numevents: c_int,
        action: EventAction,
        minType: EventType,
        maxType: EventType,
    ) -> c_int;
    /// SDL C binding `SDL_HasEvent`.
    #[link_name = "SDL_HasEvent"]
    pub fn HasEvent(r#type: EventType) -> bool;
    /// SDL C binding `SDL_HasEvents`.
    #[link_name = "SDL_HasEvents"]
    pub fn HasEvents(minType: EventType, maxType: EventType) -> bool;
    /// SDL C binding `SDL_FlushEvent`.
    #[link_name = "SDL_FlushEvent"]
    pub fn FlushEvent(r#type: EventType);
    /// SDL C binding `SDL_FlushEvents`.
    #[link_name = "SDL_FlushEvents"]
    pub fn FlushEvents(minType: EventType, maxType: EventType);
    /// SDL C binding `SDL_PollEvent`.
    #[link_name = "SDL_PollEvent"]
    pub fn PollEvent(event: *mut Event) -> bool;
    /// SDL C binding `SDL_WaitEvent`.
    #[link_name = "SDL_WaitEvent"]
    pub fn WaitEvent(event: *mut Event) -> bool;
    /// SDL C binding `SDL_WaitEventTimeout`.
    #[link_name = "SDL_WaitEventTimeout"]
    pub fn WaitEventTimeout(event: *mut Event, timeoutMS: i32) -> bool;
    /// SDL C binding `SDL_PushEvent`.
    #[link_name = "SDL_PushEvent"]
    pub fn PushEvent(event: *mut Event) -> bool;
    /// SDL C binding `SDL_SetEventFilter`.
    #[link_name = "SDL_SetEventFilter"]
    pub fn SetEventFilter(filter: EventFilter, userdata: *mut c_void);
    /// SDL C binding `SDL_GetEventFilter`.
    #[link_name = "SDL_GetEventFilter"]
    pub fn GetEventFilter(filter: *mut EventFilter, userdata: *mut *mut c_void) -> bool;
    /// SDL C binding `SDL_AddEventWatch`.
    #[link_name = "SDL_AddEventWatch"]
    pub fn AddEventWatch(filter: EventFilter, userdata: *mut c_void) -> bool;
    /// SDL C binding `SDL_RemoveEventWatch`.
    #[link_name = "SDL_RemoveEventWatch"]
    pub fn RemoveEventWatch(filter: EventFilter, userdata: *mut c_void);
    /// SDL C binding `SDL_FilterEvents`.
    #[link_name = "SDL_FilterEvents"]
    pub fn FilterEvents(filter: EventFilter, userdata: *mut c_void);
    /// SDL C binding `SDL_SetEventEnabled`.
    #[link_name = "SDL_SetEventEnabled"]
    pub fn SetEventEnabled(r#type: EventType, enabled: bool);
    /// SDL C binding `SDL_EventEnabled`.
    #[link_name = "SDL_EventEnabled"]
    pub fn EventEnabled(r#type: EventType) -> bool;
    /// SDL C binding `SDL_RegisterEvents`.
    #[link_name = "SDL_RegisterEvents"]
    pub fn RegisterEvents(numevents: c_int) -> u32;
    /// SDL C binding `SDL_GetWindowFromEvent`.
    #[link_name = "SDL_GetWindowFromEvent"]
    pub fn GetWindowFromEvent(event: *mut Event) -> *mut Window;
    /// SDL C binding `SDL_GetEventDescription`.
    #[link_name = "SDL_GetEventDescription"]
    pub fn GetEventDescription(event: *mut Event, buf: *mut u8, buflen: c_int) -> c_int;
}
