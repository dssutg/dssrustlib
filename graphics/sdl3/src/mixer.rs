use crate::*;
use std::ffi::{CStr, CString};
use std::marker::PhantomData;
use std::path::Path;
use std::ptr;

use crate::iostream::IOStream;
use crate::properties::Properties;
use crate::{get_error, Error};

/// SDL struct `MIX_Mixer`.
#[repr(C)]
pub struct MIX_Mixer {
    _private: [u8; 0],
}

/// SDL struct `MIX_Audio`.
#[repr(C)]
pub struct MIX_Audio {
    _private: [u8; 0],
}

/// SDL struct `MIX_Track`.
#[repr(C)]
pub struct MIX_Track {
    _private: [u8; 0],
}

/// SDL struct `MIX_Group`.
#[repr(C)]
pub struct MIX_Group {
    _private: [u8; 0],
}

/// SDL struct `StereoGains`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StereoGains {
    /// Field `left`.
    pub left: f32,
    /// Field `left`.
    pub right: f32,
}

/// SDL struct `Point3D`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3D {
    /// Field `x`.
    pub x: f32,
    /// Field `x`.
    pub y: f32,
    /// Field `x`.
    pub z: f32,
}

/// Callback type `TrackStoppedCallback`.
pub type TrackStoppedCallback =
    Option<unsafe extern "C" fn(userdata: *mut c_void, track: *mut MIX_Track)>;

/// Callback type `TrackMixCallback`.
pub type TrackMixCallback = Option<
    unsafe extern "C" fn(
        userdata: *mut c_void,
        track: *mut MIX_Track,
        spec: *mut crate::AudioSpec,
        pcm: *mut f32,
        samples: c_int,
    ),
>;

/// Callback type `GroupMixCallback`.
pub type GroupMixCallback = Option<
    unsafe extern "C" fn(
        userdata: *mut c_void,
        group: *mut MIX_Group,
        spec: *mut crate::AudioSpec,
        pcm: *mut f32,
        samples: c_int,
    ),
>;

/// Callback type `PostMixCallback`.
pub type PostMixCallback = Option<
    unsafe extern "C" fn(
        userdata: *mut c_void,
        mixer: *mut MIX_Mixer,
        spec: *mut crate::AudioSpec,
        pcm: *mut f32,
        samples: c_int,
    ),
>;

/// SDL struct `AudioDecoder`.
#[repr(C)]
pub struct AudioDecoder {
    _private: [u8; 0],
}

/// SDL constant `MAJOR_VERSION`.
pub const MAJOR_VERSION: i32 = 3;

/// SDL constant `MINOR_VERSION`.
pub const MINOR_VERSION: i32 = 2;

/// SDL constant `MICRO_VERSION`.
pub const MICRO_VERSION: i32 = 6;

/// SDL constant `PROP_MIXER_DEVICE_NUMBER`.
pub const PROP_MIXER_DEVICE_NUMBER: &str = "SDL_mixer.mixer.device";

/// SDL constant `PROP_AUDIO_LOAD_IOSTREAM_POINTER`.
pub const PROP_AUDIO_LOAD_IOSTREAM_POINTER: &str = "SDL_mixer.audio.load.iostream";

/// SDL constant `PROP_AUDIO_LOAD_CLOSEIO_BOOLEAN`.
pub const PROP_AUDIO_LOAD_CLOSEIO_BOOLEAN: &str = "SDL_mixer.audio.load.closeio";

/// SDL constant `PROP_AUDIO_LOAD_PREDECODE_BOOLEAN`.
pub const PROP_AUDIO_LOAD_PREDECODE_BOOLEAN: &str = "SDL_mixer.audio.load.predecode";

/// SDL constant `PROP_AUDIO_LOAD_PREFERRED_MIXER_POINTER`.
pub const PROP_AUDIO_LOAD_PREFERRED_MIXER_POINTER: &str = "SDL_mixer.audio.load.preferred_mixer";

/// SDL constant `PROP_AUDIO_LOAD_SKIP_METADATA_TAGS_BOOLEAN`.
pub const PROP_AUDIO_LOAD_SKIP_METADATA_TAGS_BOOLEAN: &str =
    "SDL_mixer.audio.load.skip_metadata_tags";

/// SDL constant `PROP_AUDIO_LOAD_IGNORE_LOOPS_BOOLEAN`.
pub const PROP_AUDIO_LOAD_IGNORE_LOOPS_BOOLEAN: &str = "SDL_mixer.audio.load.ignore_loops";

/// SDL constant `PROP_AUDIO_DECODER_STRING`.
pub const PROP_AUDIO_DECODER_STRING: &str = "SDL_mixer.audio.decoder";

/// SDL constant `PROP_METADATA_TITLE_STRING`.
pub const PROP_METADATA_TITLE_STRING: &str = "SDL_mixer.metadata.title";

/// SDL constant `PROP_METADATA_ARTIST_STRING`.
pub const PROP_METADATA_ARTIST_STRING: &str = "SDL_mixer.metadata.artist";

/// SDL constant `PROP_METADATA_ALBUM_STRING`.
pub const PROP_METADATA_ALBUM_STRING: &str = "SDL_mixer.metadata.album";

/// SDL constant `PROP_METADATA_COPYRIGHT_STRING`.
pub const PROP_METADATA_COPYRIGHT_STRING: &str = "SDL_mixer.metadata.copyright";

/// SDL constant `PROP_METADATA_TRACK_NUMBER`.
pub const PROP_METADATA_TRACK_NUMBER: &str = "SDL_mixer.metadata.track";

/// SDL constant `PROP_METADATA_TOTAL_TRACKS_NUMBER`.
pub const PROP_METADATA_TOTAL_TRACKS_NUMBER: &str = "SDL_mixer.metadata.total_tracks";

/// SDL constant `PROP_METADATA_YEAR_NUMBER`.
pub const PROP_METADATA_YEAR_NUMBER: &str = "SDL_mixer.metadata.year";

/// SDL constant `PROP_METADATA_DURATION_FRAMES_NUMBER`.
pub const PROP_METADATA_DURATION_FRAMES_NUMBER: &str = "SDL_mixer.metadata.duration_frames";

/// SDL constant `PROP_METADATA_DURATION_INFINITE_BOOLEAN`.
pub const PROP_METADATA_DURATION_INFINITE_BOOLEAN: &str = "SDL_mixer.metadata.duration_infinite";

/// SDL constant `PROP_PLAY_LOOPS_NUMBER`.
pub const PROP_PLAY_LOOPS_NUMBER: &str = "SDL_mixer.play.loops";

/// SDL constant `PROP_PLAY_MAX_FRAME_NUMBER`.
pub const PROP_PLAY_MAX_FRAME_NUMBER: &str = "SDL_mixer.play.max_frame";

/// SDL constant `PROP_PLAY_MAX_MILLISECONDS_NUMBER`.
pub const PROP_PLAY_MAX_MILLISECONDS_NUMBER: &str = "SDL_mixer.play.max_milliseconds";

/// SDL constant `PROP_PLAY_START_FRAME_NUMBER`.
pub const PROP_PLAY_START_FRAME_NUMBER: &str = "SDL_mixer.play.start_frame";

/// SDL constant `PROP_PLAY_START_MILLISECOND_NUMBER`.
pub const PROP_PLAY_START_MILLISECOND_NUMBER: &str = "SDL_mixer.play.start_millisecond";

/// SDL constant `PROP_PLAY_START_ORDER_NUMBER`.
pub const PROP_PLAY_START_ORDER_NUMBER: &str = "SDL_mixer.play.start_order";

/// SDL constant `PROP_PLAY_LOOP_START_FRAME_NUMBER`.
pub const PROP_PLAY_LOOP_START_FRAME_NUMBER: &str = "SDL_mixer.play.loop_start_frame";

/// SDL constant `PROP_PLAY_LOOP_START_MILLISECOND_NUMBER`.
pub const PROP_PLAY_LOOP_START_MILLISECOND_NUMBER: &str = "SDL_mixer.play.loop_start_millisecond";

