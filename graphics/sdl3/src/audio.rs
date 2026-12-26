#![allow(missing_docs)]
//! Safe audio types.

use crate::error::{get_error, Error};
use crate::AudioSubsystem;
use std::ffi::CStr;
use std::fmt;

/// Audio sample format.
#[repr(u32)]
#[derive(Copy, Clone, Eq, PartialEq, Debug, Hash)]
pub enum AudioFormat {
    UNKNOWN = 0,
    U8 = 8,
    S8 = 32776,
    S16LE = 32784,
    S16BE = 36880,
    S32LE = 32800,
    S32BE = 36896,
    F32LE = 33056,
    F32BE = 37152,
}

impl AudioFormat {
    /// Converts a raw SDL audio format.
    pub fn from_ll(raw: crate::sdl3_audio::AudioFormat) -> Option<AudioFormat> {
        return match raw {
            crate::sdl3_audio::AudioFormat::UNKNOWN => Some(AudioFormat::UNKNOWN),
            crate::sdl3_audio::AudioFormat::U8 => Some(AudioFormat::U8),
            crate::sdl3_audio::AudioFormat::S8 => Some(AudioFormat::S8),
            crate::sdl3_audio::AudioFormat::S16LE => Some(AudioFormat::S16LE),
            crate::sdl3_audio::AudioFormat::S16BE => Some(AudioFormat::S16BE),
            crate::sdl3_audio::AudioFormat::S32LE => Some(AudioFormat::S32LE),
            crate::sdl3_audio::AudioFormat::S32BE => Some(AudioFormat::S32BE),
            crate::sdl3_audio::AudioFormat::F32LE => Some(AudioFormat::F32LE),
            crate::sdl3_audio::AudioFormat::F32BE => Some(AudioFormat::F32BE),
        };
    }

    /// Returns the raw SDL audio format.
    pub fn to_ll(self) -> crate::sdl3_audio::AudioFormat {
        return match self {
            AudioFormat::UNKNOWN => crate::sdl3_audio::AudioFormat::UNKNOWN,
            AudioFormat::U8 => crate::sdl3_audio::AudioFormat::U8,
            AudioFormat::S8 => crate::sdl3_audio::AudioFormat::S8,
            AudioFormat::S16LE => crate::sdl3_audio::AudioFormat::S16LE,
            AudioFormat::S16BE => crate::sdl3_audio::AudioFormat::S16BE,
            AudioFormat::S32LE => crate::sdl3_audio::AudioFormat::S32LE,
            AudioFormat::S32BE => crate::sdl3_audio::AudioFormat::S32BE,
            AudioFormat::F32LE => crate::sdl3_audio::AudioFormat::F32LE,
            AudioFormat::F32BE => crate::sdl3_audio::AudioFormat::F32BE,
        };
    }

    /// Signed 16-bit native-endian format.
    #[cfg(target_endian = "little")]
    pub const fn s16_sys() -> AudioFormat {
        return AudioFormat::S16LE;
    }

    /// Signed 16-bit native-endian format.
    #[cfg(target_endian = "big")]
    pub const fn s16_sys() -> AudioFormat {
        return AudioFormat::S16BE;
    }

    /// Signed 32-bit native-endian format.
    #[cfg(target_endian = "little")]
    pub const fn s32_sys() -> AudioFormat {
        return AudioFormat::S32LE;
    }

    /// Signed 32-bit native-endian format.
    #[cfg(target_endian = "big")]
    pub const fn s32_sys() -> AudioFormat {
        return AudioFormat::S32BE;
    }

    /// 32-bit float native-endian format.
    #[cfg(target_endian = "little")]
    pub const fn f32_sys() -> AudioFormat {
        return AudioFormat::F32LE;
    }

    /// 32-bit float native-endian format.
    #[cfg(target_endian = "big")]
    pub const fn f32_sys() -> AudioFormat {
        return AudioFormat::F32BE;
    }
}

impl From<AudioFormat> for crate::sdl3_audio::AudioFormat {
    fn from(value: AudioFormat) -> crate::sdl3_audio::AudioFormat {
        return value.to_ll();
    }
}

impl From<crate::sdl3_audio::AudioFormat> for AudioFormat {
    fn from(value: crate::sdl3_audio::AudioFormat) -> AudioFormat {
        return match AudioFormat::from_ll(value) {
            Some(format) => format,
            None => AudioFormat::UNKNOWN,
        };
    }
}

