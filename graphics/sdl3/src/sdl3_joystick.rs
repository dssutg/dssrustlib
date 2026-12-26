use crate::*;

/// SDL struct `Joystick`.
#[repr(C)]
pub struct Joystick {
    _private: [u8; 0],
}

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct JoystickID(pub u32);

/// SDL enum `JoystickType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum JoystickType {
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// Enumerator `GAMEPAD`.
    GAMEPAD = 1,
    /// Enumerator `WHEEL`.
    WHEEL = 2,
    /// Enumerator `ARCADE_STICK`.
    ARCADE_STICK = 3,
    /// Enumerator `FLIGHT_STICK`.
    FLIGHT_STICK = 4,
    /// Enumerator `DANCE_PAD`.
    DANCE_PAD = 5,
    /// Enumerator `GUITAR`.
    GUITAR = 6,
    /// Enumerator `DRUM_KIT`.
    DRUM_KIT = 7,
    /// Enumerator `ARCADE_PAD`.
    ARCADE_PAD = 8,
    /// Enumerator `THROTTLE`.
    THROTTLE = 9,
}

/// SDL constant `JOYSTICK_TYPE_COUNT`.
pub const JOYSTICK_TYPE_COUNT: i32 = 10;

/// SDL enum `JoystickConnectionState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum JoystickConnectionState {
    /// Enumerator `INVALID`.
    INVALID = -1,
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// Enumerator `WIRED`.
    WIRED = 1,
    /// Enumerator `WIRELESS`.
    WIRELESS = 2,
}

/// SDL constant `JOYSTICK_AXIS_MAX`.
pub const JOYSTICK_AXIS_MAX: i16 = 32767;

/// SDL constant `JOYSTICK_AXIS_MIN`.
pub const JOYSTICK_AXIS_MIN: i16 = -32768;

/// SDL struct `VirtualJoystickTouchpadDesc`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VirtualJoystickTouchpadDesc {
    /// the number of simultaneous fingers on this touchpad
    pub nfingers: u16,
    /// Field `padding`.
    pub padding: [u16; 3],
}

/// SDL struct `VirtualJoystickSensorDesc`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VirtualJoystickSensorDesc {
    /// the type of this sensor
    pub r#type: SensorType,
    /// the update frequency of this sensor, may be 0.0f
    pub rate: f32,
}

/// SDL struct `VirtualJoystickDesc`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct VirtualJoystickDesc {
    /// the version of this interface
    pub version: u32,
    /// `SDL_JoystickType`
    pub r#type: u16,
    /// unused
    pub padding: u16,
    /// the USB vendor ID of this joystick
    pub vendor_id: u16,
    /// the USB product ID of this joystick
    pub product_id: u16,
    /// the number of axes on this joystick
    pub naxes: u16,
    /// the number of buttons on this joystick
    pub nbuttons: u16,
    /// the number of balls on this joystick
    pub nballs: u16,
    /// the number of hats on this joystick
    pub nhats: u16,
    /// the number of touchpads on this joystick, requires `touchpads` to point at valid descriptions
    pub ntouchpads: u16,
    /// the number of sensors on this joystick, requires `sensors` to point at valid descriptions
    pub nsensors: u16,
    /// unused
    pub padding2: [u16; 2],
    /// A mask of which buttons are valid for this controller e.g. (1 << SDL_GAMEPAD_BUTTON_SOUTH)
    pub button_mask: u32,
    /// A mask of which axes are valid for this controller e.g. (1 << SDL_GAMEPAD_AXIS_LEFTX)
    pub axis_mask: u32,
    /// the name of the joystick
    pub name: *const c_char,
    /// A pointer to an array of touchpad descriptions, required if `ntouchpads` is > 0
    pub touchpads: *mut VirtualJoystickTouchpadDesc,
    /// A pointer to an array of sensor descriptions, required if `nsensors` is > 0
    pub sensors: *mut VirtualJoystickSensorDesc,
    /// User data pointer passed to callbacks
    pub userdata: *mut c_void,
    /// Called when the joystick state should be updated
    pub Update: Option<unsafe extern "C" fn(userdata: *mut c_void)>,
    /// Called when the player index is set
    pub SetPlayerIndex: Option<unsafe extern "C" fn(userdata: *mut c_void, player_index: c_int)>,
    /// Implements SDL_RumbleJoystick()
    pub Rumble: Option<
        unsafe extern "C" fn(
            userdata: *mut c_void,
            low_frequency_rumble: u16,
            high_frequency_rumble: u16,
        ) -> bool,
    >,
    /// Implements SDL_RumbleJoystickTriggers()
    pub RumbleTriggers: Option<
        unsafe extern "C" fn(userdata: *mut c_void, left_rumble: u16, right_rumble: u16) -> bool,
    >,
    /// Implements SDL_SetJoystickLED()
    pub SetLED:
        Option<unsafe extern "C" fn(userdata: *mut c_void, red: u8, green: u8, blue: u8) -> bool>,
    /// Implements SDL_SendJoystickEffect()
    pub SendEffect:
        Option<unsafe extern "C" fn(userdata: *mut c_void, data: *mut c_void, size: c_int) -> bool>,
    /// Implements SDL_SetGamepadSensorEnabled()
    pub SetSensorsEnabled:
        Option<unsafe extern "C" fn(userdata: *mut c_void, enabled: bool) -> bool>,
    /// Cleans up the userdata when the joystick is detached
    pub Cleanup: Option<unsafe extern "C" fn(userdata: *mut c_void)>,
}