/// SDL constant `PROP_PLAY_FADE_IN_FRAMES_NUMBER`.
pub const PROP_PLAY_FADE_IN_FRAMES_NUMBER: &str = "SDL_mixer.play.fade_in_frames";

/// SDL constant `PROP_PLAY_FADE_IN_MILLISECONDS_NUMBER`.
pub const PROP_PLAY_FADE_IN_MILLISECONDS_NUMBER: &str = "SDL_mixer.play.fade_in_milliseconds";

/// SDL constant `PROP_PLAY_FADE_IN_START_GAIN_FLOAT`.
pub const PROP_PLAY_FADE_IN_START_GAIN_FLOAT: &str = "SDL_mixer.play.fade_in_start_gain";

/// SDL constant `PROP_PLAY_APPEND_SILENCE_FRAMES_NUMBER`.
pub const PROP_PLAY_APPEND_SILENCE_FRAMES_NUMBER: &str = "SDL_mixer.play.append_silence_frames";

/// SDL constant `PROP_PLAY_APPEND_SILENCE_MILLISECONDS_NUMBER`.
pub const PROP_PLAY_APPEND_SILENCE_MILLISECONDS_NUMBER: &str =
    "SDL_mixer.play.append_silence_milliseconds";

/// SDL constant `PROP_PLAY_HALT_WHEN_EXHAUSTED_BOOLEAN`.
pub const PROP_PLAY_HALT_WHEN_EXHAUSTED_BOOLEAN: &str = "SDL_mixer.play.halt_when_exhausted";

/// SDL constant `DURATION_UNKNOWN`.
pub const DURATION_UNKNOWN: i32 = -1;

/// SDL constant `DURATION_INFINITE`.
pub const DURATION_INFINITE: i32 = -2;

