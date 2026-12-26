use crate::*;

/// SDL struct `Mixer`.
#[repr(C)]
pub struct Mixer {
    _private: [u8; 0],
}

/// SDL struct `Audio`.
#[repr(C)]
pub struct Audio {
    _private: [u8; 0],
}

/// SDL struct `Track`.
#[repr(C)]
pub struct Track {
    _private: [u8; 0],
}

/// SDL struct `Group`.
#[repr(C)]
pub struct Group {
    _private: [u8; 0],
}

/// SDL struct `StereoGains`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StereoGains {
    /// Field `left`.
    pub left: f32,
    /// Field `left`.
    pub right: f32,
}

/// SDL struct `Point3D`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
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
    Option<unsafe extern "C" fn(userdata: *mut c_void, track: *mut Track)>;

/// Callback type `TrackMixCallback`.
pub type TrackMixCallback = Option<
    unsafe extern "C" fn(
        userdata: *mut c_void,
        track: *mut Track,
        spec: *mut crate::AudioSpec,
        pcm: *mut f32,
        samples: c_int,
    ),
>;

/// Callback type `GroupMixCallback`.
pub type GroupMixCallback = Option<
    unsafe extern "C" fn(
        userdata: *mut c_void,
        group: *mut Group,
        spec: *mut crate::AudioSpec,
        pcm: *mut f32,
        samples: c_int,
    ),
>;

