//! Small dynamic tween collection driven by explicit update steps.
//! A [`Flux_Map`] is keyed by the address of the caller's target value, so retargeting the same variable replaces its tween instead of adding another. Updates are explicit: call [`flux_update`] once per frame with the elapsed seconds.

// Rust keeps that address-keyed design because the API is built around retargeting caller-owned variables in place; only the single write through the stored value pointer is `unsafe`.
use crate::ease::{ease, Ease, EaseFloat};
use std::collections::HashMap;
use std::time::Duration;

/// Callback invoked with the tween map and the tween's opaque `data` pointer.
pub type Flux_Callback<T> = fn(&mut Flux_Map<T>, *mut ());

/// One animated value inside a [`Flux_Map`].
pub struct Flux_Tween<T: EaseFloat> {
    /// Address of the target value written by each update.
    pub value: *mut T,
    /// Value captured when the tween first becomes active.
    pub start: T,
    /// Total change (`goal - start`) captured at init time.
    pub diff: T,
    /// Target value reached at completion.
    pub goal: T,
    /// Remaining delay in seconds.
    pub delay: f64,
    /// Total active duration.
    pub duration: Duration,
    /// Normalized progress, clamped by completion checks.
    pub progress: f64,
    /// Progress units per second (`1 / duration seconds`, or 0).
    pub rate: f64,
    /// Easing curve applied to progress.
    pub kind: Ease,
    /// Whether `start`, `diff`, `rate` and progress were initialized.
    pub inited: bool,
    /// Opaque callback payload; defaults to the target value pointer.
    pub data: *mut (),
    /// Callback invoked once when the tween starts.
    pub on_start: Option<Flux_Callback<T>>,
    /// Callback invoked after every value update.
    pub on_update: Option<Flux_Callback<T>>,
    /// Callback invoked once after the tween finishes and is removed.
    pub on_complete: Option<Flux_Callback<T>>,
}

/// Collection of active tweens keyed by target-value address.
pub struct Flux_Map<T: EaseFloat> {
    /// Active tweens indexed by the address of their target value.
    pub values: HashMap<usize, Flux_Tween<T>>,
    /// Scratch list of keys visited by the most recent update pass.
    pub keys_to_be_deleted: Vec<usize>,
}

/// Creates an empty tween map with capacity for `value_capacity` entries.
pub fn flux_init<T: EaseFloat>(value_capacity: usize) -> Flux_Map<T> {
    return Flux_Map {
        values: HashMap::with_capacity(value_capacity),
        keys_to_be_deleted: Vec::with_capacity(value_capacity),
    };
}

/// Drops a tween map.
pub fn flux_destroy<T: EaseFloat>(_flux: Flux_Map<T>) {
    return;
}

/// Removes every active tween from the map, stopping all animations.
pub fn flux_clear<T: EaseFloat>(flux: &mut Flux_Map<T>) {
    flux.values.clear();
    return;
}

/// Adds a tween for `value`, or replaces any existing tween on the same value.
/// Returns a mutable reference to the stored tween so callers can install callbacks or override its opaque `data` pointer.
pub fn flux_to<T: EaseFloat>(
    flux: &mut Flux_Map<T>,
    value: *mut T,
    goal: T,
    kind: Ease,
    duration: Duration,
    delay: f64,
) -> &mut Flux_Tween<T> {
    let key: usize = value as usize;
    let tween = Flux_Tween {
        value,
        start: T::from_f64(0.0),
        diff: T::from_f64(0.0),
        goal,
        delay,
        duration,
        progress: 0.0,
        rate: 0.0,
        kind,
        inited: false,
        data: value as *mut (),
        on_start: None,
        on_update: None,
        on_complete: None,
    };
    if flux.values.contains_key(&key) {
        let slot = match flux.values.get_mut(&key) {
            Some(found) => found,
            None => panic!("flux_to: existing tween disappeared"),
        };
        *slot = tween;
        return slot;
    }
    flux.values.insert(key, tween);
    let slot = match flux.values.get_mut(&key) {
        Some(found) => found,
        None => panic!("flux_to: inserted tween disappeared"),
    };
    return slot;
}

/// Initializes timing fields when a tween first becomes active.
pub fn flux_tween_init<T: EaseFloat>(tween: &mut Flux_Tween<T>, duration: Duration) {
    tween.inited = true;
    let current: T;
    unsafe {
        current = *tween.value;
    }
    tween.start = current;
    tween.diff = T::from_f64(tween.goal.to_f64() - current.to_f64());
    let seconds: f64 = duration.as_secs_f64();
    if duration > Duration::ZERO {
        tween.rate = 1.0 / seconds;
        tween.progress = 0.0;
    } else {
        tween.rate = 0.0;
        tween.progress = 1.0;
    }
    return;
}