/// SDL constant `PROP_JOYSTICK_CAP_MONO_LED_BOOLEAN`.
pub const PROP_JOYSTICK_CAP_MONO_LED_BOOLEAN: &str = "SDL.joystick.cap.mono_led";

/// SDL constant `PROP_JOYSTICK_CAP_RGB_LED_BOOLEAN`.
pub const PROP_JOYSTICK_CAP_RGB_LED_BOOLEAN: &str = "SDL.joystick.cap.rgb_led";

/// SDL constant `PROP_JOYSTICK_CAP_PLAYER_LED_BOOLEAN`.
pub const PROP_JOYSTICK_CAP_PLAYER_LED_BOOLEAN: &str = "SDL.joystick.cap.player_led";

/// SDL constant `PROP_JOYSTICK_CAP_RUMBLE_BOOLEAN`.
pub const PROP_JOYSTICK_CAP_RUMBLE_BOOLEAN: &str = "SDL.joystick.cap.rumble";

/// SDL constant `PROP_JOYSTICK_CAP_TRIGGER_RUMBLE_BOOLEAN`.
pub const PROP_JOYSTICK_CAP_TRIGGER_RUMBLE_BOOLEAN: &str = "SDL.joystick.cap.trigger_rumble";

/// SDL constant `HAT_CENTERED`.
pub const HAT_CENTERED: u8 = 0;

/// SDL constant `HAT_UP`.
pub const HAT_UP: u8 = 1;

/// SDL constant `HAT_RIGHT`.
pub const HAT_RIGHT: u8 = 2;

/// SDL constant `HAT_DOWN`.
pub const HAT_DOWN: u8 = 4;

/// SDL constant `HAT_LEFT`.
pub const HAT_LEFT: u8 = 8;

/// SDL constant `HAT_RIGHTUP`.
pub const HAT_RIGHTUP: u8 = 3;

/// SDL constant `HAT_RIGHTDOWN`.
pub const HAT_RIGHTDOWN: u8 = 6;

/// SDL constant `HAT_LEFTUP`.
pub const HAT_LEFTUP: u8 = 9;

/// SDL constant `HAT_LEFTDOWN`.
pub const HAT_LEFTDOWN: u8 = 12;

