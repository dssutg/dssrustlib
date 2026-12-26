use crate::*;

/// SDL constant `AUDIO_MASK_BITSIZE`.
pub const AUDIO_MASK_BITSIZE: u16 = 255;

/// SDL constant `AUDIO_MASK_FLOAT`.
pub const AUDIO_MASK_FLOAT: u16 = 256;

/// SDL constant `AUDIO_MASK_BIG_ENDIAN`.
pub const AUDIO_MASK_BIG_ENDIAN: u16 = 4096;

/// SDL constant `AUDIO_MASK_SIGNED`.
pub const AUDIO_MASK_SIGNED: u16 = 32768;

/// SDL enum `AudioFormat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum AudioFormat {
    /// Unspecified audio format
    UNKNOWN = 0,
    /// Unsigned 8-bit samples
    U8 = 8,
    /// DEFINE_AUDIO_FORMAT(0, 0, 0, 8),
    /// Signed 8-bit samples
    S8 = 32776,
    /// DEFINE_AUDIO_FORMAT(1, 0, 0, 8),
    /// Signed 16-bit samples
    S16LE = 32784,
    /// DEFINE_AUDIO_FORMAT(1, 0, 0, 16),
    /// As above, but big-endian byte order
    S16BE = 36880,
    /// DEFINE_AUDIO_FORMAT(1, 1, 0, 16),
    /// 32-bit integer samples
    S32LE = 32800,
    /// DEFINE_AUDIO_FORMAT(1, 0, 0, 32),
    /// As above, but big-endian byte order
    S32BE = 36896,
    /// DEFINE_AUDIO_FORMAT(1, 1, 0, 32),
    /// 32-bit floating point samples
    F32LE = 33056,
    /// DEFINE_AUDIO_FORMAT(1, 0, 1, 32),
    /// As above, but big-endian byte order
    F32BE = 37152,
}
impl AudioFormat {
    /// DEFINE_AUDIO_FORMAT(1, 1, 1, 32),
    /// These represent the current system's byteorder.
    #[cfg(target_endian = "little")]
    pub const S16: Self = Self::S16LE;
    /// DEFINE_AUDIO_FORMAT(1, 1, 1, 32),
    /// These represent the current system's byteorder.
    #[cfg(target_endian = "big")]
    pub const S16: Self = Self::S16BE;
    /// Enumerator `S32`.
    #[cfg(target_endian = "little")]
    pub const S32: Self = Self::S32LE;
    /// Enumerator `S32`.
    #[cfg(target_endian = "big")]
    pub const S32: Self = Self::S32BE;
    /// Enumerator `F32`.
    #[cfg(target_endian = "little")]
    pub const F32: Self = Self::F32LE;
    /// Enumerator `F32`.
    #[cfg(target_endian = "big")]
    pub const F32: Self = Self::F32BE;
}

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct AudioDeviceID(pub u32);

/// SDL constant `AUDIO_DEVICE_DEFAULT_PLAYBACK`.
pub const AUDIO_DEVICE_DEFAULT_PLAYBACK: AudioDeviceID = AudioDeviceID(4294967295);

/// SDL constant `AUDIO_DEVICE_DEFAULT_RECORDING`.
pub const AUDIO_DEVICE_DEFAULT_RECORDING: AudioDeviceID = AudioDeviceID(4294967294);

/// SDL struct `AudioSpec`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AudioSpec {
    /// Audio data format
    pub format: AudioFormat,
    /// Number of channels: 1 mono, 2 stereo, etc
    pub channels: c_int,
    /// sample rate: sample frames per second
    pub freq: c_int,
}

/// SDL struct `AudioStream`.
#[repr(C)]
pub struct AudioStream {
    _private: [u8; 0],
}

/// Callback type `AudioStreamCallback`.
pub type AudioStreamCallback = Option<
    unsafe extern "C" fn(
        userdata: *mut c_void,
        stream: *mut AudioStream,
        additional_amount: c_int,
        total_amount: c_int,
    ),
>;

/// Callback type `AudioStreamDataCompleteCallback`.
pub type AudioStreamDataCompleteCallback =
    Option<unsafe extern "C" fn(userdata: *mut c_void, buf: *mut c_void, buflen: c_int)>;