unsafe extern "C" {
    /// SDL C binding `MIX_Version`.
    #[link_name = "MIX_Version"]
    pub fn Version() -> c_int;
    /// SDL C binding `MIX_Init`.
    #[link_name = "MIX_Init"]
    pub fn Init() -> bool;
    /// SDL C binding `MIX_Quit`.
    #[link_name = "MIX_Quit"]
    pub fn Quit();
    /// SDL C binding `MIX_GetNumAudioDecoders`.
    #[link_name = "MIX_GetNumAudioDecoders"]
    pub fn GetNumAudioDecoders() -> c_int;
    /// SDL C binding `MIX_GetAudioDecoder`.
    #[link_name = "MIX_GetAudioDecoder"]
    pub fn GetAudioDecoder(index: c_int) -> *const c_char;
    /// SDL C binding `MIX_CreateMixerDevice`.
    #[link_name = "MIX_CreateMixerDevice"]
    pub fn CreateMixerDevice(
        devid: crate::AudioDeviceID,
        spec: *mut crate::AudioSpec,
    ) -> *mut MIX_Mixer;
    /// SDL C binding `MIX_CreateMixer`.
    #[link_name = "MIX_CreateMixer"]
    pub fn CreateMixer(spec: *mut crate::AudioSpec) -> *mut MIX_Mixer;
    /// SDL C binding `MIX_DestroyMixer`.
    #[link_name = "MIX_DestroyMixer"]
    pub fn DestroyMixer(mixer: *mut MIX_Mixer);
    /// SDL C binding `MIX_GetMixerProperties`.
    #[link_name = "MIX_GetMixerProperties"]
    pub fn GetMixerProperties(mixer: *mut MIX_Mixer) -> crate::PropertiesID;
    /// SDL C binding `MIX_GetMixerFormat`.
    #[link_name = "MIX_GetMixerFormat"]
    pub fn GetMixerFormat(mixer: *mut MIX_Mixer, spec: *mut crate::AudioSpec) -> bool;
    /// SDL C binding `MIX_LockMixer`.
    #[link_name = "MIX_LockMixer"]
    pub fn LockMixer(mixer: *mut MIX_Mixer);
    /// SDL C binding `MIX_UnlockMixer`.
    #[link_name = "MIX_UnlockMixer"]
    pub fn UnlockMixer(mixer: *mut MIX_Mixer);
    /// SDL C binding `MIX_LoadAudio_IO`.
    #[link_name = "MIX_LoadAudio_IO"]
    pub fn LoadAudio_IO(
        mixer: *mut MIX_Mixer,
        io: *mut crate::IOStream,
        predecode: bool,
        closeio: bool,
    ) -> *mut MIX_Audio;
    /// SDL C binding `MIX_LoadAudio`.
    #[link_name = "MIX_LoadAudio"]
    pub fn LoadAudio(mixer: *mut MIX_Mixer, path: *const c_char, predecode: bool)
        -> *mut MIX_Audio;
    /// SDL C binding `MIX_LoadAudioNoCopy`.
    #[link_name = "MIX_LoadAudioNoCopy"]
    pub fn LoadAudioNoCopy(
        mixer: *mut MIX_Mixer,
        data: *mut c_void,
        datalen: usize,
        free_when_done: bool,
    ) -> *mut MIX_Audio;
    /// SDL C binding `MIX_LoadAudioWithProperties`.
    #[link_name = "MIX_LoadAudioWithProperties"]
    pub fn LoadAudioWithProperties(props: crate::PropertiesID) -> *mut MIX_Audio;
    /// SDL C binding `MIX_LoadRawAudio_IO`.
    #[link_name = "MIX_LoadRawAudio_IO"]
    pub fn LoadRawAudio_IO(
        mixer: *mut MIX_Mixer,
        io: *mut crate::IOStream,
        spec: *mut crate::AudioSpec,
        closeio: bool,
    ) -> *mut MIX_Audio;
    /// SDL C binding `MIX_LoadRawAudio`.
    #[link_name = "MIX_LoadRawAudio"]
    pub fn LoadRawAudio(
        mixer: *mut MIX_Mixer,
        data: *mut c_void,
        datalen: usize,
        spec: *mut crate::AudioSpec,
    ) -> *mut MIX_Audio;
    /// SDL C binding `MIX_LoadRawAudioNoCopy`.
    #[link_name = "MIX_LoadRawAudioNoCopy"]
    pub fn LoadRawAudioNoCopy(
        mixer: *mut MIX_Mixer,
        data: *mut c_void,
        datalen: usize,
        spec: *mut crate::AudioSpec,
        free_when_done: bool,
    ) -> *mut MIX_Audio;
    /// SDL C binding `MIX_CreateSineWaveAudio`.
    #[link_name = "MIX_CreateSineWaveAudio"]
    pub fn CreateSineWaveAudio(
        mixer: *mut MIX_Mixer,
        hz: c_int,
        amplitude: f32,
        ms: crate::Sint64,
    ) -> *mut MIX_Audio;
    /// SDL C binding `MIX_GetAudioProperties`.
    #[link_name = "MIX_GetAudioProperties"]
    pub fn GetAudioProperties(audio: *mut MIX_Audio) -> crate::PropertiesID;
    /// SDL C binding `MIX_GetAudioDuration`.
    #[link_name = "MIX_GetAudioDuration"]
    pub fn GetAudioDuration(audio: *mut MIX_Audio) -> crate::Sint64;
    /// SDL C binding `MIX_GetAudioFormat`.
    #[link_name = "MIX_GetAudioFormat"]
    pub fn GetAudioFormat(audio: *mut MIX_Audio, spec: *mut crate::AudioSpec) -> bool;
    /// SDL C binding `MIX_DestroyAudio`.
    #[link_name = "MIX_DestroyAudio"]
    pub fn DestroyAudio(audio: *mut MIX_Audio);
    /// SDL C binding `MIX_CreateTrack`.
    #[link_name = "MIX_CreateTrack"]
    pub fn CreateTrack(mixer: *mut MIX_Mixer) -> *mut MIX_Track;
    /// SDL C binding `MIX_DestroyTrack`.
    #[link_name = "MIX_DestroyTrack"]
    pub fn DestroyTrack(track: *mut MIX_Track);
    /// SDL C binding `MIX_GetTrackProperties`.
    #[link_name = "MIX_GetTrackProperties"]
    pub fn GetTrackProperties(track: *mut MIX_Track) -> crate::PropertiesID;
    /// SDL C binding `MIX_GetTrackMixer`.
    #[link_name = "MIX_GetTrackMixer"]
    pub fn GetTrackMixer(track: *mut MIX_Track) -> *mut MIX_Mixer;
    /// SDL C binding `MIX_SetTrackAudio`.
    #[link_name = "MIX_SetTrackAudio"]
    pub fn SetTrackAudio(track: *mut MIX_Track, audio: *mut MIX_Audio) -> bool;
    /// SDL C binding `MIX_SetTrackAudioStream`.
    #[link_name = "MIX_SetTrackAudioStream"]
    pub fn SetTrackAudioStream(track: *mut MIX_Track, stream: *mut crate::AudioStream) -> bool;
    /// SDL C binding `MIX_SetTrackIOStream`.
    #[link_name = "MIX_SetTrackIOStream"]
    pub fn SetTrackIOStream(track: *mut MIX_Track, io: *mut crate::IOStream, closeio: bool)
        -> bool;
    /// SDL C binding `MIX_SetTrackRawIOStream`.
    #[link_name = "MIX_SetTrackRawIOStream"]
    pub fn SetTrackRawIOStream(
        track: *mut MIX_Track,
        io: *mut crate::IOStream,
        spec: *mut crate::AudioSpec,
        closeio: bool,
    ) -> bool;
    /// SDL C binding `MIX_TagTrack`.
    #[link_name = "MIX_TagTrack"]
    pub fn TagTrack(track: *mut MIX_Track, tag: *const c_char) -> bool;
    /// SDL C binding `MIX_UntagTrack`.
    #[link_name = "MIX_UntagTrack"]
    pub fn UntagTrack(track: *mut MIX_Track, tag: *const c_char);
    /// SDL C binding `MIX_GetTrackTags`.
    #[link_name = "MIX_GetTrackTags"]
    pub fn GetTrackTags(track: *mut MIX_Track, count: *mut c_int) -> *mut *const c_char;
    /// SDL C binding `MIX_GetTaggedTracks`.
    #[link_name = "MIX_GetTaggedTracks"]
    pub fn GetTaggedTracks(
        mixer: *mut MIX_Mixer,
        tag: *const c_char,
        count: *mut c_int,
    ) -> *mut *mut MIX_Track;
    /// SDL C binding `MIX_SetTrackPlaybackPosition`.
    #[link_name = "MIX_SetTrackPlaybackPosition"]
    pub fn SetTrackPlaybackPosition(track: *mut MIX_Track, frames: crate::Sint64) -> bool;
    /// SDL C binding `MIX_GetTrackPlaybackPosition`.
    #[link_name = "MIX_GetTrackPlaybackPosition"]
    pub fn GetTrackPlaybackPosition(track: *mut MIX_Track) -> crate::Sint64;
    /// SDL C binding `MIX_GetTrackFadeFrames`.
    #[link_name = "MIX_GetTrackFadeFrames"]
    pub fn GetTrackFadeFrames(track: *mut MIX_Track) -> crate::Sint64;
    /// SDL C binding `MIX_GetTrackLoops`.
    #[link_name = "MIX_GetTrackLoops"]
    pub fn GetTrackLoops(track: *mut MIX_Track) -> c_int;
    /// SDL C binding `MIX_SetTrackLoops`.
    #[link_name = "MIX_SetTrackLoops"]
    pub fn SetTrackLoops(track: *mut MIX_Track, num_loops: c_int) -> bool;
    /// SDL C binding `MIX_GetTrackAudio`.
    #[link_name = "MIX_GetTrackAudio"]
    pub fn GetTrackAudio(track: *mut MIX_Track) -> *mut MIX_Audio;
    /// SDL C binding `MIX_GetTrackAudioStream`.
    #[link_name = "MIX_GetTrackAudioStream"]
    pub fn GetTrackAudioStream(track: *mut MIX_Track) -> *mut crate::AudioStream;
    /// SDL C binding `MIX_GetTrackRemaining`.
    #[link_name = "MIX_GetTrackRemaining"]
    pub fn GetTrackRemaining(track: *mut MIX_Track) -> crate::Sint64;
    /// SDL C binding `MIX_TrackMSToFrames`.
    #[link_name = "MIX_TrackMSToFrames"]
    pub fn TrackMSToFrames(track: *mut MIX_Track, ms: crate::Sint64) -> crate::Sint64;
    /// SDL C binding `MIX_TrackFramesToMS`.
    #[link_name = "MIX_TrackFramesToMS"]
    pub fn TrackFramesToMS(track: *mut MIX_Track, frames: crate::Sint64) -> crate::Sint64;
    /// SDL C binding `MIX_AudioMSToFrames`.
    #[link_name = "MIX_AudioMSToFrames"]
    pub fn AudioMSToFrames(audio: *mut MIX_Audio, ms: crate::Sint64) -> crate::Sint64;
    /// SDL C binding `MIX_AudioFramesToMS`.
    #[link_name = "MIX_AudioFramesToMS"]
    pub fn AudioFramesToMS(audio: *mut MIX_Audio, frames: crate::Sint64) -> crate::Sint64;
    /// SDL C binding `MIX_MSToFrames`.
    #[link_name = "MIX_MSToFrames"]
    pub fn MSToFrames(sample_rate: c_int, ms: crate::Sint64) -> crate::Sint64;
    /// SDL C binding `MIX_FramesToMS`.
    #[link_name = "MIX_FramesToMS"]
    pub fn FramesToMS(sample_rate: c_int, frames: crate::Sint64) -> crate::Sint64;
    /// SDL C binding `MIX_PlayTrack`.
    #[link_name = "MIX_PlayTrack"]
    pub fn PlayTrack(track: *mut MIX_Track, options: crate::PropertiesID) -> bool;
    /// SDL C binding `MIX_PlayTag`.
    #[link_name = "MIX_PlayTag"]
    pub fn PlayTag(mixer: *mut MIX_Mixer, tag: *const c_char, options: crate::PropertiesID)
        -> bool;
    /// SDL C binding `MIX_PlayAudio`.
    #[link_name = "MIX_PlayAudio"]
    pub fn PlayAudio(mixer: *mut MIX_Mixer, audio: *mut MIX_Audio) -> bool;
    /// SDL C binding `MIX_StopTrack`.
    #[link_name = "MIX_StopTrack"]
    pub fn StopTrack(track: *mut MIX_Track, fade_out_frames: crate::Sint64) -> bool;
    /// SDL C binding `MIX_StopAllTracks`.
    #[link_name = "MIX_StopAllTracks"]
    pub fn StopAllTracks(mixer: *mut MIX_Mixer, fade_out_ms: crate::Sint64) -> bool;
    /// SDL C binding `MIX_StopTag`.
    #[link_name = "MIX_StopTag"]
    pub fn StopTag(mixer: *mut MIX_Mixer, tag: *const c_char, fade_out_ms: crate::Sint64) -> bool;
    /// SDL C binding `MIX_PauseTrack`.
    #[link_name = "MIX_PauseTrack"]
    pub fn PauseTrack(track: *mut MIX_Track) -> bool;
    /// SDL C binding `MIX_PauseAllTracks`.
    #[link_name = "MIX_PauseAllTracks"]
    pub fn PauseAllTracks(mixer: *mut MIX_Mixer) -> bool;
    /// SDL C binding `MIX_PauseTag`.
    #[link_name = "MIX_PauseTag"]
    pub fn PauseTag(mixer: *mut MIX_Mixer, tag: *const c_char) -> bool;
    /// SDL C binding `MIX_ResumeTrack`.
    #[link_name = "MIX_ResumeTrack"]
    pub fn ResumeTrack(track: *mut MIX_Track) -> bool;
    /// SDL C binding `MIX_ResumeAllTracks`.
    #[link_name = "MIX_ResumeAllTracks"]
    pub fn ResumeAllTracks(mixer: *mut MIX_Mixer) -> bool;
    /// SDL C binding `MIX_ResumeTag`.
    #[link_name = "MIX_ResumeTag"]
    pub fn ResumeTag(mixer: *mut MIX_Mixer, tag: *const c_char) -> bool;
    /// SDL C binding `MIX_TrackPlaying`.
    #[link_name = "MIX_TrackPlaying"]
    pub fn TrackPlaying(track: *mut MIX_Track) -> bool;
    /// SDL C binding `MIX_TrackPaused`.
    #[link_name = "MIX_TrackPaused"]
    pub fn TrackPaused(track: *mut MIX_Track) -> bool;
    /// SDL C binding `MIX_SetMixerGain`.
    #[link_name = "MIX_SetMixerGain"]
    pub fn SetMixerGain(mixer: *mut MIX_Mixer, gain: f32) -> bool;
    /// SDL C binding `MIX_GetMixerGain`.
    #[link_name = "MIX_GetMixerGain"]
    pub fn GetMixerGain(mixer: *mut MIX_Mixer) -> f32;
    /// SDL C binding `MIX_SetTrackGain`.
    #[link_name = "MIX_SetTrackGain"]
    pub fn SetTrackGain(track: *mut MIX_Track, gain: f32) -> bool;
    /// SDL C binding `MIX_GetTrackGain`.
    #[link_name = "MIX_GetTrackGain"]
    pub fn GetTrackGain(track: *mut MIX_Track) -> f32;
    /// SDL C binding `MIX_SetTagGain`.
    #[link_name = "MIX_SetTagGain"]
    pub fn SetTagGain(mixer: *mut MIX_Mixer, tag: *const c_char, gain: f32) -> bool;
    /// SDL C binding `MIX_SetMixerFrequencyRatio`.
    #[link_name = "MIX_SetMixerFrequencyRatio"]
    pub fn SetMixerFrequencyRatio(mixer: *mut MIX_Mixer, ratio: f32) -> bool;
    /// SDL C binding `MIX_GetMixerFrequencyRatio`.
    #[link_name = "MIX_GetMixerFrequencyRatio"]
    pub fn GetMixerFrequencyRatio(mixer: *mut MIX_Mixer) -> f32;
    /// SDL C binding `MIX_SetTrackFrequencyRatio`.
    #[link_name = "MIX_SetTrackFrequencyRatio"]
    pub fn SetTrackFrequencyRatio(track: *mut MIX_Track, ratio: f32) -> bool;
    /// SDL C binding `MIX_GetTrackFrequencyRatio`.
    #[link_name = "MIX_GetTrackFrequencyRatio"]
    pub fn GetTrackFrequencyRatio(track: *mut MIX_Track) -> f32;
    /// SDL C binding `MIX_SetTrackOutputChannelMap`.
    #[link_name = "MIX_SetTrackOutputChannelMap"]
    pub fn SetTrackOutputChannelMap(track: *mut MIX_Track, chmap: *mut c_int, count: c_int)
        -> bool;
    /// SDL C binding `MIX_SetTrackStereo`.
    #[link_name = "MIX_SetTrackStereo"]
    pub fn SetTrackStereo(track: *mut MIX_Track, gains: *mut StereoGains) -> bool;
    /// SDL C binding `MIX_SetTrack3DPosition`.
    #[link_name = "MIX_SetTrack3DPosition"]
    pub fn SetTrack3DPosition(track: *mut MIX_Track, position: *mut Point3D) -> bool;
    /// SDL C binding `MIX_GetTrack3DPosition`.
    #[link_name = "MIX_GetTrack3DPosition"]
    pub fn GetTrack3DPosition(track: *mut MIX_Track, position: *mut Point3D) -> bool;
    /// SDL C binding `MIX_CreateGroup`.
    #[link_name = "MIX_CreateGroup"]
    pub fn CreateGroup(mixer: *mut MIX_Mixer) -> *mut MIX_Group;
    /// SDL C binding `MIX_DestroyGroup`.
    #[link_name = "MIX_DestroyGroup"]
    pub fn DestroyGroup(group: *mut MIX_Group);
    /// SDL C binding `MIX_GetGroupProperties`.
    #[link_name = "MIX_GetGroupProperties"]
    pub fn GetGroupProperties(group: *mut MIX_Group) -> crate::PropertiesID;
    /// SDL C binding `MIX_GetGroupMixer`.
    #[link_name = "MIX_GetGroupMixer"]
    pub fn GetGroupMixer(group: *mut MIX_Group) -> *mut MIX_Mixer;
    /// SDL C binding `MIX_SetTrackGroup`.
    #[link_name = "MIX_SetTrackGroup"]
    pub fn SetTrackGroup(track: *mut MIX_Track, group: *mut MIX_Group) -> bool;
    /// SDL C binding `MIX_SetTrackStoppedCallback`.
    #[link_name = "MIX_SetTrackStoppedCallback"]
    pub fn SetTrackStoppedCallback(
        track: *mut MIX_Track,
        cb: TrackStoppedCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `MIX_SetTrackRawCallback`.
    #[link_name = "MIX_SetTrackRawCallback"]
    pub fn SetTrackRawCallback(
        track: *mut MIX_Track,
        cb: TrackMixCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `MIX_SetTrackCookedCallback`.
    #[link_name = "MIX_SetTrackCookedCallback"]
    pub fn SetTrackCookedCallback(
        track: *mut MIX_Track,
        cb: TrackMixCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `MIX_SetGroupPostMixCallback`.
    #[link_name = "MIX_SetGroupPostMixCallback"]
    pub fn SetGroupPostMixCallback(
        group: *mut MIX_Group,
        cb: GroupMixCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `MIX_SetPostMixCallback`.
    #[link_name = "MIX_SetPostMixCallback"]
    pub fn SetPostMixCallback(
        mixer: *mut MIX_Mixer,
        cb: PostMixCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `MIX_Generate`.
    #[link_name = "MIX_Generate"]
    pub fn Generate(mixer: *mut MIX_Mixer, buffer: *mut c_void, buflen: c_int) -> c_int;
    /// SDL C binding `MIX_CreateAudioDecoder`.
    #[link_name = "MIX_CreateAudioDecoder"]
    pub fn CreateAudioDecoder(path: *const c_char, props: crate::PropertiesID)
        -> *mut AudioDecoder;
    /// SDL C binding `MIX_CreateAudioDecoder_IO`.
    #[link_name = "MIX_CreateAudioDecoder_IO"]
    pub fn CreateAudioDecoder_IO(
        io: *mut crate::IOStream,
        closeio: bool,
        props: crate::PropertiesID,
    ) -> *mut AudioDecoder;
    /// SDL C binding `MIX_DestroyAudioDecoder`.
    #[link_name = "MIX_DestroyAudioDecoder"]
    pub fn DestroyAudioDecoder(audiodecoder: *mut AudioDecoder);
    /// SDL C binding `MIX_GetAudioDecoderProperties`.
    #[link_name = "MIX_GetAudioDecoderProperties"]
    pub fn GetAudioDecoderProperties(audiodecoder: *mut AudioDecoder) -> crate::PropertiesID;
    /// SDL C binding `MIX_GetAudioDecoderFormat`.
    #[link_name = "MIX_GetAudioDecoderFormat"]
    pub fn GetAudioDecoderFormat(
        audiodecoder: *mut AudioDecoder,
        spec: *mut crate::AudioSpec,
    ) -> bool;
    /// SDL C binding `MIX_DecodeAudio`.
    #[link_name = "MIX_DecodeAudio"]
    pub fn DecodeAudio(
        audiodecoder: *mut AudioDecoder,
        buffer: *mut c_void,
        buflen: c_int,
        spec: *mut crate::AudioSpec,
    ) -> c_int;
}

/// Raw SDL_mixer bindings re-exported for callers that need the C surface.
pub mod sys {
    pub use super::*;
}

fn bool_result(ok: bool) -> Result<(), Error> {
    if ok {
        return Ok(());
    }
    return Err(get_error());
}

fn to_cstring(text: &str) -> Result<CString, Error> {
    let c_text = match CString::new(text) {
        Ok(value) => value,
        Err(error) => return Err(Error(error.to_string())),
    };
    return Ok(c_text);
}

fn path_to_cstring(path: &Path) -> Result<CString, Error> {
    let text = match path.to_str() {
        Some(value) => value,
        None => return Err(Error(String::from("path contains invalid UTF-8"))),
    };
    return to_cstring(text);
}

fn spec_pointer(spec: Option<&crate::AudioSpec>) -> *mut crate::AudioSpec {
    match spec {
        Some(value) => return value as *const crate::AudioSpec as *mut crate::AudioSpec,
        None => return ptr::null_mut(),
    }
}

/// RAII guard for SDL_mixer library initialization.
///
/// The library is reference-counted internally. Each clone calls the raw
/// initializer once more and each drop calls the raw quit function once.
#[must_use]
pub struct MixerContext {
    _marker: PhantomData<*mut ()>,
}

impl MixerContext {
    fn new() -> Result<MixerContext, Error> {
        let ok = unsafe { Init() };
        if !ok {
            return Err(get_error());
        }
        return Ok(MixerContext {
            _marker: PhantomData,
        });
    }
}

impl Clone for MixerContext {
    fn clone(&self) -> MixerContext {
        let ok = unsafe { Init() };
        assert!(ok, "MIX_Init failed while cloning MixerContext");
        return MixerContext {
            _marker: PhantomData,
        };
    }
}

impl Drop for MixerContext {
    fn drop(&mut self) {
        unsafe {
            Quit();
        }
        return;
    }
}

/// Initialize SDL_mixer and return an RAII context guard.
#[doc(alias = "MIX_Init")]
pub fn init() -> Result<MixerContext, Error> {
    return MixerContext::new();
}

/// Get the version of the dynamically linked SDL_mixer library.
#[doc(alias = "MIX_Version")]
pub fn get_linked_version() -> i32 {
    return unsafe { Version() };
}

/// Get the number of audio decoders available in SDL_mixer.
#[doc(alias = "MIX_GetNumAudioDecoders")]
pub fn get_num_audio_decoders() -> i32 {
    return unsafe { GetNumAudioDecoders() };
}

/// Get the name of an audio decoder by index.
#[doc(alias = "MIX_GetAudioDecoder")]
pub fn get_audio_decoder(index: i32) -> Option<String> {
    let name = unsafe { GetAudioDecoder(index) };
    if name.is_null() {
        return None;
    }
    let c_name = unsafe { CStr::from_ptr(name) };
    let text = match c_name.to_str() {
        Ok(value) => value,
        Err(_) => "(invalid UTF-8)",
    };
    return Some(String::from(text));
}

/// Convert milliseconds to sample frames at a sample rate.
#[doc(alias = "MIX_MSToFrames")]
pub fn ms_to_frames(sample_rate: i32, ms: i64) -> i64 {
    return unsafe { MSToFrames(sample_rate, ms) } as i64;
}

/// Convert sample frames to milliseconds at a sample rate.
#[doc(alias = "MIX_FramesToMS")]
pub fn frames_to_ms(sample_rate: i32, frames: i64) -> i64 {
    return unsafe { FramesToMS(sample_rate, frames) } as i64;
}

/// A mixer that either plays to an audio device or renders into memory.
pub struct Mixer {
    raw: *mut MIX_Mixer,
    _context: MixerContext,
    _marker: PhantomData<*mut ()>,
}

impl Mixer {
    /// Create a mixer attached to the default playback device.
    #[doc(alias = "MIX_CreateMixerDevice")]
    pub fn open_default() -> Result<Mixer, Error> {
        return Mixer::open_device(None);
    }

    /// Create a mixer attached to the default playback device with an optional format.
    #[doc(alias = "MIX_CreateMixerDevice")]
    pub fn open_device(spec: Option<&crate::AudioSpec>) -> Result<Mixer, Error> {
        return Mixer::open_device_id(crate::AUDIO_DEVICE_DEFAULT_PLAYBACK, spec);
    }

    /// Create a mixer attached to a specific audio device.
    #[doc(alias = "MIX_CreateMixerDevice")]
    pub fn open_device_id(
        device_id: crate::AudioDeviceID,
        spec: Option<&crate::AudioSpec>,
    ) -> Result<Mixer, Error> {
        let context = match MixerContext::new() {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let raw = unsafe { CreateMixerDevice(device_id, spec_pointer(spec)) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Mixer {
            raw,
            _context: context,
            _marker: PhantomData,
        });
    }

    /// Create a memory-only mixer that is rendered with `generate`.
    #[doc(alias = "MIX_CreateMixer")]
    pub fn create_memory(spec: Option<&crate::AudioSpec>) -> Result<Mixer, Error> {
        let context = match MixerContext::new() {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let raw = unsafe { CreateMixer(spec_pointer(spec)) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Mixer {
            raw,
            _context: context,
            _marker: PhantomData,
        });
    }

    /// Get the raw mixer pointer.
    pub fn raw(&self) -> *mut MIX_Mixer {
        return self.raw;
    }

    /// Get the audio format used by this mixer.
    #[doc(alias = "MIX_GetMixerFormat")]
    pub fn format(&self) -> Result<crate::AudioSpec, Error> {
        let mut spec = crate::AudioSpec {
            format: crate::AudioFormat::UNKNOWN,
            channels: 0,
            freq: 0,
        };
        let ok = unsafe { GetMixerFormat(self.raw, &mut spec) };
        if !ok {
            return Err(get_error());
        }
        return Ok(spec);
    }

    /// Set the master gain of this mixer.
    #[doc(alias = "MIX_SetMixerGain")]
    pub fn set_gain(&self, gain: f32) -> Result<(), Error> {
        return bool_result(unsafe { SetMixerGain(self.raw, gain) });
    }

    /// Get the master gain of this mixer.
    #[doc(alias = "MIX_GetMixerGain")]
    pub fn gain(&self) -> f32 {
        return unsafe { GetMixerGain(self.raw) };
    }

    /// Set the master frequency ratio of this mixer.
    #[doc(alias = "MIX_SetMixerFrequencyRatio")]
    pub fn set_frequency_ratio(&self, ratio: f32) -> Result<(), Error> {
        return bool_result(unsafe { SetMixerFrequencyRatio(self.raw, ratio) });
    }

    /// Get the master frequency ratio of this mixer.
    #[doc(alias = "MIX_GetMixerFrequencyRatio")]
    pub fn frequency_ratio(&self) -> f32 {
        return unsafe { GetMixerFrequencyRatio(self.raw) };
    }

    /// Lock the mixer for thread-safe access.
    #[doc(alias = "MIX_LockMixer")]
    pub fn lock(&self) -> MixerLock<'_> {
        unsafe {
            LockMixer(self.raw);
        }
        return MixerLock { mixer: self };
    }

    /// Create a new track owned by this mixer.
    #[doc(alias = "MIX_CreateTrack")]
    pub fn create_track(&self) -> Result<Track<'_>, Error> {
        let raw = unsafe { CreateTrack(self.raw) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Track::from_raw(raw));
    }

    /// Create a new group owned by this mixer.
    #[doc(alias = "MIX_CreateGroup")]
    pub fn create_group(&self) -> Result<Group<'_>, Error> {
        let raw = unsafe { CreateGroup(self.raw) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Group::from_raw(raw));
    }

    /// Load audio from an SDL IOStream.
    #[doc(alias = "MIX_LoadAudio_IO")]
    pub fn load_audio_io(&self, io: &IOStream<'_>, predecode: bool) -> Result<Audio, Error> {
        let raw = unsafe { LoadAudio_IO(self.raw, io.raw(), predecode, false) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Audio::from_raw(raw));
    }

    /// Load audio from a file path.
    #[doc(alias = "MIX_LoadAudio")]
    pub fn load_audio<P: AsRef<Path>>(&self, path: P, predecode: bool) -> Result<Audio, Error> {
        let c_path = match path_to_cstring(path.as_ref()) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let raw = unsafe { LoadAudio(self.raw, c_path.as_ptr(), predecode) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Audio::from_raw(raw));
    }

    /// Load raw PCM audio data from a byte slice.
    #[doc(alias = "MIX_LoadRawAudio")]
    pub fn load_raw_audio(&self, data: &[u8], spec: &crate::AudioSpec) -> Result<Audio, Error> {
        let raw = unsafe {
            LoadRawAudio(
                self.raw,
                data.as_ptr() as *mut crate::c_void,
                data.len(),
                spec as *const crate::AudioSpec as *mut crate::AudioSpec,
            )
        };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Audio::from_raw(raw));
    }

    /// Load raw PCM audio from an SDL IOStream.
    #[doc(alias = "MIX_LoadRawAudio_IO")]
    pub fn load_raw_audio_io(
        &self,
        io: &IOStream<'_>,
        spec: &crate::AudioSpec,
    ) -> Result<Audio, Error> {
        let raw = unsafe {
            LoadRawAudio_IO(
                self.raw,
                io.raw(),
                spec as *const crate::AudioSpec as *mut crate::AudioSpec,
                false,
            )
        };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Audio::from_raw(raw));
    }

    /// Create a generated sine-wave audio source.
    #[doc(alias = "MIX_CreateSineWaveAudio")]
    pub fn create_sine_wave(&self, hz: i32, amplitude: f32, ms: i64) -> Result<Audio, Error> {
        let raw = unsafe { CreateSineWaveAudio(self.raw, hz, amplitude, ms) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(Audio::from_raw(raw));
    }

    /// Play audio once on a temporary track.
    #[doc(alias = "MIX_PlayAudio")]
    pub fn play_audio(&self, audio: &Audio) -> Result<(), Error> {
        return bool_result(unsafe { PlayAudio(self.raw, audio.raw()) });
    }

    /// Stop all tracks on this mixer.
    #[doc(alias = "MIX_StopAllTracks")]
    pub fn stop_all(&self, fade_out_ms: i64) -> Result<(), Error> {
        return bool_result(unsafe { StopAllTracks(self.raw, fade_out_ms) });
    }

    /// Pause all tracks on this mixer.
    #[doc(alias = "MIX_PauseAllTracks")]
    pub fn pause_all(&self) -> Result<(), Error> {
        return bool_result(unsafe { PauseAllTracks(self.raw) });
    }

    /// Resume all paused tracks on this mixer.
    #[doc(alias = "MIX_ResumeAllTracks")]
    pub fn resume_all(&self) -> Result<(), Error> {
        return bool_result(unsafe { ResumeAllTracks(self.raw) });
    }

    /// Stop all tracks with a tag.
    #[doc(alias = "MIX_StopTag")]
    pub fn stop_tag(&self, tag: &str, fade_out_ms: i64) -> Result<(), Error> {
        let c_tag = match to_cstring(tag) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        return bool_result(unsafe { StopTag(self.raw, c_tag.as_ptr(), fade_out_ms) });
    }

    /// Pause all tracks with a tag.
    #[doc(alias = "MIX_PauseTag")]
    pub fn pause_tag(&self, tag: &str) -> Result<(), Error> {
        let c_tag = match to_cstring(tag) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        return bool_result(unsafe { PauseTag(self.raw, c_tag.as_ptr()) });
    }

    /// Resume all tracks with a tag.
    #[doc(alias = "MIX_ResumeTag")]
    pub fn resume_tag(&self, tag: &str) -> Result<(), Error> {
        let c_tag = match to_cstring(tag) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        return bool_result(unsafe { ResumeTag(self.raw, c_tag.as_ptr()) });
    }

    /// Set the gain for all tracks with a tag.
    #[doc(alias = "MIX_SetTagGain")]
    pub fn set_tag_gain(&self, tag: &str, gain: f32) -> Result<(), Error> {
        let c_tag = match to_cstring(tag) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        return bool_result(unsafe { SetTagGain(self.raw, c_tag.as_ptr(), gain) });
    }

    /// Play all tracks with a tag.
    #[doc(alias = "MIX_PlayTag")]
    pub fn play_tag(&self, tag: &str, options: Option<&Properties>) -> Result<(), Error> {
        let c_tag = match to_cstring(tag) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let props = match options {
            Some(value) => value.raw(),
            None => crate::PropertiesID(0),
        };
        return bool_result(unsafe { PlayTag(self.raw, c_tag.as_ptr(), props) });
    }

    /// Get raw pointers to all tracks carrying a tag.
    #[doc(alias = "MIX_GetTaggedTracks")]
    pub fn tagged_tracks(&self, tag: &str) -> Result<Vec<*mut MIX_Track>, Error> {
        let c_tag = match to_cstring(tag) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let mut count: c_int = 0;
        let ptr = unsafe { GetTaggedTracks(self.raw, c_tag.as_ptr(), &mut count) };
        if ptr.is_null() {
            return Ok(Vec::new());
        }
        if count <= 0 {
            unsafe {
                crate::sdl3_stdinc::free(ptr as *mut crate::c_void);
            }
            return Ok(Vec::new());
        }
        let mut result: Vec<*mut MIX_Track> = Vec::with_capacity(count as usize);
        let mut index: isize = 0;
        while index < count as isize {
            let track = unsafe { *ptr.offset(index) };
            if !track.is_null() {
                result.push(track);
            }
            index += 1;
        }
        unsafe {
            crate::sdl3_stdinc::free(ptr as *mut crate::c_void);
        }
        return Ok(result);
    }

    /// Get the properties associated with this mixer.
    #[doc(alias = "MIX_GetMixerProperties")]
    pub fn properties(&self) -> Properties {
        let id = unsafe { GetMixerProperties(self.raw) };
        return Properties::const_from_ll(id);
    }

    /// Render mixed audio into a byte buffer (memory-only mixers).
    #[doc(alias = "MIX_Generate")]
    pub fn generate(&self, buffer: &mut [u8]) -> i32 {
        let mut len = buffer.len();
        if len > i32::MAX as usize {
            len = i32::MAX as usize;
        }
        return unsafe {
            Generate(
                self.raw,
                buffer.as_mut_ptr() as *mut crate::c_void,
                len as c_int,
            )
        };
    }
}

impl Drop for Mixer {
    fn drop(&mut self) {
        unsafe {
            DestroyMixer(self.raw);
        }
        return;
    }
}

/// RAII guard for a locked mixer.
pub struct MixerLock<'a> {
    mixer: &'a Mixer,
}

impl Drop for MixerLock<'_> {
    fn drop(&mut self) {
        unsafe {
            UnlockMixer(self.mixer.raw);
        }
        return;
    }
}

/// Loaded audio data that can be assigned to tracks.
pub struct Audio {
    raw: *mut MIX_Audio,
    _marker: PhantomData<*mut ()>,
}

impl Audio {
    pub(crate) fn from_raw(raw: *mut MIX_Audio) -> Audio {
        return Audio {
            raw,
            _marker: PhantomData,
        };
    }

    /// Get the raw audio pointer.
    pub fn raw(&self) -> *mut MIX_Audio {
        return self.raw;
    }

    /// Get the total duration in sample frames.
    #[doc(alias = "MIX_GetAudioDuration")]
    pub fn duration(&self) -> i64 {
        return unsafe { GetAudioDuration(self.raw) } as i64;
    }

    /// Get the audio format.
    #[doc(alias = "MIX_GetAudioFormat")]
    pub fn format(&self) -> Result<crate::AudioSpec, Error> {
        let mut spec = crate::AudioSpec {
            format: crate::AudioFormat::UNKNOWN,
            channels: 0,
            freq: 0,
        };
        let ok = unsafe { GetAudioFormat(self.raw, &mut spec) };
        if !ok {
            return Err(get_error());
        }
        return Ok(spec);
    }

    /// Convert milliseconds to sample frames for this audio.
    #[doc(alias = "MIX_AudioMSToFrames")]
    pub fn ms_to_frames(&self, ms: i64) -> i64 {
        return unsafe { AudioMSToFrames(self.raw, ms) } as i64;
    }

    /// Convert sample frames to milliseconds for this audio.
    #[doc(alias = "MIX_AudioFramesToMS")]
    pub fn frames_to_ms(&self, frames: i64) -> i64 {
        return unsafe { AudioFramesToMS(self.raw, frames) } as i64;
    }

    /// Get the properties associated with this audio.
    #[doc(alias = "MIX_GetAudioProperties")]
    pub fn properties(&self) -> Properties {
        let id = unsafe { GetAudioProperties(self.raw) };
        return Properties::const_from_ll(id);
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        unsafe {
            DestroyAudio(self.raw);
        }
        return;
    }
}

/// A track on a mixer.
pub struct Track<'mixer> {
    raw: *mut MIX_Track,
    _marker: PhantomData<&'mixer Mixer>,
}