unsafe extern "C" {
    /// SDL C binding `SDL_LockJoysticks`.
    #[link_name = "SDL_LockJoysticks"]
    pub fn LockJoysticks();
    /// SDL C binding `SDL_UnlockJoysticks`.
    #[link_name = "SDL_UnlockJoysticks"]
    pub fn UnlockJoysticks();
    /// SDL C binding `SDL_HasJoystick`.
    #[link_name = "SDL_HasJoystick"]
    pub fn HasJoystick() -> bool;
    /// SDL C binding `SDL_GetJoysticks`.
    #[link_name = "SDL_GetJoysticks"]
    pub fn GetJoysticks(count: *mut c_int) -> *mut JoystickID;
    /// SDL C binding `SDL_GetJoystickNameForID`.
    #[link_name = "SDL_GetJoystickNameForID"]
    pub fn GetJoystickNameForID(instance_id: JoystickID) -> *const c_char;
    /// SDL C binding `SDL_GetJoystickPathForID`.
    #[link_name = "SDL_GetJoystickPathForID"]
    pub fn GetJoystickPathForID(instance_id: JoystickID) -> *const c_char;
    /// SDL C binding `SDL_GetJoystickPlayerIndexForID`.
    #[link_name = "SDL_GetJoystickPlayerIndexForID"]
    pub fn GetJoystickPlayerIndexForID(instance_id: JoystickID) -> c_int;
    /// SDL C binding `SDL_GetJoystickGUIDForID`.
    #[link_name = "SDL_GetJoystickGUIDForID"]
    pub fn GetJoystickGUIDForID(instance_id: JoystickID) -> GUID;
    /// SDL C binding `SDL_GetJoystickVendorForID`.
    #[link_name = "SDL_GetJoystickVendorForID"]
    pub fn GetJoystickVendorForID(instance_id: JoystickID) -> u16;
    /// SDL C binding `SDL_GetJoystickProductForID`.
    #[link_name = "SDL_GetJoystickProductForID"]
    pub fn GetJoystickProductForID(instance_id: JoystickID) -> u16;
    /// SDL C binding `SDL_GetJoystickProductVersionForID`.
    #[link_name = "SDL_GetJoystickProductVersionForID"]
    pub fn GetJoystickProductVersionForID(instance_id: JoystickID) -> u16;
    /// SDL C binding `SDL_GetJoystickTypeForID`.
    #[link_name = "SDL_GetJoystickTypeForID"]
    pub fn GetJoystickTypeForID(instance_id: JoystickID) -> JoystickType;
    /// SDL C binding `SDL_OpenJoystick`.
    #[link_name = "SDL_OpenJoystick"]
    pub fn OpenJoystick(instance_id: JoystickID) -> *mut Joystick;
    /// SDL C binding `SDL_GetJoystickFromID`.
    #[link_name = "SDL_GetJoystickFromID"]
    pub fn GetJoystickFromID(instance_id: JoystickID) -> *mut Joystick;
    /// SDL C binding `SDL_GetJoystickFromPlayerIndex`.
    #[link_name = "SDL_GetJoystickFromPlayerIndex"]
    pub fn GetJoystickFromPlayerIndex(player_index: c_int) -> *mut Joystick;
    /// SDL C binding `SDL_AttachVirtualJoystick`.
    #[link_name = "SDL_AttachVirtualJoystick"]
    pub fn AttachVirtualJoystick(desc: *mut VirtualJoystickDesc) -> JoystickID;
    /// SDL C binding `SDL_DetachVirtualJoystick`.
    #[link_name = "SDL_DetachVirtualJoystick"]
    pub fn DetachVirtualJoystick(instance_id: JoystickID) -> bool;
    /// SDL C binding `SDL_IsJoystickVirtual`.
    #[link_name = "SDL_IsJoystickVirtual"]
    pub fn IsJoystickVirtual(instance_id: JoystickID) -> bool;
    /// SDL C binding `SDL_SetJoystickVirtualAxis`.
    #[link_name = "SDL_SetJoystickVirtualAxis"]
    pub fn SetJoystickVirtualAxis(joystick: *mut Joystick, axis: c_int, value: i16) -> bool;
    /// SDL C binding `SDL_SetJoystickVirtualBall`.
    #[link_name = "SDL_SetJoystickVirtualBall"]
    pub fn SetJoystickVirtualBall(
        joystick: *mut Joystick,
        ball: c_int,
        xrel: i16,
        yrel: i16,
    ) -> bool;
    /// SDL C binding `SDL_SetJoystickVirtualButton`.
    #[link_name = "SDL_SetJoystickVirtualButton"]
    pub fn SetJoystickVirtualButton(joystick: *mut Joystick, button: c_int, down: bool) -> bool;
    /// SDL C binding `SDL_SetJoystickVirtualHat`.
    #[link_name = "SDL_SetJoystickVirtualHat"]
    pub fn SetJoystickVirtualHat(joystick: *mut Joystick, hat: c_int, value: u8) -> bool;
    /// SDL C binding `SDL_SetJoystickVirtualTouchpad`.
    #[link_name = "SDL_SetJoystickVirtualTouchpad"]
    pub fn SetJoystickVirtualTouchpad(
        joystick: *mut Joystick,
        touchpad: c_int,
        finger: c_int,
        down: bool,
        x: f32,
        y: f32,
        pressure: f32,
    ) -> bool;
    /// SDL C binding `SDL_SendJoystickVirtualSensorData`.
    #[link_name = "SDL_SendJoystickVirtualSensorData"]
    pub fn SendJoystickVirtualSensorData(
        joystick: *mut Joystick,
        r#type: SensorType,
        sensor_timestamp: u64,
        data: *mut f32,
        num_values: c_int,
    ) -> bool;
    /// SDL C binding `SDL_GetJoystickProperties`.
    #[link_name = "SDL_GetJoystickProperties"]
    pub fn GetJoystickProperties(joystick: *mut Joystick) -> PropertiesID;
    /// SDL C binding `SDL_GetJoystickName`.
    #[link_name = "SDL_GetJoystickName"]
    pub fn GetJoystickName(joystick: *mut Joystick) -> *const c_char;
    /// SDL C binding `SDL_GetJoystickPath`.
    #[link_name = "SDL_GetJoystickPath"]
    pub fn GetJoystickPath(joystick: *mut Joystick) -> *const c_char;
    /// SDL C binding `SDL_GetJoystickPlayerIndex`.
    #[link_name = "SDL_GetJoystickPlayerIndex"]
    pub fn GetJoystickPlayerIndex(joystick: *mut Joystick) -> c_int;
    /// SDL C binding `SDL_SetJoystickPlayerIndex`.
    #[link_name = "SDL_SetJoystickPlayerIndex"]
    pub fn SetJoystickPlayerIndex(joystick: *mut Joystick, player_index: c_int) -> bool;
    /// SDL C binding `SDL_GetJoystickGUID`.
    #[link_name = "SDL_GetJoystickGUID"]
    pub fn GetJoystickGUID(joystick: *mut Joystick) -> GUID;
    /// SDL C binding `SDL_GetJoystickVendor`.
    #[link_name = "SDL_GetJoystickVendor"]
    pub fn GetJoystickVendor(joystick: *mut Joystick) -> u16;
    /// SDL C binding `SDL_GetJoystickProduct`.
    #[link_name = "SDL_GetJoystickProduct"]
    pub fn GetJoystickProduct(joystick: *mut Joystick) -> u16;
    /// SDL C binding `SDL_GetJoystickProductVersion`.
    #[link_name = "SDL_GetJoystickProductVersion"]
    pub fn GetJoystickProductVersion(joystick: *mut Joystick) -> u16;
    /// SDL C binding `SDL_GetJoystickFirmwareVersion`.
    #[link_name = "SDL_GetJoystickFirmwareVersion"]
    pub fn GetJoystickFirmwareVersion(joystick: *mut Joystick) -> u16;
    /// SDL C binding `SDL_GetJoystickSerial`.
    #[link_name = "SDL_GetJoystickSerial"]
    pub fn GetJoystickSerial(joystick: *mut Joystick) -> *const c_char;
    /// SDL C binding `SDL_GetJoystickType`.
    #[link_name = "SDL_GetJoystickType"]
    pub fn GetJoystickType(joystick: *mut Joystick) -> JoystickType;
    /// SDL C binding `SDL_GetJoystickGUIDInfo`.
    #[link_name = "SDL_GetJoystickGUIDInfo"]
    pub fn GetJoystickGUIDInfo(
        guid: GUID,
        vendor: *mut u16,
        product: *mut u16,
        version: *mut u16,
        crc16: *mut u16,
    );
    /// SDL C binding `SDL_JoystickConnected`.
    #[link_name = "SDL_JoystickConnected"]
    pub fn JoystickConnected(joystick: *mut Joystick) -> bool;
    /// SDL C binding `SDL_GetJoystickID`.
    #[link_name = "SDL_GetJoystickID"]
    pub fn GetJoystickID(joystick: *mut Joystick) -> JoystickID;
    /// SDL C binding `SDL_GetNumJoystickAxes`.
    #[link_name = "SDL_GetNumJoystickAxes"]
    pub fn GetNumJoystickAxes(joystick: *mut Joystick) -> c_int;
    /// SDL C binding `SDL_GetNumJoystickBalls`.
    #[link_name = "SDL_GetNumJoystickBalls"]
    pub fn GetNumJoystickBalls(joystick: *mut Joystick) -> c_int;
    /// SDL C binding `SDL_GetNumJoystickHats`.
    #[link_name = "SDL_GetNumJoystickHats"]
    pub fn GetNumJoystickHats(joystick: *mut Joystick) -> c_int;
    /// SDL C binding `SDL_GetNumJoystickButtons`.
    #[link_name = "SDL_GetNumJoystickButtons"]
    pub fn GetNumJoystickButtons(joystick: *mut Joystick) -> c_int;
    /// SDL C binding `SDL_SetJoystickEventsEnabled`.
    #[link_name = "SDL_SetJoystickEventsEnabled"]
    pub fn SetJoystickEventsEnabled(enabled: bool);
    /// SDL C binding `SDL_JoystickEventsEnabled`.
    #[link_name = "SDL_JoystickEventsEnabled"]
    pub fn JoystickEventsEnabled() -> bool;
    /// SDL C binding `SDL_UpdateJoysticks`.
    #[link_name = "SDL_UpdateJoysticks"]
    pub fn UpdateJoysticks();
    /// SDL C binding `SDL_GetJoystickAxis`.
    #[link_name = "SDL_GetJoystickAxis"]
    pub fn GetJoystickAxis(joystick: *mut Joystick, axis: c_int) -> i16;
    /// SDL C binding `SDL_GetJoystickAxisInitialState`.
    #[link_name = "SDL_GetJoystickAxisInitialState"]
    pub fn GetJoystickAxisInitialState(
        joystick: *mut Joystick,
        axis: c_int,
        state: *mut i16,
    ) -> bool;
    /// SDL C binding `SDL_GetJoystickBall`.
    #[link_name = "SDL_GetJoystickBall"]
    pub fn GetJoystickBall(
        joystick: *mut Joystick,
        ball: c_int,
        dx: *mut c_int,
        dy: *mut c_int,
    ) -> bool;
    /// SDL C binding `SDL_GetJoystickHat`.
    #[link_name = "SDL_GetJoystickHat"]
    pub fn GetJoystickHat(joystick: *mut Joystick, hat: c_int) -> u8;
    /// SDL C binding `SDL_GetJoystickButton`.
    #[link_name = "SDL_GetJoystickButton"]
    pub fn GetJoystickButton(joystick: *mut Joystick, button: c_int) -> bool;
    /// SDL C binding `SDL_RumbleJoystick`.
    #[link_name = "SDL_RumbleJoystick"]
    pub fn RumbleJoystick(
        joystick: *mut Joystick,
        low_frequency_rumble: u16,
        high_frequency_rumble: u16,
        duration_ms: u32,
    ) -> bool;
    /// SDL C binding `SDL_RumbleJoystickTriggers`.
    #[link_name = "SDL_RumbleJoystickTriggers"]
    pub fn RumbleJoystickTriggers(
        joystick: *mut Joystick,
        left_rumble: u16,
        right_rumble: u16,
        duration_ms: u32,
    ) -> bool;
    /// SDL C binding `SDL_SetJoystickLED`.
    #[link_name = "SDL_SetJoystickLED"]
    pub fn SetJoystickLED(joystick: *mut Joystick, red: u8, green: u8, blue: u8) -> bool;
    /// SDL C binding `SDL_SendJoystickEffect`.
    #[link_name = "SDL_SendJoystickEffect"]
    pub fn SendJoystickEffect(joystick: *mut Joystick, data: *mut c_void, size: c_int) -> bool;
    /// SDL C binding `SDL_CloseJoystick`.
    #[link_name = "SDL_CloseJoystick"]
    pub fn CloseJoystick(joystick: *mut Joystick);
    /// SDL C binding `SDL_GetJoystickConnectionState`.
    #[link_name = "SDL_GetJoystickConnectionState"]
    pub fn GetJoystickConnectionState(joystick: *mut Joystick) -> JoystickConnectionState;
    /// SDL C binding `SDL_GetJoystickPowerInfo`.
    #[link_name = "SDL_GetJoystickPowerInfo"]
    pub fn GetJoystickPowerInfo(joystick: *mut Joystick, percent: c_int) -> PowerState;
}