/// Callback type `AudioPostmixCallback`.
pub type AudioPostmixCallback = Option<
    unsafe extern "C" fn(
        userdata: *mut c_void,
        spec: *mut AudioSpec,
        buffer: *mut f32,
        buflen: c_int,
    ),
>;

/// SDL constant `AUDIOSTREAM_AUTO_CLEANUP_BOOLEAN`.
pub const AUDIOSTREAM_AUTO_CLEANUP_BOOLEAN: &str = "SDL.audiostream.auto_cleanup";

/// Packs an SDL audio format descriptor (`DEFINE_AUDIO_FORMAT`).
pub fn DEFINE_AUDIO_FORMAT(signed: u16, bigendian: u16, flt: u16, size: u16) -> u16 {
    return (signed << 15) | (bigendian << 12) | (flt << 8) | (size & AUDIO_MASK_BITSIZE);
}
/// Returns the sample size of an audio format in bits.
pub fn AUDIO_BITSIZE(x: AudioFormat) -> u16 {
    return (x as u16) & AUDIO_MASK_BITSIZE;
}
/// Returns the sample size of an audio format in bytes.
pub fn AUDIO_BYTESIZE(x: AudioFormat) -> u16 {
    return AUDIO_BITSIZE(x) / 8;
}
/// Returns true if the audio format uses floating-point samples.
pub fn AUDIO_ISFLOAT(x: AudioFormat) -> bool {
    return ((x as u16) & AUDIO_MASK_FLOAT) != 0;
}
/// Returns true if the audio format is big-endian.
pub fn AUDIO_ISBIGENDIAN(x: AudioFormat) -> bool {
    return ((x as u16) & AUDIO_MASK_BIG_ENDIAN) != 0;
}
/// Returns true if the audio format is little-endian.
pub fn AUDIO_ISLITTLEENDIAN(x: AudioFormat) -> bool {
    return !AUDIO_ISBIGENDIAN(x);
}
/// Returns true if the audio format uses signed samples.
pub fn AUDIO_ISSIGNED(x: AudioFormat) -> bool {
    return ((x as u16) & AUDIO_MASK_SIGNED) != 0;
}
/// Returns true if the audio format uses integer samples.
pub fn AUDIO_ISINT(x: AudioFormat) -> bool {
    return !AUDIO_ISFLOAT(x);
}
/// Returns true if the audio format uses unsigned samples.
pub fn AUDIO_ISUNSIGNED(x: AudioFormat) -> bool {
    return !AUDIO_ISSIGNED(x);
}
/// Returns the size of one audio frame in bytes for `x`.
pub fn AUDIO_FRAMESIZE(x: AudioSpec) -> c_int {
    return (AUDIO_BYTESIZE(x.format) as c_int) * x.channels;
}

