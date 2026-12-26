use crate::*;

/// SDL struct `Haptic`.
#[repr(C)]
pub struct Haptic {
    _private: [u8; 0],
}

///
pub type HapticType = u16;

///
pub type HapticEffectId = c_int;

/// SDL constant `HAPTIC_CONSTANT`.
pub const HAPTIC_CONSTANT: u32 = 1;

/// SDL constant `HAPTIC_SINE`.
pub const HAPTIC_SINE: u32 = 2;

/// SDL constant `HAPTIC_SQUARE`.
pub const HAPTIC_SQUARE: u32 = 4;

/// SDL constant `HAPTIC_TRIANGLE`.
pub const HAPTIC_TRIANGLE: u32 = 8;

/// SDL constant `HAPTIC_SAWTOOTHUP`.
pub const HAPTIC_SAWTOOTHUP: u32 = 16;

/// SDL constant `HAPTIC_SAWTOOTHDOWN`.
pub const HAPTIC_SAWTOOTHDOWN: u32 = 32;

/// SDL constant `HAPTIC_RAMP`.
pub const HAPTIC_RAMP: u32 = 64;

/// SDL constant `HAPTIC_SPRING`.
pub const HAPTIC_SPRING: u32 = 128;

/// SDL constant `HAPTIC_DAMPER`.
pub const HAPTIC_DAMPER: u32 = 256;

/// SDL constant `HAPTIC_INERTIA`.
pub const HAPTIC_INERTIA: u32 = 512;

/// SDL constant `HAPTIC_FRICTION`.
pub const HAPTIC_FRICTION: u32 = 1024;

/// SDL constant `HAPTIC_LEFTRIGHT`.
pub const HAPTIC_LEFTRIGHT: u32 = 2048;

/// SDL constant `HAPTIC_RESERVED1`.
pub const HAPTIC_RESERVED1: u32 = 4096;

/// SDL constant `HAPTIC_RESERVED2`.
pub const HAPTIC_RESERVED2: u32 = 8192;

/// SDL constant `HAPTIC_RESERVED3`.
pub const HAPTIC_RESERVED3: u32 = 16384;

/// SDL constant `HAPTIC_CUSTOM`.
pub const HAPTIC_CUSTOM: u32 = 32768;

/// SDL constant `HAPTIC_GAIN`.
pub const HAPTIC_GAIN: u32 = 65536;

/// SDL constant `HAPTIC_AUTOCENTER`.
pub const HAPTIC_AUTOCENTER: u32 = 131072;

/// SDL constant `HAPTIC_STATUS`.
pub const HAPTIC_STATUS: u32 = 262144;

/// SDL constant `HAPTIC_PAUSE`.
pub const HAPTIC_PAUSE: u32 = 524288;

/// SDL enum `HapticDirectionType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum HapticDirectionType {
    /// Enumerator `POLAR`.
    POLAR = 0,
    /// Enumerator `CARTESIAN`.
    CARTESIAN = 1,
    /// Enumerator `SPHERICAL`.
    SPHERICAL = 2,
    /// Enumerator `STEERING_AXIS`.
    STEERING_AXIS = 3,
}

/// SDL constant `HAPTIC_INFINITY`.
pub const HAPTIC_INFINITY: u32 = 4294967295;

/// SDL struct `HapticDirection`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HapticDirection {
    /// The type of encoding.
    pub r#type: HapticDirectionType,
    /// The encoded direction.
    pub dir: [i32; 3],
}

/// SDL struct `HapticConstant`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HapticConstant {
    /// Header
    /// HAPTIC_CONSTANT
    pub r#type: HapticType,
    /// Direction of the effect.
    pub direction: HapticDirection,
    /// Replay
    /// Duration of the effect.
    pub length: u32,
    /// Delay before starting the effect.
    pub delay: u16,
    /// Trigger
    /// Button that triggers the effect.
    pub button: u16,
    /// How soon it can be triggered again after button.
    pub interval: u16,
    /// Constant
    /// Strength of the constant effect.
    pub level: i16,
    /// Envelope
    /// Duration of the attack.
    pub attack_length: u16,
    /// Level at the start of the attack.
    pub attack_level: u16,
    /// Duration of the fade.
    pub fade_length: u16,
    /// Level at the end of the fade.
    pub fade_level: u16,
}