impl<'mixer> Track<'mixer> {
    pub(crate) fn from_raw(raw: *mut MIX_Track) -> Track<'mixer> {
        return Track {
            raw,
            _marker: PhantomData,
        };
    }

    /// Get the raw track pointer.
    pub fn raw(&self) -> *mut MIX_Track {
        return self.raw;
    }

    /// Assign audio to this track.
    #[doc(alias = "MIX_SetTrackAudio")]
    pub fn set_audio(&self, audio: &Audio) -> Result<(), Error> {
        return bool_result(unsafe { SetTrackAudio(self.raw, audio.raw()) });
    }

    /// Remove the audio assigned to this track.
    #[doc(alias = "MIX_SetTrackAudio")]
    pub fn clear_audio(&self) -> Result<(), Error> {
        return bool_result(unsafe { SetTrackAudio(self.raw, ptr::null_mut()) });
    }

    /// Start or restart this track with default options.
    #[doc(alias = "MIX_PlayTrack")]
    pub fn play(&self) -> Result<(), Error> {
        return bool_result(unsafe { PlayTrack(self.raw, crate::PropertiesID(0)) });
    }

    /// Start or restart this track with explicit options.
    #[doc(alias = "MIX_PlayTrack")]
    pub fn play_with_options(&self, options: &Properties) -> Result<(), Error> {
        return bool_result(unsafe { PlayTrack(self.raw, options.raw()) });
    }

    /// Stop this track with an optional fade-out in sample frames.
    #[doc(alias = "MIX_StopTrack")]
    pub fn stop(&self, fade_out_frames: i64) -> Result<(), Error> {
        return bool_result(unsafe { StopTrack(self.raw, fade_out_frames) });
    }

    /// Pause this track.
    #[doc(alias = "MIX_PauseTrack")]
    pub fn pause(&self) -> Result<(), Error> {
        return bool_result(unsafe { PauseTrack(self.raw) });
    }

    /// Resume this track.
    #[doc(alias = "MIX_ResumeTrack")]
    pub fn resume(&self) -> Result<(), Error> {
        return bool_result(unsafe { ResumeTrack(self.raw) });
    }

    /// Return true if this track is playing.
    #[doc(alias = "MIX_TrackPlaying")]
    pub fn is_playing(&self) -> bool {
        return unsafe { TrackPlaying(self.raw) };
    }

    /// Return true if this track is paused.
    #[doc(alias = "MIX_TrackPaused")]
    pub fn is_paused(&self) -> bool {
        return unsafe { TrackPaused(self.raw) };
    }

    /// Set the gain of this track.
    #[doc(alias = "MIX_SetTrackGain")]
    pub fn set_gain(&self, gain: f32) -> Result<(), Error> {
        return bool_result(unsafe { SetTrackGain(self.raw, gain) });
    }

    /// Get the gain of this track.
    #[doc(alias = "MIX_GetTrackGain")]
    pub fn gain(&self) -> f32 {
        return unsafe { GetTrackGain(self.raw) };
    }

    /// Set the number of additional loops for this track.
    #[doc(alias = "MIX_SetTrackLoops")]
    pub fn set_loops(&self, loops: i32) -> Result<(), Error> {
        return bool_result(unsafe { SetTrackLoops(self.raw, loops) });
    }

    /// Get the loop count of this track.
    #[doc(alias = "MIX_GetTrackLoops")]
    pub fn loops(&self) -> i32 {
        return unsafe { GetTrackLoops(self.raw) };
    }

    /// Set the playback position in sample frames.
    #[doc(alias = "MIX_SetTrackPlaybackPosition")]
    pub fn set_playback_position(&self, frames: i64) -> Result<(), Error> {
        return bool_result(unsafe { SetTrackPlaybackPosition(self.raw, frames) });
    }

    /// Get the playback position in sample frames.
    #[doc(alias = "MIX_GetTrackPlaybackPosition")]
    pub fn playback_position(&self) -> i64 {
        return unsafe { GetTrackPlaybackPosition(self.raw) } as i64;
    }

    /// Get the number of remaining sample frames.
    #[doc(alias = "MIX_GetTrackRemaining")]
    pub fn remaining(&self) -> i64 {
        return unsafe { GetTrackRemaining(self.raw) } as i64;
    }

    /// Get the number of frames in the current fade.
    #[doc(alias = "MIX_GetTrackFadeFrames")]
    pub fn fade_frames(&self) -> i64 {
        return unsafe { GetTrackFadeFrames(self.raw) } as i64;
    }

    /// Convert milliseconds to sample frames for this track.
    #[doc(alias = "MIX_TrackMSToFrames")]
    pub fn ms_to_frames(&self, ms: i64) -> i64 {
        return unsafe { TrackMSToFrames(self.raw, ms) } as i64;
    }

    /// Convert sample frames to milliseconds for this track.
    #[doc(alias = "MIX_TrackFramesToMS")]
    pub fn frames_to_ms(&self, frames: i64) -> i64 {
        return unsafe { TrackFramesToMS(self.raw, frames) } as i64;
    }

    /// Set the 3D position of this track.
    #[doc(alias = "MIX_SetTrack3DPosition")]
    pub fn set_3d_position(&self, position: Point3D) -> Result<(), Error> {
        let mut c_position = position;
        return bool_result(unsafe { SetTrack3DPosition(self.raw, &mut c_position) });
    }

    /// Get the 3D position of this track.
    #[doc(alias = "MIX_GetTrack3DPosition")]
    pub fn get_3d_position(&self) -> Result<Point3D, Error> {
        let mut position = Point3D {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        let ok = unsafe { GetTrack3DPosition(self.raw, &mut position) };
        if !ok {
            return Err(get_error());
        }
        return Ok(position);
    }

    /// Force stereo output with optional left/right gains.
    #[doc(alias = "MIX_SetTrackStereo")]
    pub fn set_stereo(&self, gains: Option<StereoGains>) -> Result<(), Error> {
        match gains {
            Some(value) => {
                let mut c_gains = value;
                return bool_result(unsafe { SetTrackStereo(self.raw, &mut c_gains) });
            }
            None => {
                return bool_result(unsafe { SetTrackStereo(self.raw, ptr::null_mut()) });
            }
        }
    }

    /// Set the frequency ratio of this track.
    #[doc(alias = "MIX_SetTrackFrequencyRatio")]
    pub fn set_frequency_ratio(&self, ratio: f32) -> Result<(), Error> {
        return bool_result(unsafe { SetTrackFrequencyRatio(self.raw, ratio) });
    }

    /// Get the frequency ratio of this track.
    #[doc(alias = "MIX_GetTrackFrequencyRatio")]
    pub fn frequency_ratio(&self) -> f32 {
        return unsafe { GetTrackFrequencyRatio(self.raw) };
    }

    /// Set the output channel map of this track.
    #[doc(alias = "MIX_SetTrackOutputChannelMap")]
    pub fn set_output_channel_map(&self, map: &[i32]) -> Result<(), Error> {
        if map.is_empty() {
            return bool_result(unsafe { SetTrackOutputChannelMap(self.raw, ptr::null_mut(), 0) });
        }
        let count = match i32::try_from(map.len()) {
            Ok(value) => value,
            Err(_) => return Err(Error(String::from("channel map too large"))),
        };
        return bool_result(unsafe {
            SetTrackOutputChannelMap(self.raw, map.as_ptr() as *mut c_int, count)
        });
    }

    /// Get the properties associated with this track.
    #[doc(alias = "MIX_GetTrackProperties")]
    pub fn properties(&self) -> Properties {
        let id = unsafe { GetTrackProperties(self.raw) };
        return Properties::const_from_ll(id);
    }

    /// Get the raw audio pointer currently assigned to this track.
    #[doc(alias = "MIX_GetTrackAudio")]
    pub fn audio_raw(&self) -> *mut MIX_Audio {
        return unsafe { GetTrackAudio(self.raw) };
    }

    /// Get the raw audio stream pointer of this track.
    #[doc(alias = "MIX_GetTrackAudioStream")]
    pub fn audio_stream_raw(&self) -> *mut crate::AudioStream {
        return unsafe { GetTrackAudioStream(self.raw) };
    }

    /// Get the raw parent mixer pointer of this track.
    #[doc(alias = "MIX_GetTrackMixer")]
    pub fn mixer_raw(&self) -> *mut MIX_Mixer {
        return unsafe { GetTrackMixer(self.raw) };
    }

    /// Set an SDL audio stream as input for this track.
    ///
    /// # Safety
    ///
    /// `stream` must remain valid for as long as the track uses it.
    #[doc(alias = "MIX_SetTrackAudioStream")]
    pub unsafe fn set_audio_stream(&self, stream: *mut crate::AudioStream) -> Result<(), Error> {
        return bool_result(unsafe { SetTrackAudioStream(self.raw, stream) });
    }

    /// Set an SDL IOStream as encoded input for this track.
    #[doc(alias = "MIX_SetTrackIOStream")]
    pub fn set_iostream(&self, io: &IOStream<'_>) -> Result<(), Error> {
        return bool_result(unsafe { SetTrackIOStream(self.raw, io.raw(), false) });
    }

    /// Set an SDL IOStream as raw PCM input for this track.
    #[doc(alias = "MIX_SetTrackRawIOStream")]
    pub fn set_raw_iostream(
        &self,
        io: &IOStream<'_>,
        spec: &crate::AudioSpec,
    ) -> Result<(), Error> {
        return bool_result(unsafe {
            SetTrackRawIOStream(
                self.raw,
                io.raw(),
                spec as *const crate::AudioSpec as *mut crate::AudioSpec,
                false,
            )
        });
    }

    /// Add a tag to this track.
    #[doc(alias = "MIX_TagTrack")]
    pub fn tag(&self, tag: &str) -> Result<(), Error> {
        let c_tag = match to_cstring(tag) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        return bool_result(unsafe { TagTrack(self.raw, c_tag.as_ptr()) });
    }

    /// Remove one tag or all tags from this track.
    #[doc(alias = "MIX_UntagTrack")]
    pub fn untag(&self, tag: Option<&str>) -> Result<(), Error> {
        match tag {
            Some(value) => {
                let c_tag = match to_cstring(value) {
                    Ok(c_value) => c_value,
                    Err(error) => return Err(error),
                };
                unsafe {
                    UntagTrack(self.raw, c_tag.as_ptr());
                }
                return Ok(());
            }
            None => {
                unsafe {
                    UntagTrack(self.raw, ptr::null());
                }
                return Ok(());
            }
        }
    }

    /// Get all tags associated with this track.
    #[doc(alias = "MIX_GetTrackTags")]
    pub fn tags(&self) -> Vec<String> {
        let mut count: c_int = 0;
        let tags_ptr = unsafe { GetTrackTags(self.raw, &mut count) };
        if tags_ptr.is_null() {
            return Vec::new();
        }
        if count <= 0 {
            unsafe {
                crate::sdl3_stdinc::free(tags_ptr as *mut crate::c_void);
            }
            return Vec::new();
        }
        let mut result: Vec<String> = Vec::with_capacity(count as usize);
        let mut index: isize = 0;
        while index < count as isize {
            let tag = unsafe { *tags_ptr.offset(index) };
            if !tag.is_null() {
                let c_tag = unsafe { CStr::from_ptr(tag) };
                let text = match c_tag.to_str() {
                    Ok(value) => Some(value),
                    Err(_) => None,
                };
                match text {
                    Some(value) => result.push(String::from(value)),
                    None => {}
                }
            }
            index += 1;
        }
        unsafe {
            crate::sdl3_stdinc::free(tags_ptr as *mut crate::c_void);
        }
        return result;
    }
}