fn take_value<T: EaseFloat>(tween: &Flux_Tween<T>) -> T {
    unsafe {
        return *tween.value;
    }
}

fn put_value<T: EaseFloat>(tween: &Flux_Tween<T>, value: T) {
    unsafe {
        *tween.value = value;
    }
    return;
}

/// Advances every tween by `dt` seconds, firing callbacks and removing completed tweens.
pub fn flux_update<T: EaseFloat>(flux: &mut Flux_Map<T>, dt: f64) {
    flux.keys_to_be_deleted.clear();
    let mut snapshot: Vec<usize> = Vec::with_capacity(flux.values.len());
    for key in flux.values.keys() {
        snapshot.push(*key);
    }
    for i in 0..snapshot.len() {
        flux.keys_to_be_deleted.push(snapshot[i]);
    }

    for i in 0..snapshot.len() {
        let key: usize = snapshot[i];
        if !flux.values.contains_key(&key) {
            continue;
        }
        let mut elapsed: f64 = dt;

        match flux.values.get_mut(&key) {
            Some(tween) => {
                if tween.delay > 0.0 {
                    if tween.delay > dt {
                        tween.delay -= dt;
                        continue;
                    }
                    elapsed = dt - tween.delay;
                    tween.delay = 0.0;
                }
            }
            None => continue,
        }

        let need_init: bool = match flux.values.get(&key) {
            Some(tween) => !tween.inited,
            None => continue,
        };
        if need_init {
            let duration: Duration;
            match flux.values.get_mut(&key) {
                Some(tween) => {
                    duration = tween.duration;
                    flux_tween_init(tween, duration);
                }
                None => continue,
            }
            let cb_opt: Option<Flux_Callback<T>>;
            let data: *mut ();
            match flux.values.get(&key) {
                Some(tween) => {
                    cb_opt = tween.on_start;
                    data = tween.data;
                }
                None => continue,
            }
            match cb_opt {
                Some(callback) => {
                    callback(flux, data);
                }
                None => {}
            }
            match flux.values.get(&key) {
                Some(tween) => {
                    if !tween.inited {
                        continue;
                    }
                }
                None => continue,
            }
        }

        let update_cb: Option<Flux_Callback<T>>;
        let update_data: *mut ();
        match flux.values.get_mut(&key) {
            Some(tween) => {
                tween.progress += tween.rate * elapsed;
                if tween.progress >= 1.0 {
                    let goal: T = tween.goal;
                    put_value(tween, goal);
                } else {
                    let eased: f64 = ease(tween.kind, tween.progress);
                    let value: T = T::from_f64(tween.start.to_f64() + tween.diff.to_f64() * eased);
                    put_value(tween, value);
                }
                update_cb = tween.on_update;
                update_data = tween.data;
            }
            None => continue,
        }

        match update_cb {
            Some(callback) => {
                callback(flux, update_data);
                match flux.values.get(&key) {
                    Some(tween) => {
                        if !tween.inited {
                            continue;
                        }
                    }
                    None => continue,
                }
            }
            None => {}
        }

        let complete: bool;
        let complete_cb: Option<Flux_Callback<T>>;
        let complete_data: *mut ();
        match flux.values.get(&key) {
            Some(tween) => {
                complete = tween.progress >= 1.0;
                complete_cb = tween.on_complete;
                complete_data = tween.data;
            }
            None => continue,
        }
        if complete {
            flux.values.remove(&key);
            match complete_cb {
                Some(callback) => {
                    callback(flux, complete_data);
                }
                None => {}
            }
        }
    }
    return;
}

/// Stops the tween keyed by `key`, returning whether one was removed.
pub fn flux_stop<T: EaseFloat>(flux: &mut Flux_Map<T>, key: *mut T) -> bool {
    let address: usize = key as usize;
    if flux.values.contains_key(&address) {
        flux.values.remove(&address);
        return true;
    }
    return false;
}

/// Remaining seconds for the tween keyed by `key`, or zero if absent.
pub fn flux_tween_time_left<T: EaseFloat>(flux: &Flux_Map<T>, key: *mut T) -> f64 {
    let address: usize = key as usize;
    match flux.values.get(&address) {
        Some(tween) => {
            let mut left: f64 = tween.delay;
            if left < 0.0 {
                left = 0.0;
            }
            if tween.duration > Duration::ZERO {
                left += (1.0 - tween.progress) * tween.duration.as_secs_f64();
            }
            return left;
        }
        None => return 0.0,
    }
}

// Reads the initial target value only through the same pointer contract as put_value; kept private so unsafe stays local to the flux module.
#[allow(dead_code)]
fn read_target<T: EaseFloat>(tween: &Flux_Tween<T>) -> T {
    return take_value(tween);
}