/// SDL struct `HapticPeriodic`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HapticPeriodic {
    /// Header
    /// HAPTIC_SINE, HAPTIC_SQUARE HAPTIC_TRIANGLE, HAPTIC_SAWTOOTHUP or HAPTIC_SAWTOOTHDOWN
    pub r#type: HapticType,
    /// Direction of the effect.
    pub direction: HapticDirection,
    /// Replay
    /// Duration of the effect.
    pub length: u32,
    /// Delay before starting the effect.
    pub delay: u16,
    /// Trigger
    /// Button that triggers the effect.
    pub button: u16,
    /// How soon it can be triggered again after button.
    pub interval: u16,
    /// Periodic
    /// Period of the wave.
    pub period: u16,
    /// Peak value; if negative, equivalent to 180 degrees extra phase shift.
    pub magnitude: i16,
    /// Mean value of the wave.
    pub offset: i16,
    /// Positive phase shift given by hundredth of a degree.
    pub phase: u16,
    /// Envelope
    /// Duration of the attack.
    pub attack_length: u16,
    /// Level at the start of the attack.
    pub attack_level: u16,
    /// Duration of the fade.
    pub fade_length: u16,
    /// Level at the end of the fade.
    pub fade_level: u16,
}

/// SDL struct `HapticCondition`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HapticCondition {
    /// Header
    /// HAPTIC_SPRING, HAPTIC_DAMPER, HAPTIC_INERTIA or HAPTIC_FRICTION
    pub r#type: HapticType,
    /// Direction of the effect.
    pub direction: HapticDirection,
    /// Replay
    /// Duration of the effect.
    pub length: u32,
    /// Delay before starting the effect.
    pub delay: u16,
    /// Trigger
    /// Button that triggers the effect.
    pub button: u16,
    /// How soon it can be triggered again after button.
    pub interval: u16,
    /// Condition
    /// Level when joystick is to the positive side; max 0xFFFF.
    pub right_sat: [u16; 3],
    /// Level when joystick is to the negative side; max 0xFFFF.
    pub left_sat: [u16; 3],
    /// How fast to increase the force towards the positive side.
    pub right_coeff: [i16; 3],
    /// How fast to increase the force towards the negative side.
    pub left_coeff: [i16; 3],
    /// Size of the dead zone; max 0xFFFF: whole axis-range when 0-centered.
    pub deadband: [u16; 3],
    /// Position of the dead zone.
    pub center: [i16; 3],
}

/// SDL struct `HapticRamp`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HapticRamp {
    /// Header
    /// HAPTIC_RAMP
    pub r#type: HapticType,
    /// Direction of the effect.
    pub direction: HapticDirection,
    /// Replay
    /// Duration of the effect.
    pub length: u32,
    /// Delay before starting the effect.
    pub delay: u16,
    /// Trigger
    /// Button that triggers the effect.
    pub button: u16,
    /// How soon it can be triggered again after button.
    pub interval: u16,
    /// Ramp
    /// Beginning strength level.
    pub start: i16,
    /// Ending strength level.
    pub end: i16,
    /// Envelope
    /// Duration of the attack.
    pub attack_length: u16,
    /// Level at the start of the attack.
    pub attack_level: u16,
    /// Duration of the fade.
    pub fade_length: u16,
    /// Level at the end of the fade.
    pub fade_level: u16,
}

/// SDL struct `HapticLeftRight`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HapticLeftRight {
    /// Header
    /// HAPTIC_LEFTRIGHT
    pub r#type: HapticType,
    /// Replay
    /// Duration of the effect in milliseconds.
    pub length: u32,
    /// Rumble
    /// Control of the large controller motor.
    pub large_magnitude: u16,
    /// Control of the small controller motor.
    pub small_magnitude: u16,
}