/// Desired audio device format. `None` fields request device defaults.
#[derive(Clone, Debug, Default)]
pub struct AudioSpec {
    pub freq: Option<i32>,
    pub channels: Option<i32>,
    pub format: Option<AudioFormat>,
}

impl AudioSpec {
    /// Creates a new audio spec.
    pub fn new(freq: Option<i32>, channels: Option<i32>, format: Option<AudioFormat>) -> AudioSpec {
        return AudioSpec {
            freq,
            channels,
            format,
        };
    }

    fn convert_to_ll(spec: &AudioSpec) -> crate::sdl3_audio::AudioSpec {
        let freq = match spec.freq {
            Some(value) => value,
            None => 0,
        };
        let channels = match spec.channels {
            Some(value) => value,
            None => 0,
        };
        let format = match spec.format {
            Some(value) => value.to_ll(),
            None => crate::sdl3_audio::AudioFormat::UNKNOWN,
        };
        return crate::sdl3_audio::AudioSpec {
            format,
            channels,
            freq,
        };
    }
}

impl From<AudioSpec> for crate::sdl3_audio::AudioSpec {
    fn from(value: AudioSpec) -> crate::sdl3_audio::AudioSpec {
        return AudioSpec::convert_to_ll(&value);
    }
}

impl From<&AudioSpec> for crate::sdl3_audio::AudioSpec {
    fn from(value: &AudioSpec) -> crate::sdl3_audio::AudioSpec {
        return AudioSpec::convert_to_ll(value);
    }
}

impl From<&crate::sdl3_audio::AudioSpec> for AudioSpec {
    fn from(value: &crate::sdl3_audio::AudioSpec) -> AudioSpec {
        let freq = if value.freq != 0 {
            Some(value.freq)
        } else {
            None
        };
        let channels = if value.channels != 0 {
            Some(value.channels)
        } else {
            None
        };
        let format = if value.format == crate::sdl3_audio::AudioFormat::UNKNOWN {
            None
        } else {
            AudioFormat::from_ll(value.format)
        };
        return AudioSpec {
            freq,
            channels,
            format,
        };
    }
}

/// A safe audio device identifier.
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum AudioDeviceID {
    Device(crate::sdl3_audio::AudioDeviceID),
}

impl fmt::Debug for AudioDeviceID {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return f.debug_tuple("AudioDeviceID").field(&self.id().0).finish();
    }
}

impl AudioDeviceID {
    /// Returns the raw device identifier.
    pub fn id(&self) -> crate::sdl3_audio::AudioDeviceID {
        return match self {
            AudioDeviceID::Device(id) => *id,
        };
    }

    /// Returns the audio device name.
    #[doc(alias = "SDL_GetAudioDeviceName")]
    pub fn name(&self) -> Result<String, Error> {
        let ptr = unsafe { crate::sdl3_audio::GetAudioDeviceName(self.id()) };
        if ptr.is_null() {
            return Err(get_error());
        }
        let cstr = unsafe { CStr::from_ptr(ptr) };
        return Ok(cstr.to_string_lossy().into_owned());
    }
}

/// An open audio device.
#[derive(Clone)]
pub struct AudioDevice {
    device_id: AudioDeviceID,
    audio_subsystem: AudioSubsystem,
}

impl PartialEq for AudioDevice {
    fn eq(&self, other: &AudioDevice) -> bool {
        return self.device_id == other.device_id;
    }
}

impl Eq for AudioDevice {}

impl fmt::Debug for AudioDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return f
            .debug_struct("AudioDevice")
            .field("device_id", &self.device_id)
            .finish();
    }
}

impl Drop for AudioDevice {
    fn drop(&mut self) {
        unsafe {
            crate::sdl3_audio::CloseAudioDevice(self.device_id.id());
        }
        return;
    }
}

impl AudioDevice {
    /// Creates a device wrapper.
    pub fn new(device_id: AudioDeviceID, audio_subsystem: AudioSubsystem) -> AudioDevice {
        return AudioDevice {
            device_id,
            audio_subsystem,
        };
    }

    /// Returns the device identifier.
    pub fn id(&self) -> AudioDeviceID {
        return self.device_id;
    }

    /// Returns the device name.
    #[doc(alias = "SDL_GetAudioDeviceName")]
    pub fn name(&self) -> Result<String, Error> {
        return self.device_id.name();
    }