unsafe extern "C" {
    /// SDL C binding `SDL_GetNumAudioDrivers`.
    #[link_name = "SDL_GetNumAudioDrivers"]
    pub fn GetNumAudioDrivers() -> c_int;
    /// SDL C binding `SDL_GetAudioDriver`.
    #[link_name = "SDL_GetAudioDriver"]
    pub fn GetAudioDriver(index: c_int) -> *const c_char;
    /// SDL C binding `SDL_GetCurrentAudioDriver`.
    #[link_name = "SDL_GetCurrentAudioDriver"]
    pub fn GetCurrentAudioDriver() -> *const c_char;
    /// SDL C binding `SDL_GetAudioPlaybackDevices`.
    #[link_name = "SDL_GetAudioPlaybackDevices"]
    pub fn GetAudioPlaybackDevices(count: *mut c_int) -> *mut AudioDeviceID;
    /// SDL C binding `SDL_GetAudioRecordingDevices`.
    #[link_name = "SDL_GetAudioRecordingDevices"]
    pub fn GetAudioRecordingDevices(count: *mut c_int) -> *mut AudioDeviceID;
    /// SDL C binding `SDL_GetAudioDeviceName`.
    #[link_name = "SDL_GetAudioDeviceName"]
    pub fn GetAudioDeviceName(devid: AudioDeviceID) -> *const c_char;
    /// SDL C binding `SDL_GetAudioDeviceFormat`.
    #[link_name = "SDL_GetAudioDeviceFormat"]
    pub fn GetAudioDeviceFormat(
        devid: AudioDeviceID,
        spec: *mut AudioSpec,
        sample_frames: *mut c_int,
    ) -> bool;
    /// SDL C binding `SDL_GetAudioDeviceChannelMap`.
    #[link_name = "SDL_GetAudioDeviceChannelMap"]
    pub fn GetAudioDeviceChannelMap(devid: AudioDeviceID, count: *mut c_int) -> *mut c_int;
    /// SDL C binding `SDL_OpenAudioDevice`.
    #[link_name = "SDL_OpenAudioDevice"]
    pub fn OpenAudioDevice(devid: AudioDeviceID, spec: *mut AudioSpec) -> AudioDeviceID;
    /// SDL C binding `SDL_IsAudioDevicePhysical`.
    #[link_name = "SDL_IsAudioDevicePhysical"]
    pub fn IsAudioDevicePhysical(devid: AudioDeviceID) -> bool;
    /// SDL C binding `SDL_IsAudioDevicePlayback`.
    #[link_name = "SDL_IsAudioDevicePlayback"]
    pub fn IsAudioDevicePlayback(devid: AudioDeviceID) -> bool;
    /// SDL C binding `SDL_PauseAudioDevice`.
    #[link_name = "SDL_PauseAudioDevice"]
    pub fn PauseAudioDevice(devid: AudioDeviceID) -> bool;
    /// SDL C binding `SDL_ResumeAudioDevice`.
    #[link_name = "SDL_ResumeAudioDevice"]
    pub fn ResumeAudioDevice(devid: AudioDeviceID) -> bool;
    /// SDL C binding `SDL_AudioDevicePaused`.
    #[link_name = "SDL_AudioDevicePaused"]
    pub fn AudioDevicePaused(devid: AudioDeviceID) -> bool;
    /// SDL C binding `SDL_GetAudioDeviceGain`.
    #[link_name = "SDL_GetAudioDeviceGain"]
    pub fn GetAudioDeviceGain(devid: AudioDeviceID) -> f32;
    /// SDL C binding `SDL_SetAudioDeviceGain`.
    #[link_name = "SDL_SetAudioDeviceGain"]
    pub fn SetAudioDeviceGain(devid: AudioDeviceID, gain: f32) -> bool;
    /// SDL C binding `SDL_CloseAudioDevice`.
    #[link_name = "SDL_CloseAudioDevice"]
    pub fn CloseAudioDevice(devid: AudioDeviceID);
    /// SDL C binding `SDL_BindAudioStreams`.
    #[link_name = "SDL_BindAudioStreams"]
    pub fn BindAudioStreams(
        devid: AudioDeviceID,
        streams: *mut *mut AudioStream,
        num_streams: c_int,
    ) -> bool;
    /// SDL C binding `SDL_BindAudioStream`.
    #[link_name = "SDL_BindAudioStream"]
    pub fn BindAudioStream(devid: AudioDeviceID, stream: *mut AudioStream) -> bool;
    /// SDL C binding `SDL_UnbindAudioStreams`.
    #[link_name = "SDL_UnbindAudioStreams"]
    pub fn UnbindAudioStreams(streams: *mut *mut AudioStream, num_streams: c_int);
    /// SDL C binding `SDL_UnbindAudioStream`.
    #[link_name = "SDL_UnbindAudioStream"]
    pub fn UnbindAudioStream(stream: *mut AudioStream);
    /// SDL C binding `SDL_GetAudioStreamDevice`.
    #[link_name = "SDL_GetAudioStreamDevice"]
    pub fn GetAudioStreamDevice(stream: *mut AudioStream) -> AudioDeviceID;
    /// SDL C binding `SDL_CreateAudioStream`.
    #[link_name = "SDL_CreateAudioStream"]
    pub fn CreateAudioStream(
        src_spec: *mut AudioSpec,
        dst_spec: *mut AudioSpec,
    ) -> *mut AudioStream;
    /// SDL C binding `SDL_GetAudioStreamProperties`.
    #[link_name = "SDL_GetAudioStreamProperties"]
    pub fn GetAudioStreamProperties(stream: *mut AudioStream) -> PropertiesID;
    /// SDL C binding `SDL_GetAudioStreamFormat`.
    #[link_name = "SDL_GetAudioStreamFormat"]
    pub fn GetAudioStreamFormat(
        stream: *mut AudioStream,
        src_spec: *mut AudioSpec,
        dst_spec: *mut AudioSpec,
    ) -> bool;
    /// SDL C binding `SDL_SetAudioStreamFormat`.
    #[link_name = "SDL_SetAudioStreamFormat"]
    pub fn SetAudioStreamFormat(
        stream: *mut AudioStream,
        src_spec: *mut AudioSpec,
        dst_spec: *mut AudioSpec,
    ) -> bool;
    /// SDL C binding `SDL_GetAudioStreamFrequencyRatio`.
    #[link_name = "SDL_GetAudioStreamFrequencyRatio"]
    pub fn GetAudioStreamFrequencyRatio(stream: *mut AudioStream) -> f32;
    /// SDL C binding `SDL_SetAudioStreamFrequencyRatio`.
    #[link_name = "SDL_SetAudioStreamFrequencyRatio"]
    pub fn SetAudioStreamFrequencyRatio(stream: *mut AudioStream, ratio: f32) -> bool;
    /// SDL C binding `SDL_GetAudioStreamGain`.
    #[link_name = "SDL_GetAudioStreamGain"]
    pub fn GetAudioStreamGain(stream: *mut AudioStream) -> f32;
    /// SDL C binding `SDL_SetAudioStreamGain`.
    #[link_name = "SDL_SetAudioStreamGain"]
    pub fn SetAudioStreamGain(stream: *mut AudioStream, gain: f32) -> bool;
    /// SDL C binding `SDL_GetAudioStreamInputChannelMap`.
    #[link_name = "SDL_GetAudioStreamInputChannelMap"]
    pub fn GetAudioStreamInputChannelMap(stream: *mut AudioStream, count: *mut c_int)
        -> *mut c_int;
    /// SDL C binding `SDL_GetAudioStreamOutputChannelMap`.
    #[link_name = "SDL_GetAudioStreamOutputChannelMap"]
    pub fn GetAudioStreamOutputChannelMap(
        stream: *mut AudioStream,
        count: *mut c_int,
    ) -> *mut c_int;
    /// SDL C binding `SDL_SetAudioStreamInputChannelMap`.
    #[link_name = "SDL_SetAudioStreamInputChannelMap"]
    pub fn SetAudioStreamInputChannelMap(
        stream: *mut AudioStream,
        chmap: *mut c_int,
        count: c_int,
    ) -> bool;
    /// SDL C binding `SDL_SetAudioStreamOutputChannelMap`.
    #[link_name = "SDL_SetAudioStreamOutputChannelMap"]
    pub fn SetAudioStreamOutputChannelMap(
        stream: *mut AudioStream,
        chmap: *mut c_int,
        count: c_int,
    ) -> bool;
    /// SDL C binding `SDL_PutAudioStreamData`.
    #[link_name = "SDL_PutAudioStreamData"]
    pub fn PutAudioStreamData(stream: *mut AudioStream, buf: *mut c_void, len: c_int) -> bool;
    /// SDL C binding `SDL_PutAudioStreamDataNoCopy`.
    #[link_name = "SDL_PutAudioStreamDataNoCopy"]
    pub fn PutAudioStreamDataNoCopy(
        stream: *mut AudioStream,
        buf: *mut c_void,
        len: c_int,
        callback: AudioStreamDataCompleteCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_PutAudioStreamPlanarData`.
    #[link_name = "SDL_PutAudioStreamPlanarData"]
    pub fn PutAudioStreamPlanarData(
        stream: *mut AudioStream,
        channel_buffers: *mut *mut c_void,
        num_channels: c_int,
        num_samples: c_int,
    ) -> bool;
    /// SDL C binding `SDL_GetAudioStreamData`.
    #[link_name = "SDL_GetAudioStreamData"]
    pub fn GetAudioStreamData(stream: *mut AudioStream, buf: *mut c_void, len: c_int) -> c_int;
    /// SDL C binding `SDL_GetAudioStreamAvailable`.
    #[link_name = "SDL_GetAudioStreamAvailable"]
    pub fn GetAudioStreamAvailable(stream: *mut AudioStream) -> c_int;
    /// SDL C binding `SDL_GetAudioStreamQueued`.
    #[link_name = "SDL_GetAudioStreamQueued"]
    pub fn GetAudioStreamQueued(stream: *mut AudioStream) -> c_int;
    /// SDL C binding `SDL_FlushAudioStream`.
    #[link_name = "SDL_FlushAudioStream"]
    pub fn FlushAudioStream(stream: *mut AudioStream) -> bool;
    /// SDL C binding `SDL_ClearAudioStream`.
    #[link_name = "SDL_ClearAudioStream"]
    pub fn ClearAudioStream(stream: *mut AudioStream) -> bool;
    /// SDL C binding `SDL_PauseAudioStreamDevice`.
    #[link_name = "SDL_PauseAudioStreamDevice"]
    pub fn PauseAudioStreamDevice(stream: *mut AudioStream) -> bool;
    /// SDL C binding `SDL_ResumeAudioStreamDevice`.
    #[link_name = "SDL_ResumeAudioStreamDevice"]
    pub fn ResumeAudioStreamDevice(stream: *mut AudioStream) -> bool;
    /// SDL C binding `SDL_AudioStreamDevicePaused`.
    #[link_name = "SDL_AudioStreamDevicePaused"]
    pub fn AudioStreamDevicePaused(stream: *mut AudioStream) -> bool;
    /// SDL C binding `SDL_LockAudioStream`.
    #[link_name = "SDL_LockAudioStream"]
    pub fn LockAudioStream(stream: *mut AudioStream) -> bool;
    /// SDL C binding `SDL_UnlockAudioStream`.
    #[link_name = "SDL_UnlockAudioStream"]
    pub fn UnlockAudioStream(stream: *mut AudioStream) -> bool;
    /// SDL C binding `SDL_SetAudioStreamGetCallback`.
    #[link_name = "SDL_SetAudioStreamGetCallback"]
    pub fn SetAudioStreamGetCallback(
        stream: *mut AudioStream,
        callback: AudioStreamCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_SetAudioStreamPutCallback`.
    #[link_name = "SDL_SetAudioStreamPutCallback"]
    pub fn SetAudioStreamPutCallback(
        stream: *mut AudioStream,
        callback: AudioStreamCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_DestroyAudioStream`.
    #[link_name = "SDL_DestroyAudioStream"]
    pub fn DestroyAudioStream(stream: *mut AudioStream);
    /// SDL C binding `SDL_OpenAudioDeviceStream`.
    #[link_name = "SDL_OpenAudioDeviceStream"]
    pub fn OpenAudioDeviceStream(
        devid: AudioDeviceID,
        spec: *mut AudioSpec,
        callback: AudioStreamCallback,
        userdata: *mut c_void,
    ) -> *mut AudioStream;
    /// SDL C binding `SDL_SetAudioPostmixCallback`.
    #[link_name = "SDL_SetAudioPostmixCallback"]
    pub fn SetAudioPostmixCallback(
        devid: AudioDeviceID,
        callback: AudioPostmixCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_LoadWAV_IO`.
    #[link_name = "SDL_LoadWAV_IO"]
    pub fn LoadWAV_IO(
        src: *mut IOStream,
        closeio: bool,
        spec: *mut AudioSpec,
        audio_buf: *mut *mut u8,
        audio_len: *mut u32,
    ) -> bool;
    /// SDL C binding `SDL_LoadWAV`.
    #[link_name = "SDL_LoadWAV"]
    pub fn LoadWAV(
        path: *const c_char,
        spec: *mut AudioSpec,
        audio_buf: *mut *mut u8,
        audio_len: *mut u32,
    ) -> bool;
    /// SDL C binding `SDL_MixAudio`.
    #[link_name = "SDL_MixAudio"]
    pub fn MixAudio(dst: *mut u8, src: *mut u8, format: AudioFormat, len: u32, volume: f32)
        -> bool;
    /// SDL C binding `SDL_ConvertAudioSamples`.
    #[link_name = "SDL_ConvertAudioSamples"]
    pub fn ConvertAudioSamples(
        src_spec: *mut AudioSpec,
        src_data: *mut u8,
        src_len: c_int,
        dst_spec: *mut AudioSpec,
        dst_data: *mut *mut u8,
        dst_len: *mut c_int,
    ) -> bool;
    /// SDL C binding `SDL_GetAudioFormatName`.
    #[link_name = "SDL_GetAudioFormatName"]
    pub fn GetAudioFormatName(format: AudioFormat) -> *const c_char;
    /// SDL C binding `SDL_GetSilenceValueForFormat`.
    #[link_name = "SDL_GetSilenceValueForFormat"]
    pub fn GetSilenceValueForFormat(format: AudioFormat) -> c_int;
}