/// SDL struct `HapticCustom`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HapticCustom {
    /// Header
    /// HAPTIC_CUSTOM
    pub r#type: HapticType,
    /// Direction of the effect.
    pub direction: HapticDirection,
    /// Replay
    /// Duration of the effect.
    pub length: u32,
    /// Delay before starting the effect.
    pub delay: u16,
    /// Trigger
    /// Button that triggers the effect.
    pub button: u16,
    /// How soon it can be triggered again after button.
    pub interval: u16,
    /// Custom
    /// Axes to use, minimum of one.
    pub channels: u8,
    /// Sample periods.
    pub period: u16,
    /// Amount of samples.
    pub samples: u16,
    /// Should contain channels*samples items.
    pub data: *mut u16,
    /// Envelope
    /// Duration of the attack.
    pub attack_length: u16,
    /// Level at the start of the attack.
    pub attack_level: u16,
    /// Duration of the fade.
    pub fade_length: u16,
    /// Level at the end of the fade.
    pub fade_level: u16,
}

/// SDL union `HapticEffect`.
#[repr(C)]
#[derive(Clone, Copy)]
pub union HapticEffect {
    /// Common for all force feedback effects
    /// Effect type.
    pub r#type: HapticType,
    /// Constant effect.
    pub constant: HapticConstant,
    /// Periodic effect.
    pub periodic: HapticPeriodic,
    /// Condition effect.
    pub condition: HapticCondition,
    /// Ramp effect.
    pub ramp: HapticRamp,
    /// Left/Right effect.
    pub leftright: HapticLeftRight,
    /// Custom effect.
    pub custom: HapticCustom,
}

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct HapticID(pub u32);