impl Drop for Track<'_> {
    fn drop(&mut self) {
        unsafe {
            DestroyTrack(self.raw);
        }
        return;
    }
}

/// A group used to organize tracks on a mixer.
pub struct Group<'mixer> {
    raw: *mut MIX_Group,
    _marker: PhantomData<&'mixer Mixer>,
}

impl<'mixer> Group<'mixer> {
    pub(crate) fn from_raw(raw: *mut MIX_Group) -> Group<'mixer> {
        return Group {
            raw,
            _marker: PhantomData,
        };
    }

    /// Get the raw group pointer.
    pub fn raw(&self) -> *mut MIX_Group {
        return self.raw;
    }

    /// Assign a track to this group.
    #[doc(alias = "MIX_SetTrackGroup")]
    pub fn assign_track(&self, track: &Track<'_>) -> Result<(), Error> {
        return bool_result(unsafe { SetTrackGroup(track.raw(), self.raw) });
    }

    /// Remove a track from any group.
    #[doc(alias = "MIX_SetTrackGroup")]
    pub fn remove_track(&self, track: &Track<'_>) -> Result<(), Error> {
        return bool_result(unsafe { SetTrackGroup(track.raw(), ptr::null_mut()) });
    }

    /// Get the properties associated with this group.
    #[doc(alias = "MIX_GetGroupProperties")]
    pub fn properties(&self) -> Properties {
        let id = unsafe { GetGroupProperties(self.raw) };
        return Properties::const_from_ll(id);
    }
}

