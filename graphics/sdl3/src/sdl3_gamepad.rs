use crate::*;

/// SDL struct `Gamepad`.
#[repr(C)]
pub struct Gamepad {
    _private: [u8; 0],
}

/// SDL enum `GamepadType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GamepadType {
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// Enumerator `STANDARD`.
    STANDARD = 1,
    /// Enumerator `XBOX360`.
    XBOX360 = 2,
    /// Enumerator `XBOXONE`.
    XBOXONE = 3,
    /// Enumerator `PS3`.
    PS3 = 4,
    /// Enumerator `PS4`.
    PS4 = 5,
    /// Enumerator `PS5`.
    PS5 = 6,
    /// Enumerator `NINTENDO_SWITCH_PRO`.
    NINTENDO_SWITCH_PRO = 7,
    /// Enumerator `NINTENDO_SWITCH_JOYCON_LEFT`.
    NINTENDO_SWITCH_JOYCON_LEFT = 8,
    /// Enumerator `NINTENDO_SWITCH_JOYCON_RIGHT`.
    NINTENDO_SWITCH_JOYCON_RIGHT = 9,
    /// Enumerator `NINTENDO_SWITCH_JOYCON_PAIR`.
    NINTENDO_SWITCH_JOYCON_PAIR = 10,
    /// Enumerator `GAMECUBE`.
    GAMECUBE = 11,
    /// Enumerator `STEAM`.
    STEAM = 12,
    /// Enumerator `COUNT`.
    COUNT = 13,
}

/// SDL enum `GamepadButton`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GamepadButton {
    /// Enumerator `INVALID`.
    INVALID = -1,
    /// Enumerator `SOUTH`.
    SOUTH = 0,
    /// Bottom face button (e.g. Xbox A button)
    EAST = 1,
    /// Right face button (e.g. Xbox B button)
    WEST = 2,
    /// Left face button (e.g. Xbox X button)
    NORTH = 3,
    /// Top face button (e.g. Xbox Y button)
    BACK = 4,
    /// Enumerator `GUIDE`.
    GUIDE = 5,
    /// Enumerator `START`.
    START = 6,
    /// Enumerator `LEFT_STICK`.
    LEFT_STICK = 7,
    /// Enumerator `RIGHT_STICK`.
    RIGHT_STICK = 8,
    /// Enumerator `LEFT_SHOULDER`.
    LEFT_SHOULDER = 9,
    /// Enumerator `RIGHT_SHOULDER`.
    RIGHT_SHOULDER = 10,
    /// Enumerator `DPAD_UP`.
    DPAD_UP = 11,
    /// Enumerator `DPAD_DOWN`.
    DPAD_DOWN = 12,
    /// Enumerator `DPAD_LEFT`.
    DPAD_LEFT = 13,
    /// Enumerator `DPAD_RIGHT`.
    DPAD_RIGHT = 14,
    /// Enumerator `MISC1`.
    MISC1 = 15,
    /// Additional button (e.g. Xbox Series X share button, PS5 microphone button, Nintendo Switch Pro capture button, Amazon Luna microphone button, Google Stadia capture button)
    RIGHT_PADDLE1 = 16,
    /// Upper or primary paddle, under your right hand (e.g. Xbox Elite paddle P1)
    LEFT_PADDLE1 = 17,
    /// Upper or primary paddle, under your left hand (e.g. Xbox Elite paddle P3)
    RIGHT_PADDLE2 = 18,
    /// Lower or secondary paddle, under your right hand (e.g. Xbox Elite paddle P2)
    LEFT_PADDLE2 = 19,
    /// Lower or secondary paddle, under your left hand (e.g. Xbox Elite paddle P4)
    TOUCHPAD = 20,
    /// PS4/PS5 touchpad button
    MISC2 = 21,
    /// Additional button
    MISC3 = 22,
    /// Additional button
    MISC4 = 23,
    /// Additional button
    MISC5 = 24,
    /// Additional button
    MISC6 = 25,
}

/// SDL enum `GamepadButtonLabel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GamepadButtonLabel {
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// Enumerator `A`.
    A = 1,
    /// Enumerator `B`.
    B = 2,
    /// Enumerator `X`.
    X = 3,
    /// Enumerator `Y`.
    Y = 4,
    /// Enumerator `CROSS`.
    CROSS = 5,
    /// Enumerator `CIRCLE`.
    CIRCLE = 6,
    /// Enumerator `SQUARE`.
    SQUARE = 7,
    /// Enumerator `TRIANGLE`.
    TRIANGLE = 8,
}