    /// Queries the current audio format.
    #[doc(alias = "SDL_GetAudioDeviceFormat")]
    pub fn format(&self) -> Result<(AudioSpec, Option<i32>), Error> {
        let mut raw_spec = crate::sdl3_audio::AudioSpec {
            format: crate::sdl3_audio::AudioFormat::UNKNOWN,
            channels: 0,
            freq: 0,
        };
        let mut sample_frames = 0i32;
        let ok = unsafe {
            crate::sdl3_audio::GetAudioDeviceFormat(
                self.device_id.id(),
                &mut raw_spec,
                &mut sample_frames,
            )
        };
        if !ok {
            return Err(get_error());
        }
        let spec = AudioSpec::from(&raw_spec);
        let frames = if sample_frames > 0 {
            Some(sample_frames)
        } else {
            None
        };
        return Ok((spec, frames));
    }

    /// Pauses playback or recording.
    #[doc(alias = "SDL_PauseAudioDevice")]
    pub fn pause(&self) -> bool {
        return unsafe { crate::sdl3_audio::PauseAudioDevice(self.device_id.id()) };
    }

    /// Resumes playback or recording.
    #[doc(alias = "SDL_ResumeAudioDevice")]
    pub fn resume(&self) -> bool {
        return unsafe { crate::sdl3_audio::ResumeAudioDevice(self.device_id.id()) };
    }
}

impl AudioSubsystem {
    /// Opens the default playback device.
    pub fn open_playback_device(&self, spec: &AudioSpec) -> Result<AudioDevice, Error> {
        return self.open_device(crate::sdl3_audio::AUDIO_DEVICE_DEFAULT_PLAYBACK, spec);
    }

    /// Opens the default recording device.
    pub fn open_recording_device(&self, spec: &AudioSpec) -> Result<AudioDevice, Error> {
        return self.open_device(crate::sdl3_audio::AUDIO_DEVICE_DEFAULT_RECORDING, spec);
    }

    fn open_device(
        &self,
        device: crate::sdl3_audio::AudioDeviceID,
        spec: &AudioSpec,
    ) -> Result<AudioDevice, Error> {
        let mut raw_spec = crate::sdl3_audio::AudioSpec::from(spec);
        let opened = unsafe { crate::sdl3_audio::OpenAudioDevice(device, &mut raw_spec) };
        if opened.0 == 0 {
            return Err(get_error());
        }
        return Ok(AudioDevice::new(
            AudioDeviceID::Device(opened),
            self.clone(),
        ));
    }

    /// Returns a handle for the default playback device.
    pub fn default_playback_device(&self) -> AudioDevice {
        return AudioDevice::new(
            AudioDeviceID::Device(crate::sdl3_audio::AUDIO_DEVICE_DEFAULT_PLAYBACK),
            self.clone(),
        );
    }

    /// Returns a handle for the default recording device.
    pub fn default_recording_device(&self) -> AudioDevice {
        return AudioDevice::new(
            AudioDeviceID::Device(crate::sdl3_audio::AUDIO_DEVICE_DEFAULT_RECORDING),
            self.clone(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_format_values() {
        assert_eq!(AudioFormat::U8 as u32, 0x0008, "U8 format");
        assert_eq!(AudioFormat::S16LE as u32, 0x8010, "S16LE format");
        assert_eq!(AudioFormat::F32LE as u32, 0x8120, "F32LE format");
        assert_eq!(
            AudioFormat::S16LE.to_ll(),
            crate::sdl3_audio::AudioFormat::S16LE,
            "format raw conversion"
        );
    }

    #[test]
    fn audio_spec_conversions() {
        let spec = AudioSpec::new(Some(48000), Some(2), Some(AudioFormat::S16LE));
        let raw: crate::sdl3_audio::AudioSpec = (&spec).into();
        assert_eq!(raw.freq, 48000, "freq conversion");
        assert_eq!(raw.channels, 2, "channels conversion");
        assert_eq!(
            raw.format,
            crate::sdl3_audio::AudioFormat::S16LE,
            "format conversion"
        );
        let back = AudioSpec::from(&raw);
        assert_eq!(back.freq, Some(48000), "freq round trip");
        assert_eq!(back.channels, Some(2), "channels round trip");
        assert_eq!(back.format, Some(AudioFormat::S16LE), "format round trip");
        let default_spec = AudioSpec::default();
        assert!(default_spec.freq.is_none(), "default freq");
        assert!(default_spec.channels.is_none(), "default channels");
        assert!(default_spec.format.is_none(), "default format");
    }
}