unsafe extern "C" {
    /// SDL C binding `SDL_GetHaptics`.
    #[link_name = "SDL_GetHaptics"]
    pub fn GetHaptics(count: *mut c_int) -> *mut HapticID;
    /// SDL C binding `SDL_GetHapticNameForID`.
    #[link_name = "SDL_GetHapticNameForID"]
    pub fn GetHapticNameForID(instance_id: HapticID) -> *const c_char;
    /// SDL C binding `SDL_OpenHaptic`.
    #[link_name = "SDL_OpenHaptic"]
    pub fn OpenHaptic(instance_id: HapticID) -> *mut Haptic;
    /// SDL C binding `SDL_GetHapticFromID`.
    #[link_name = "SDL_GetHapticFromID"]
    pub fn GetHapticFromID(instance_id: HapticID) -> *mut Haptic;
    /// SDL C binding `SDL_GetHapticID`.
    #[link_name = "SDL_GetHapticID"]
    pub fn GetHapticID(haptic: *mut Haptic) -> HapticID;
    /// SDL C binding `SDL_GetHapticName`.
    #[link_name = "SDL_GetHapticName"]
    pub fn GetHapticName(haptic: *mut Haptic) -> *const c_char;
    /// SDL C binding `SDL_IsMouseHaptic`.
    #[link_name = "SDL_IsMouseHaptic"]
    pub fn IsMouseHaptic() -> bool;
    /// SDL C binding `SDL_OpenHapticFromMouse`.
    #[link_name = "SDL_OpenHapticFromMouse"]
    pub fn OpenHapticFromMouse() -> *mut Haptic;
    /// SDL C binding `SDL_IsJoystickHaptic`.
    #[link_name = "SDL_IsJoystickHaptic"]
    pub fn IsJoystickHaptic(joystick: *mut Joystick) -> bool;
    /// SDL C binding `SDL_OpenHapticFromJoystick`.
    #[link_name = "SDL_OpenHapticFromJoystick"]
    pub fn OpenHapticFromJoystick(joystick: *mut Joystick) -> *mut Haptic;
    /// SDL C binding `SDL_CloseHaptic`.
    #[link_name = "SDL_CloseHaptic"]
    pub fn CloseHaptic(haptic: *mut Haptic);
    /// SDL C binding `SDL_GetMaxHapticEffects`.
    #[link_name = "SDL_GetMaxHapticEffects"]
    pub fn GetMaxHapticEffects(haptic: *mut Haptic) -> c_int;
    /// SDL C binding `SDL_GetMaxHapticEffectsPlaying`.
    #[link_name = "SDL_GetMaxHapticEffectsPlaying"]
    pub fn GetMaxHapticEffectsPlaying(haptic: *mut Haptic) -> c_int;
    /// SDL C binding `SDL_GetHapticFeatures`.
    #[link_name = "SDL_GetHapticFeatures"]
    pub fn GetHapticFeatures(haptic: *mut Haptic) -> u32;
    /// SDL C binding `SDL_GetNumHapticAxes`.
    #[link_name = "SDL_GetNumHapticAxes"]
    pub fn GetNumHapticAxes(haptic: *mut Haptic) -> c_int;
    /// SDL C binding `SDL_HapticEffectSupported`.
    #[link_name = "SDL_HapticEffectSupported"]
    pub fn HapticEffectSupported(haptic: *mut Haptic, effect: *mut HapticEffect) -> bool;
    /// SDL C binding `SDL_CreateHapticEffect`.
    #[link_name = "SDL_CreateHapticEffect"]
    pub fn CreateHapticEffect(haptic: *mut Haptic, effect: *mut HapticEffect) -> HapticEffectId;
    /// SDL C binding `SDL_UpdateHapticEffect`.
    #[link_name = "SDL_UpdateHapticEffect"]
    pub fn UpdateHapticEffect(
        haptic: *mut Haptic,
        effect: HapticEffectId,
        data: *mut HapticEffect,
    ) -> bool;
    /// SDL C binding `SDL_RunHapticEffect`.
    #[link_name = "SDL_RunHapticEffect"]
    pub fn RunHapticEffect(haptic: *mut Haptic, effect: HapticEffectId, iterations: u32) -> bool;
    /// SDL C binding `SDL_StopHapticEffect`.
    #[link_name = "SDL_StopHapticEffect"]
    pub fn StopHapticEffect(haptic: *mut Haptic, effect: HapticEffectId) -> bool;
    /// SDL C binding `SDL_DestroyHapticEffect`.
    #[link_name = "SDL_DestroyHapticEffect"]
    pub fn DestroyHapticEffect(haptic: *mut Haptic, effect: HapticEffectId);
    /// SDL C binding `SDL_GetHapticEffectStatus`.
    #[link_name = "SDL_GetHapticEffectStatus"]
    pub fn GetHapticEffectStatus(haptic: *mut Haptic, effect: HapticEffectId) -> bool;
    /// SDL C binding `SDL_SetHapticGain`.
    #[link_name = "SDL_SetHapticGain"]
    pub fn SetHapticGain(haptic: *mut Haptic, gain: c_int) -> bool;
    /// SDL C binding `SDL_SetHapticAutocenter`.
    #[link_name = "SDL_SetHapticAutocenter"]
    pub fn SetHapticAutocenter(haptic: *mut Haptic, autocenter: c_int) -> bool;
    /// SDL C binding `SDL_PauseHaptic`.
    #[link_name = "SDL_PauseHaptic"]
    pub fn PauseHaptic(haptic: *mut Haptic) -> bool;
    /// SDL C binding `SDL_ResumeHaptic`.
    #[link_name = "SDL_ResumeHaptic"]
    pub fn ResumeHaptic(haptic: *mut Haptic) -> bool;
    /// SDL C binding `SDL_StopHapticEffects`.
    #[link_name = "SDL_StopHapticEffects"]
    pub fn StopHapticEffects(haptic: *mut Haptic) -> bool;
    /// SDL C binding `SDL_HapticRumbleSupported`.
    #[link_name = "SDL_HapticRumbleSupported"]
    pub fn HapticRumbleSupported(haptic: *mut Haptic) -> bool;
    /// SDL C binding `SDL_InitHapticRumble`.
    #[link_name = "SDL_InitHapticRumble"]
    pub fn InitHapticRumble(haptic: *mut Haptic) -> bool;
    /// SDL C binding `SDL_PlayHapticRumble`.
    #[link_name = "SDL_PlayHapticRumble"]
    pub fn PlayHapticRumble(haptic: *mut Haptic, strength: f32, length: u32) -> bool;
    /// SDL C binding `SDL_StopHapticRumble`.
    #[link_name = "SDL_StopHapticRumble"]
    pub fn StopHapticRumble(haptic: *mut Haptic) -> bool;
}