/// SDL enum `GamepadAxis`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GamepadAxis {
    /// Enumerator `INVALID`.
    INVALID = -1,
    /// Enumerator `LEFTX`.
    LEFTX = 0,
    /// Enumerator `LEFTY`.
    LEFTY = 1,
    /// Enumerator `RIGHTX`.
    RIGHTX = 2,
    /// Enumerator `RIGHTY`.
    RIGHTY = 3,
    /// Enumerator `LEFT_TRIGGER`.
    LEFT_TRIGGER = 4,
    /// Enumerator `RIGHT_TRIGGER`.
    RIGHT_TRIGGER = 5,
}

/// SDL enum `GamepadBindingType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GamepadBindingType {
    /// Enumerator `NONE`.
    NONE = 0,
    /// Enumerator `BUTTON`.
    BUTTON = 1,
    /// Enumerator `AXIS`.
    AXIS = 2,
    /// Enumerator `HAT`.
    HAT = 3,
}

/// SDL struct `GamepadBinding`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GamepadBinding {
    /// Field `input_type`.
    pub input_type: GamepadBindingType,
    /// Field `input`.
    pub input: GamepadBinding_input,
    /// Field `output_type`.
    pub output_type: GamepadBindingType,
    /// Field `output`.
    pub output: GamepadBinding_output,
}

/// SDL constant `PROP_GAMEPAD_CAP_MONO_LED_BOOLEAN`.
pub const PROP_GAMEPAD_CAP_MONO_LED_BOOLEAN: &str = PROP_JOYSTICK_CAP_MONO_LED_BOOLEAN;

/// SDL constant `PROP_GAMEPAD_CAP_RGB_LED_BOOLEAN`.
pub const PROP_GAMEPAD_CAP_RGB_LED_BOOLEAN: &str = PROP_JOYSTICK_CAP_RGB_LED_BOOLEAN;

/// SDL constant `PROP_GAMEPAD_CAP_PLAYER_LED_BOOLEAN`.
pub const PROP_GAMEPAD_CAP_PLAYER_LED_BOOLEAN: &str = PROP_JOYSTICK_CAP_PLAYER_LED_BOOLEAN;

/// SDL constant `PROP_GAMEPAD_CAP_RUMBLE_BOOLEAN`.
pub const PROP_GAMEPAD_CAP_RUMBLE_BOOLEAN: &str = PROP_JOYSTICK_CAP_RUMBLE_BOOLEAN;

/// SDL constant `PROP_GAMEPAD_CAP_TRIGGER_RUMBLE_BOOLEAN`.
pub const PROP_GAMEPAD_CAP_TRIGGER_RUMBLE_BOOLEAN: &str = PROP_JOYSTICK_CAP_TRIGGER_RUMBLE_BOOLEAN;

///
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GamepadBinding_input_axis {
    /// Field `axis`.
    pub axis: c_int,
    /// Field `axis_min`.
    pub axis_min: c_int,
    /// Field `axis_max`.
    pub axis_max: c_int,
}

///
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GamepadBinding_input_hat {
    /// Field `hat`.
    pub hat: c_int,
    /// Field `hat_mask`.
    pub hat_mask: c_int,
}

///
#[repr(C)]
#[derive(Clone, Copy)]
pub union GamepadBinding_input {
    /// Field `button`.
    pub button: c_int,
    /// Field `axis`.
    pub axis: GamepadBinding_input_axis,
    /// Field `hat`.
    pub hat: GamepadBinding_input_hat,
}

///
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GamepadBinding_output_axis {
    /// Field `axis`.
    pub axis: GamepadAxis,
    /// Field `axis_min`.
    pub axis_min: c_int,
    /// Field `axis_max`.
    pub axis_max: c_int,
}

///
#[repr(C)]
#[derive(Clone, Copy)]
pub union GamepadBinding_output {
    /// Field `button`.
    pub button: GamepadButton,
    /// Field `axis`.
    pub axis: GamepadBinding_output_axis,
}