/// Callback type `PostMixCallback`.
pub type PostMixCallback = Option<
    unsafe extern "C" fn(
        userdata: *mut c_void,
        mixer: *mut Mixer,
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
    ) -> *mut Mixer;
    /// SDL C binding `MIX_CreateMixer`.
    #[link_name = "MIX_CreateMixer"]
    pub fn CreateMixer(spec: *mut crate::AudioSpec) -> *mut Mixer;
    /// SDL C binding `MIX_DestroyMixer`.
    #[link_name = "MIX_DestroyMixer"]
    pub fn DestroyMixer(mixer: *mut Mixer);
    /// SDL C binding `MIX_GetMixerProperties`.
    #[link_name = "MIX_GetMixerProperties"]
    pub fn GetMixerProperties(mixer: *mut Mixer) -> crate::PropertiesID;
    /// SDL C binding `MIX_GetMixerFormat`.
    #[link_name = "MIX_GetMixerFormat"]
    pub fn GetMixerFormat(mixer: *mut Mixer, spec: *mut crate::AudioSpec) -> bool;
    /// SDL C binding `MIX_LockMixer`.
    #[link_name = "MIX_LockMixer"]
    pub fn LockMixer(mixer: *mut Mixer);
    /// SDL C binding `MIX_UnlockMixer`.
    #[link_name = "MIX_UnlockMixer"]
    pub fn UnlockMixer(mixer: *mut Mixer);
    /// SDL C binding `MIX_LoadAudio_IO`.
    #[link_name = "MIX_LoadAudio_IO"]
    pub fn LoadAudio_IO(
        mixer: *mut Mixer,
        io: *mut crate::IOStream,
        predecode: bool,
        closeio: bool,
    ) -> *mut Audio;
    /// SDL C binding `MIX_LoadAudio`.
    #[link_name = "MIX_LoadAudio"]
    pub fn LoadAudio(mixer: *mut Mixer, path: *const c_char, predecode: bool) -> *mut Audio;
    /// SDL C binding `MIX_LoadAudioNoCopy`.
    #[link_name = "MIX_LoadAudioNoCopy"]
    pub fn LoadAudioNoCopy(
        mixer: *mut Mixer,
        data: *mut c_void,
        datalen: usize,
        free_when_done: bool,
    ) -> *mut Audio;
    /// SDL C binding `MIX_LoadAudioWithProperties`.
    #[link_name = "MIX_LoadAudioWithProperties"]
    pub fn LoadAudioWithProperties(props: crate::PropertiesID) -> *mut Audio;
    /// SDL C binding `MIX_LoadRawAudio_IO`.
    #[link_name = "MIX_LoadRawAudio_IO"]
    pub fn LoadRawAudio_IO(
        mixer: *mut Mixer,
        io: *mut crate::IOStream,
        spec: *mut crate::AudioSpec,
        closeio: bool,
    ) -> *mut Audio;
    /// SDL C binding `MIX_LoadRawAudio`.
    #[link_name = "MIX_LoadRawAudio"]
    pub fn LoadRawAudio(
        mixer: *mut Mixer,
        data: *mut c_void,
        datalen: usize,
        spec: *mut crate::AudioSpec,
    ) -> *mut Audio;
    /// SDL C binding `MIX_LoadRawAudioNoCopy`.
    #[link_name = "MIX_LoadRawAudioNoCopy"]
    pub fn LoadRawAudioNoCopy(
        mixer: *mut Mixer,
        data: *mut c_void,
        datalen: usize,
        spec: *mut crate::AudioSpec,
        free_when_done: bool,
    ) -> *mut Audio;
    /// SDL C binding `MIX_CreateSineWaveAudio`.
    #[link_name = "MIX_CreateSineWaveAudio"]
    pub fn CreateSineWaveAudio(
        mixer: *mut Mixer,
        hz: c_int,
        amplitude: f32,
        ms: crate::Sint64,
    ) -> *mut Audio;
    /// SDL C binding `MIX_GetAudioProperties`.
    #[link_name = "MIX_GetAudioProperties"]
    pub fn GetAudioProperties(audio: *mut Audio) -> crate::PropertiesID;
    /// SDL C binding `MIX_GetAudioDuration`.
    #[link_name = "MIX_GetAudioDuration"]
    pub fn GetAudioDuration(audio: *mut Audio) -> crate::Sint64;
    /// SDL C binding `MIX_GetAudioFormat`.
    #[link_name = "MIX_GetAudioFormat"]
    pub fn GetAudioFormat(audio: *mut Audio, spec: *mut crate::AudioSpec) -> bool;
    /// SDL C binding `MIX_DestroyAudio`.
    #[link_name = "MIX_DestroyAudio"]
    pub fn DestroyAudio(audio: *mut Audio);
    /// SDL C binding `MIX_CreateTrack`.
    #[link_name = "MIX_CreateTrack"]
    pub fn CreateTrack(mixer: *mut Mixer) -> *mut Track;
    /// SDL C binding `MIX_DestroyTrack`.
    #[link_name = "MIX_DestroyTrack"]
    pub fn DestroyTrack(track: *mut Track);
    /// SDL C binding `MIX_GetTrackProperties`.
    #[link_name = "MIX_GetTrackProperties"]
    pub fn GetTrackProperties(track: *mut Track) -> crate::PropertiesID;
    /// SDL C binding `MIX_GetTrackMixer`.
    #[link_name = "MIX_GetTrackMixer"]
    pub fn GetTrackMixer(track: *mut Track) -> *mut Mixer;
    /// SDL C binding `MIX_SetTrackAudio`.
    #[link_name = "MIX_SetTrackAudio"]
    pub fn SetTrackAudio(track: *mut Track, audio: *mut Audio) -> bool;
    /// SDL C binding `MIX_SetTrackAudioStream`.
    #[link_name = "MIX_SetTrackAudioStream"]
    pub fn SetTrackAudioStream(track: *mut Track, stream: *mut crate::AudioStream) -> bool;
    /// SDL C binding `MIX_SetTrackIOStream`.
    #[link_name = "MIX_SetTrackIOStream"]
    pub fn SetTrackIOStream(track: *mut Track, io: *mut crate::IOStream, closeio: bool) -> bool;
    /// SDL C binding `MIX_SetTrackRawIOStream`.
    #[link_name = "MIX_SetTrackRawIOStream"]
    pub fn SetTrackRawIOStream(
        track: *mut Track,
        io: *mut crate::IOStream,
        spec: *mut crate::AudioSpec,
        closeio: bool,
    ) -> bool;
    /// SDL C binding `MIX_TagTrack`.
    #[link_name = "MIX_TagTrack"]
    pub fn TagTrack(track: *mut Track, tag: *const c_char) -> bool;
    /// SDL C binding `MIX_UntagTrack`.
    #[link_name = "MIX_UntagTrack"]
    pub fn UntagTrack(track: *mut Track, tag: *const c_char);
    /// SDL C binding `MIX_GetTrackTags`.
    #[link_name = "MIX_GetTrackTags"]
    pub fn GetTrackTags(track: *mut Track, count: *mut c_int) -> *mut *const c_char;
    /// SDL C binding `MIX_GetTaggedTracks`.
    #[link_name = "MIX_GetTaggedTracks"]
    pub fn GetTaggedTracks(
        mixer: *mut Mixer,
        tag: *const c_char,
        count: *mut c_int,
    ) -> *mut *mut Track;
    /// SDL C binding `MIX_SetTrackPlaybackPosition`.
    #[link_name = "MIX_SetTrackPlaybackPosition"]
    pub fn SetTrackPlaybackPosition(track: *mut Track, frames: crate::Sint64) -> bool;
    /// SDL C binding `MIX_GetTrackPlaybackPosition`.
    #[link_name = "MIX_GetTrackPlaybackPosition"]
    pub fn GetTrackPlaybackPosition(track: *mut Track) -> crate::Sint64;
    /// SDL C binding `MIX_GetTrackFadeFrames`.
    #[link_name = "MIX_GetTrackFadeFrames"]
    pub fn GetTrackFadeFrames(track: *mut Track) -> crate::Sint64;
    /// SDL C binding `MIX_GetTrackLoops`.
    #[link_name = "MIX_GetTrackLoops"]
    pub fn GetTrackLoops(track: *mut Track) -> c_int;
    /// SDL C binding `MIX_SetTrackLoops`.
    #[link_name = "MIX_SetTrackLoops"]
    pub fn SetTrackLoops(track: *mut Track, num_loops: c_int) -> bool;
    /// SDL C binding `MIX_GetTrackAudio`.
    #[link_name = "MIX_GetTrackAudio"]
    pub fn GetTrackAudio(track: *mut Track) -> *mut Audio;
    /// SDL C binding `MIX_GetTrackAudioStream`.
    #[link_name = "MIX_GetTrackAudioStream"]
    pub fn GetTrackAudioStream(track: *mut Track) -> *mut crate::AudioStream;
    /// SDL C binding `MIX_GetTrackRemaining`.
    #[link_name = "MIX_GetTrackRemaining"]
    pub fn GetTrackRemaining(track: *mut Track) -> crate::Sint64;
    /// SDL C binding `MIX_TrackMSToFrames`.
    #[link_name = "MIX_TrackMSToFrames"]
    pub fn TrackMSToFrames(track: *mut Track, ms: crate::Sint64) -> crate::Sint64;
    /// SDL C binding `MIX_TrackFramesToMS`.
    #[link_name = "MIX_TrackFramesToMS"]
    pub fn TrackFramesToMS(track: *mut Track, frames: crate::Sint64) -> crate::Sint64;
    /// SDL C binding `MIX_AudioMSToFrames`.
    #[link_name = "MIX_AudioMSToFrames"]
    pub fn AudioMSToFrames(audio: *mut Audio, ms: crate::Sint64) -> crate::Sint64;
    /// SDL C binding `MIX_AudioFramesToMS`.
    #[link_name = "MIX_AudioFramesToMS"]
    pub fn AudioFramesToMS(audio: *mut Audio, frames: crate::Sint64) -> crate::Sint64;
    /// SDL C binding `MIX_MSToFrames`.
    #[link_name = "MIX_MSToFrames"]
    pub fn MSToFrames(sample_rate: c_int, ms: crate::Sint64) -> crate::Sint64;
    /// SDL C binding `MIX_FramesToMS`.
    #[link_name = "MIX_FramesToMS"]
    pub fn FramesToMS(sample_rate: c_int, frames: crate::Sint64) -> crate::Sint64;
    /// SDL C binding `MIX_PlayTrack`.
    #[link_name = "MIX_PlayTrack"]
    pub fn PlayTrack(track: *mut Track, options: crate::PropertiesID) -> bool;
    /// SDL C binding `MIX_PlayTag`.
    #[link_name = "MIX_PlayTag"]
    pub fn PlayTag(mixer: *mut Mixer, tag: *const c_char, options: crate::PropertiesID) -> bool;
    /// SDL C binding `MIX_PlayAudio`.
    #[link_name = "MIX_PlayAudio"]
    pub fn PlayAudio(mixer: *mut Mixer, audio: *mut Audio) -> bool;
    /// SDL C binding `MIX_StopTrack`.
    #[link_name = "MIX_StopTrack"]
    pub fn StopTrack(track: *mut Track, fade_out_frames: crate::Sint64) -> bool;
    /// SDL C binding `MIX_StopAllTracks`.
    #[link_name = "MIX_StopAllTracks"]
    pub fn StopAllTracks(mixer: *mut Mixer, fade_out_ms: crate::Sint64) -> bool;
    /// SDL C binding `MIX_StopTag`.
    #[link_name = "MIX_StopTag"]
    pub fn StopTag(mixer: *mut Mixer, tag: *const c_char, fade_out_ms: crate::Sint64) -> bool;
    /// SDL C binding `MIX_PauseTrack`.
    #[link_name = "MIX_PauseTrack"]
    pub fn PauseTrack(track: *mut Track) -> bool;
    /// SDL C binding `MIX_PauseAllTracks`.
    #[link_name = "MIX_PauseAllTracks"]
    pub fn PauseAllTracks(mixer: *mut Mixer) -> bool;
    /// SDL C binding `MIX_PauseTag`.
    #[link_name = "MIX_PauseTag"]
    pub fn PauseTag(mixer: *mut Mixer, tag: *const c_char) -> bool;
    /// SDL C binding `MIX_ResumeTrack`.
    #[link_name = "MIX_ResumeTrack"]
    pub fn ResumeTrack(track: *mut Track) -> bool;
    /// SDL C binding `MIX_ResumeAllTracks`.
    #[link_name = "MIX_ResumeAllTracks"]
    pub fn ResumeAllTracks(mixer: *mut Mixer) -> bool;
    /// SDL C binding `MIX_ResumeTag`.
    #[link_name = "MIX_ResumeTag"]
    pub fn ResumeTag(mixer: *mut Mixer, tag: *const c_char) -> bool;
    /// SDL C binding `MIX_TrackPlaying`.
    #[link_name = "MIX_TrackPlaying"]
    pub fn TrackPlaying(track: *mut Track) -> bool;
    /// SDL C binding `MIX_TrackPaused`.
    #[link_name = "MIX_TrackPaused"]
    pub fn TrackPaused(track: *mut Track) -> bool;
    /// SDL C binding `MIX_SetMixerGain`.
    #[link_name = "MIX_SetMixerGain"]
    pub fn SetMixerGain(mixer: *mut Mixer, gain: f32) -> bool;
    /// SDL C binding `MIX_GetMixerGain`.
    #[link_name = "MIX_GetMixerGain"]
    pub fn GetMixerGain(mixer: *mut Mixer) -> f32;
    /// SDL C binding `MIX_SetTrackGain`.
    #[link_name = "MIX_SetTrackGain"]
    pub fn SetTrackGain(track: *mut Track, gain: f32) -> bool;
    /// SDL C binding `MIX_GetTrackGain`.
    #[link_name = "MIX_GetTrackGain"]
    pub fn GetTrackGain(track: *mut Track) -> f32;
    /// SDL C binding `MIX_SetTagGain`.
    #[link_name = "MIX_SetTagGain"]
    pub fn SetTagGain(mixer: *mut Mixer, tag: *const c_char, gain: f32) -> bool;
    /// SDL C binding `MIX_SetMixerFrequencyRatio`.
    #[link_name = "MIX_SetMixerFrequencyRatio"]
    pub fn SetMixerFrequencyRatio(mixer: *mut Mixer, ratio: f32) -> bool;
    /// SDL C binding `MIX_GetMixerFrequencyRatio`.
    #[link_name = "MIX_GetMixerFrequencyRatio"]
    pub fn GetMixerFrequencyRatio(mixer: *mut Mixer) -> f32;
    /// SDL C binding `MIX_SetTrackFrequencyRatio`.
    #[link_name = "MIX_SetTrackFrequencyRatio"]
    pub fn SetTrackFrequencyRatio(track: *mut Track, ratio: f32) -> bool;
    /// SDL C binding `MIX_GetTrackFrequencyRatio`.
    #[link_name = "MIX_GetTrackFrequencyRatio"]
    pub fn GetTrackFrequencyRatio(track: *mut Track) -> f32;
    /// SDL C binding `MIX_SetTrackOutputChannelMap`.
    #[link_name = "MIX_SetTrackOutputChannelMap"]
    pub fn SetTrackOutputChannelMap(track: *mut Track, chmap: *mut c_int, count: c_int) -> bool;
    /// SDL C binding `MIX_SetTrackStereo`.
    #[link_name = "MIX_SetTrackStereo"]
    pub fn SetTrackStereo(track: *mut Track, gains: *mut StereoGains) -> bool;
    /// SDL C binding `MIX_SetTrack3DPosition`.
    #[link_name = "MIX_SetTrack3DPosition"]
    pub fn SetTrack3DPosition(track: *mut Track, position: *mut Point3D) -> bool;
    /// SDL C binding `MIX_GetTrack3DPosition`.
    #[link_name = "MIX_GetTrack3DPosition"]
    pub fn GetTrack3DPosition(track: *mut Track, position: *mut Point3D) -> bool;
    /// SDL C binding `MIX_CreateGroup`.
    #[link_name = "MIX_CreateGroup"]
    pub fn CreateGroup(mixer: *mut Mixer) -> *mut Group;
    /// SDL C binding `MIX_DestroyGroup`.
    #[link_name = "MIX_DestroyGroup"]
    pub fn DestroyGroup(group: *mut Group);
    /// SDL C binding `MIX_GetGroupProperties`.
    #[link_name = "MIX_GetGroupProperties"]
    pub fn GetGroupProperties(group: *mut Group) -> crate::PropertiesID;
    /// SDL C binding `MIX_GetGroupMixer`.
    #[link_name = "MIX_GetGroupMixer"]
    pub fn GetGroupMixer(group: *mut Group) -> *mut Mixer;
    /// SDL C binding `MIX_SetTrackGroup`.
    #[link_name = "MIX_SetTrackGroup"]
    pub fn SetTrackGroup(track: *mut Track, group: *mut Group) -> bool;
    /// SDL C binding `MIX_SetTrackStoppedCallback`.
    #[link_name = "MIX_SetTrackStoppedCallback"]
    pub fn SetTrackStoppedCallback(
        track: *mut Track,
        cb: TrackStoppedCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `MIX_SetTrackRawCallback`.
    #[link_name = "MIX_SetTrackRawCallback"]
    pub fn SetTrackRawCallback(
        track: *mut Track,
        cb: TrackMixCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `MIX_SetTrackCookedCallback`.
    #[link_name = "MIX_SetTrackCookedCallback"]
    pub fn SetTrackCookedCallback(
        track: *mut Track,
        cb: TrackMixCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `MIX_SetGroupPostMixCallback`.
    #[link_name = "MIX_SetGroupPostMixCallback"]
    pub fn SetGroupPostMixCallback(
        group: *mut Group,
        cb: GroupMixCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `MIX_SetPostMixCallback`.
    #[link_name = "MIX_SetPostMixCallback"]
    pub fn SetPostMixCallback(
        mixer: *mut Mixer,
        cb: PostMixCallback,
        userdata: *mut c_void,
    ) -> bool;
    /// SDL C binding `MIX_Generate`.
    #[link_name = "MIX_Generate"]
    pub fn Generate(mixer: *mut Mixer, buffer: *mut c_void, buflen: c_int) -> c_int;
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