impl Drop for Group<'_> {
    fn drop(&mut self) {
        unsafe {
            DestroyGroup(self.raw);
        }
        return;
    }
}

#[cfg(test)]
mod mixer_safe_test {
    use super::*;

    #[test]
    fn test_safe_mixer_types_compile() {
        let gains = StereoGains::default();
        assert_eq!(gains.left, 0.0, "got/want default left");
        assert_eq!(gains.right, 0.0, "got/want default right");
        let point = Point3D::default();
        assert_eq!(point.x, 0.0, "got/want default x");
        assert_eq!(point.y, 0.0, "got/want default y");
        assert_eq!(point.z, 0.0, "got/want default z");
        assert_eq!(
            core::mem::size_of::<MixerContext>(),
            0,
            "got/want context size"
        );
        assert!(core::mem::size_of::<Mixer>() > 0, "mixer is non-zero sized");
        assert!(core::mem::size_of::<Audio>() > 0, "audio is non-zero sized");
        assert!(
            core::mem::size_of::<Track<'static>>() > 0,
            "track is non-zero sized"
        );
        assert_eq!(DURATION_UNKNOWN, -1, "got/want duration unknown");
        assert_eq!(DURATION_INFINITE, -2, "got/want duration infinite");
        return;
    }

    #[test]
    fn test_to_cstring_rejects_nul() {
        let ok = to_cstring("ok");
        match ok {
            Ok(value) => assert_eq!(value.as_bytes(), b"ok", "got/want CString bytes"),
            Err(error) => panic!("valid string must convert: {}", error),
        }
        let bad = to_cstring("bad\0tag");
        assert!(bad.is_err(), "NUL string returns an error");
        return;
    }
}