unsafe extern "C" {
    /// SDL C binding `SDL_AddGamepadMapping`.
    #[link_name = "SDL_AddGamepadMapping"]
    pub fn AddGamepadMapping(mapping: *const c_char) -> c_int;
    /// SDL C binding `SDL_AddGamepadMappingsFromIO`.
    #[link_name = "SDL_AddGamepadMappingsFromIO"]
    pub fn AddGamepadMappingsFromIO(src: *mut IOStream, closeio: bool) -> c_int;
    /// SDL C binding `SDL_AddGamepadMappingsFromFile`.
    #[link_name = "SDL_AddGamepadMappingsFromFile"]
    pub fn AddGamepadMappingsFromFile(file: *const c_char) -> c_int;
    /// SDL C binding `SDL_ReloadGamepadMappings`.
    #[link_name = "SDL_ReloadGamepadMappings"]
    pub fn ReloadGamepadMappings() -> bool;
    /// SDL C binding `SDL_GetGamepadMappings`.
    #[link_name = "SDL_GetGamepadMappings"]
    pub fn GetGamepadMappings(count: *mut c_int) -> *mut *mut u8;
    /// SDL C binding `SDL_GetGamepadMappingForGUID`.
    #[link_name = "SDL_GetGamepadMappingForGUID"]
    pub fn GetGamepadMappingForGUID(guid: GUID) -> *mut u8;
    /// SDL C binding `SDL_GetGamepadMapping`.
    #[link_name = "SDL_GetGamepadMapping"]
    pub fn GetGamepadMapping(gamepad: *mut Gamepad) -> *mut u8;
    /// SDL C binding `SDL_SetGamepadMapping`.
    #[link_name = "SDL_SetGamepadMapping"]
    pub fn SetGamepadMapping(instance_id: JoystickID, mapping: *const c_char) -> bool;
    /// SDL C binding `SDL_HasGamepad`.
    #[link_name = "SDL_HasGamepad"]
    pub fn HasGamepad() -> bool;
    /// SDL C binding `SDL_GetGamepads`.
    #[link_name = "SDL_GetGamepads"]
    pub fn GetGamepads(count: *mut c_int) -> *mut JoystickID;
    /// SDL C binding `SDL_IsGamepad`.
    #[link_name = "SDL_IsGamepad"]
    pub fn IsGamepad(instance_id: JoystickID) -> bool;
    /// SDL C binding `SDL_GetGamepadNameForID`.
    #[link_name = "SDL_GetGamepadNameForID"]
    pub fn GetGamepadNameForID(instance_id: JoystickID) -> *const c_char;
    /// SDL C binding `SDL_GetGamepadPathForID`.
    #[link_name = "SDL_GetGamepadPathForID"]
    pub fn GetGamepadPathForID(instance_id: JoystickID) -> *const c_char;
    /// SDL C binding `SDL_GetGamepadPlayerIndexForID`.
    #[link_name = "SDL_GetGamepadPlayerIndexForID"]
    pub fn GetGamepadPlayerIndexForID(instance_id: JoystickID) -> c_int;
    /// SDL C binding `SDL_GetGamepadGUIDForID`.
    #[link_name = "SDL_GetGamepadGUIDForID"]
    pub fn GetGamepadGUIDForID(instance_id: JoystickID) -> GUID;
    /// SDL C binding `SDL_GetGamepadVendorForID`.
    #[link_name = "SDL_GetGamepadVendorForID"]
    pub fn GetGamepadVendorForID(instance_id: JoystickID) -> u16;
    /// SDL C binding `SDL_GetGamepadProductForID`.
    #[link_name = "SDL_GetGamepadProductForID"]
    pub fn GetGamepadProductForID(instance_id: JoystickID) -> u16;
    /// SDL C binding `SDL_GetGamepadProductVersionForID`.
    #[link_name = "SDL_GetGamepadProductVersionForID"]
    pub fn GetGamepadProductVersionForID(instance_id: JoystickID) -> u16;
    /// SDL C binding `SDL_GetGamepadTypeForID`.
    #[link_name = "SDL_GetGamepadTypeForID"]
    pub fn GetGamepadTypeForID(instance_id: JoystickID) -> GamepadType;
    /// SDL C binding `SDL_GetRealGamepadTypeForID`.
    #[link_name = "SDL_GetRealGamepadTypeForID"]
    pub fn GetRealGamepadTypeForID(instance_id: JoystickID) -> GamepadType;
    /// SDL C binding `SDL_GetGamepadMappingForID`.
    #[link_name = "SDL_GetGamepadMappingForID"]
    pub fn GetGamepadMappingForID(instance_id: JoystickID) -> *mut u8;
    /// SDL C binding `SDL_OpenGamepad`.
    #[link_name = "SDL_OpenGamepad"]
    pub fn OpenGamepad(instance_id: JoystickID) -> *mut Gamepad;
    /// SDL C binding `SDL_GetGamepadFromID`.
    #[link_name = "SDL_GetGamepadFromID"]
    pub fn GetGamepadFromID(instance_id: JoystickID) -> *mut Gamepad;
    /// SDL C binding `SDL_GetGamepadFromPlayerIndex`.
    #[link_name = "SDL_GetGamepadFromPlayerIndex"]
    pub fn GetGamepadFromPlayerIndex(player_index: c_int) -> *mut Gamepad;
    /// SDL C binding `SDL_GetGamepadProperties`.
    #[link_name = "SDL_GetGamepadProperties"]
    pub fn GetGamepadProperties(gamepad: *mut Gamepad) -> PropertiesID;
    /// SDL C binding `SDL_GetGamepadID`.
    #[link_name = "SDL_GetGamepadID"]
    pub fn GetGamepadID(gamepad: *mut Gamepad) -> JoystickID;
    /// SDL C binding `SDL_GetGamepadName`.
    #[link_name = "SDL_GetGamepadName"]
    pub fn GetGamepadName(gamepad: *mut Gamepad) -> *const c_char;
    /// SDL C binding `SDL_GetGamepadPath`.
    #[link_name = "SDL_GetGamepadPath"]
    pub fn GetGamepadPath(gamepad: *mut Gamepad) -> *const c_char;
    /// SDL C binding `SDL_GetGamepadType`.
    #[link_name = "SDL_GetGamepadType"]
    pub fn GetGamepadType(gamepad: *mut Gamepad) -> GamepadType;
    /// SDL C binding `SDL_GetRealGamepadType`.
    #[link_name = "SDL_GetRealGamepadType"]
    pub fn GetRealGamepadType(gamepad: *mut Gamepad) -> GamepadType;
    /// SDL C binding `SDL_GetGamepadPlayerIndex`.
    #[link_name = "SDL_GetGamepadPlayerIndex"]
    pub fn GetGamepadPlayerIndex(gamepad: *mut Gamepad) -> c_int;
    /// SDL C binding `SDL_SetGamepadPlayerIndex`.
    #[link_name = "SDL_SetGamepadPlayerIndex"]
    pub fn SetGamepadPlayerIndex(gamepad: *mut Gamepad, player_index: c_int) -> bool;
    /// SDL C binding `SDL_GetGamepadVendor`.
    #[link_name = "SDL_GetGamepadVendor"]
    pub fn GetGamepadVendor(gamepad: *mut Gamepad) -> u16;
    /// SDL C binding `SDL_GetGamepadProduct`.
    #[link_name = "SDL_GetGamepadProduct"]
    pub fn GetGamepadProduct(gamepad: *mut Gamepad) -> u16;
    /// SDL C binding `SDL_GetGamepadProductVersion`.
    #[link_name = "SDL_GetGamepadProductVersion"]
    pub fn GetGamepadProductVersion(gamepad: *mut Gamepad) -> u16;
    /// SDL C binding `SDL_GetGamepadFirmwareVersion`.
    #[link_name = "SDL_GetGamepadFirmwareVersion"]
    pub fn GetGamepadFirmwareVersion(gamepad: *mut Gamepad) -> u16;
    /// SDL C binding `SDL_GetGamepadSerial`.
    #[link_name = "SDL_GetGamepadSerial"]
    pub fn GetGamepadSerial(gamepad: *mut Gamepad) -> *const c_char;
    /// SDL C binding `SDL_GetGamepadSteamHandle`.
    #[link_name = "SDL_GetGamepadSteamHandle"]
    pub fn GetGamepadSteamHandle(gamepad: *mut Gamepad) -> u64;
    /// SDL C binding `SDL_GetGamepadConnectionState`.
    #[link_name = "SDL_GetGamepadConnectionState"]
    pub fn GetGamepadConnectionState(gamepad: *mut Gamepad) -> JoystickConnectionState;
    /// SDL C binding `SDL_GetGamepadPowerInfo`.
    #[link_name = "SDL_GetGamepadPowerInfo"]
    pub fn GetGamepadPowerInfo(gamepad: *mut Gamepad, percent: *mut c_int) -> PowerState;
    /// SDL C binding `SDL_GamepadConnected`.
    #[link_name = "SDL_GamepadConnected"]
    pub fn GamepadConnected(gamepad: *mut Gamepad) -> bool;
    /// SDL C binding `SDL_GetGamepadJoystick`.
    #[link_name = "SDL_GetGamepadJoystick"]
    pub fn GetGamepadJoystick(gamepad: *mut Gamepad) -> *mut Joystick;
    /// SDL C binding `SDL_SetGamepadEventsEnabled`.
    #[link_name = "SDL_SetGamepadEventsEnabled"]
    pub fn SetGamepadEventsEnabled(enabled: bool);
    /// SDL C binding `SDL_GamepadEventsEnabled`.
    #[link_name = "SDL_GamepadEventsEnabled"]
    pub fn GamepadEventsEnabled() -> bool;
    /// SDL C binding `SDL_GetGamepadBindings`.
    #[link_name = "SDL_GetGamepadBindings"]
    pub fn GetGamepadBindings(gamepad: *mut Gamepad, count: *mut c_int)
        -> *mut *mut GamepadBinding;
    /// SDL C binding `SDL_UpdateGamepads`.
    #[link_name = "SDL_UpdateGamepads"]
    pub fn UpdateGamepads();
    /// SDL C binding `SDL_GetGamepadTypeFromString`.
    #[link_name = "SDL_GetGamepadTypeFromString"]
    pub fn GetGamepadTypeFromString(str: *const c_char) -> GamepadType;
    /// SDL C binding `SDL_GetGamepadStringForType`.
    #[link_name = "SDL_GetGamepadStringForType"]
    pub fn GetGamepadStringForType(r#type: GamepadType) -> *const c_char;
    /// SDL C binding `SDL_GetGamepadAxisFromString`.
    #[link_name = "SDL_GetGamepadAxisFromString"]
    pub fn GetGamepadAxisFromString(str: *const c_char) -> GamepadAxis;
    /// SDL C binding `SDL_GetGamepadStringForAxis`.
    #[link_name = "SDL_GetGamepadStringForAxis"]
    pub fn GetGamepadStringForAxis(axis: GamepadAxis) -> *const c_char;
    /// SDL C binding `SDL_GamepadHasAxis`.
    #[link_name = "SDL_GamepadHasAxis"]
    pub fn GamepadHasAxis(gamepad: *mut Gamepad, axis: GamepadAxis) -> bool;
    /// SDL C binding `SDL_GetGamepadAxis`.
    #[link_name = "SDL_GetGamepadAxis"]
    pub fn GetGamepadAxis(gamepad: *mut Gamepad, axis: GamepadAxis) -> i16;
    /// SDL C binding `SDL_GetGamepadButtonFromString`.
    #[link_name = "SDL_GetGamepadButtonFromString"]
    pub fn GetGamepadButtonFromString(str: *const c_char) -> GamepadButton;
    /// SDL C binding `SDL_GetGamepadStringForButton`.
    #[link_name = "SDL_GetGamepadStringForButton"]
    pub fn GetGamepadStringForButton(button: GamepadButton) -> *const c_char;
    /// SDL C binding `SDL_GamepadHasButton`.
    #[link_name = "SDL_GamepadHasButton"]
    pub fn GamepadHasButton(gamepad: *mut Gamepad, button: GamepadButton) -> bool;
    /// SDL C binding `SDL_GetGamepadButton`.
    #[link_name = "SDL_GetGamepadButton"]
    pub fn GetGamepadButton(gamepad: *mut Gamepad, button: GamepadButton) -> bool;
    /// SDL C binding `SDL_GetGamepadButtonLabelForType`.
    #[link_name = "SDL_GetGamepadButtonLabelForType"]
    pub fn GetGamepadButtonLabelForType(
        r#type: GamepadType,
        button: GamepadButton,
    ) -> GamepadButtonLabel;
    /// SDL C binding `SDL_GetGamepadButtonLabel`.
    #[link_name = "SDL_GetGamepadButtonLabel"]
    pub fn GetGamepadButtonLabel(
        gamepad: *mut Gamepad,
        button: GamepadButton,
    ) -> GamepadButtonLabel;
    /// SDL C binding `SDL_GetNumGamepadTouchpads`.
    #[link_name = "SDL_GetNumGamepadTouchpads"]
    pub fn GetNumGamepadTouchpads(gamepad: *mut Gamepad) -> c_int;
    /// SDL C binding `SDL_GetNumGamepadTouchpadFingers`.
    #[link_name = "SDL_GetNumGamepadTouchpadFingers"]
    pub fn GetNumGamepadTouchpadFingers(gamepad: *mut Gamepad, touchpad: c_int) -> c_int;
    /// SDL C binding `SDL_GetGamepadTouchpadFinger`.
    #[link_name = "SDL_GetGamepadTouchpadFinger"]
    pub fn GetGamepadTouchpadFinger(
        gamepad: *mut Gamepad,
        touchpad: c_int,
        finger: c_int,
        down: *mut bool,
        x: *mut f32,
        y: *mut f32,
        pressure: *mut f32,
    ) -> bool;
    /// SDL C binding `SDL_GamepadHasSensor`.
    #[link_name = "SDL_GamepadHasSensor"]
    pub fn GamepadHasSensor(gamepad: *mut Gamepad, r#type: SensorType) -> bool;
    /// SDL C binding `SDL_SetGamepadSensorEnabled`.
    #[link_name = "SDL_SetGamepadSensorEnabled"]
    pub fn SetGamepadSensorEnabled(
        gamepad: *mut Gamepad,
        r#type: SensorType,
        enabled: bool,
    ) -> bool;
    /// SDL C binding `SDL_GamepadSensorEnabled`.
    #[link_name = "SDL_GamepadSensorEnabled"]
    pub fn GamepadSensorEnabled(gamepad: *mut Gamepad, r#type: SensorType) -> bool;
    /// SDL C binding `SDL_GetGamepadSensorDataRate`.
    #[link_name = "SDL_GetGamepadSensorDataRate"]
    pub fn GetGamepadSensorDataRate(gamepad: *mut Gamepad, r#type: SensorType) -> f32;
    /// SDL C binding `SDL_GetGamepadSensorData`.
    #[link_name = "SDL_GetGamepadSensorData"]
    pub fn GetGamepadSensorData(
        gamepad: *mut Gamepad,
        r#type: SensorType,
        data: *mut f32,
        num_values: c_int,
    ) -> bool;
    /// SDL C binding `SDL_RumbleGamepad`.
    #[link_name = "SDL_RumbleGamepad"]
    pub fn RumbleGamepad(
        gamepad: *mut Gamepad,
        low_frequency_rumble: u16,
        high_frequency_rumble: u16,
        duration_ms: u32,
    ) -> bool;
    /// SDL C binding `SDL_RumbleGamepadTriggers`.
    #[link_name = "SDL_RumbleGamepadTriggers"]
    pub fn RumbleGamepadTriggers(
        gamepad: *mut Gamepad,
        left_rumble: u16,
        right_rumble: u16,
        duration_ms: u32,
    ) -> bool;
    /// SDL C binding `SDL_SetGamepadLED`.
    #[link_name = "SDL_SetGamepadLED"]
    pub fn SetGamepadLED(gamepad: *mut Gamepad, red: u8, green: u8, blue: u8) -> bool;
    /// SDL C binding `SDL_SendGamepadEffect`.
    #[link_name = "SDL_SendGamepadEffect"]
    pub fn SendGamepadEffect(gamepad: *mut Gamepad, data: *mut c_void, size: c_int) -> bool;
    /// SDL C binding `SDL_CloseGamepad`.
    #[link_name = "SDL_CloseGamepad"]
    pub fn CloseGamepad(gamepad: *mut Gamepad);
    /// SDL C binding `SDL_GetGamepadAppleSFSymbolsNameForButton`.
    #[link_name = "SDL_GetGamepadAppleSFSymbolsNameForButton"]
    pub fn GetGamepadAppleSFSymbolsNameForButton(
        gamepad: *mut Gamepad,
        button: GamepadButton,
    ) -> *const c_char;
    /// SDL C binding `SDL_GetGamepadAppleSFSymbolsNameForAxis`.
    #[link_name = "SDL_GetGamepadAppleSFSymbolsNameForAxis"]
    pub fn GetGamepadAppleSFSymbolsNameForAxis(
        gamepad: *mut Gamepad,
        axis: GamepadAxis,
    ) -> *const c_char;
}
