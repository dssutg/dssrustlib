// Endpoint, accuracy and flux callback/timing tests are preserved with the same vectors.

use crate::ease::{ease, Ease, EaseFloat};
use crate::ease_inverse::ease_inverse;
use crate::flux::{flux_init, flux_stop, flux_to, flux_tween_time_left, flux_update, Flux_Map};
use crate::half::f16;

const ALL_EASES: [Ease; 31] = [
    Ease::Linear,
    Ease::Quadratic_In,
    Ease::Quadratic_Out,
    Ease::Quadratic_In_Out,
    Ease::Cubic_In,
    Ease::Cubic_Out,
    Ease::Cubic_In_Out,
    Ease::Quartic_In,
    Ease::Quartic_Out,
    Ease::Quartic_In_Out,
    Ease::Quintic_In,
    Ease::Quintic_Out,
    Ease::Quintic_In_Out,
    Ease::Sine_In,
    Ease::Sine_Out,
    Ease::Sine_In_Out,
    Ease::Circular_In,
    Ease::Circular_Out,
    Ease::Circular_In_Out,
    Ease::Exponential_In,
    Ease::Exponential_Out,
    Ease::Exponential_In_Out,
    Ease::Elastic_In,
    Ease::Elastic_Out,
    Ease::Elastic_In_Out,
    Ease::Back_In,
    Ease::Back_Out,
    Ease::Back_In_Out,
    Ease::Bounce_In,
    Ease::Bounce_Out,
    Ease::Bounce_In_Out,
];

fn is_non_invertible(kind: Ease) -> bool {
    match kind {
        Ease::Elastic_In => return true,
        Ease::Elastic_Out => return true,
        Ease::Elastic_In_Out => return true,
        Ease::Back_In => return true,
        Ease::Back_Out => return true,
        Ease::Back_In_Out => return true,
        Ease::Bounce_In => return true,
        Ease::Bounce_Out => return true,
        Ease::Bounce_In_Out => return true,
        Ease::Linear => return false,
        Ease::Quadratic_In => return false,
        Ease::Quadratic_Out => return false,
        Ease::Quadratic_In_Out => return false,
        Ease::Cubic_In => return false,
        Ease::Cubic_Out => return false,
        Ease::Cubic_In_Out => return false,
        Ease::Quartic_In => return false,
        Ease::Quartic_Out => return false,
        Ease::Quartic_In_Out => return false,
        Ease::Quintic_In => return false,
        Ease::Quintic_Out => return false,
        Ease::Quintic_In_Out => return false,
        Ease::Sine_In => return false,
        Ease::Sine_Out => return false,
        Ease::Sine_In_Out => return false,
        Ease::Circular_In => return false,
        Ease::Circular_Out => return false,
        Ease::Circular_In_Out => return false,
        Ease::Exponential_In => return false,
        Ease::Exponential_Out => return false,
        Ease::Exponential_In_Out => return false,
    }
}

fn endpoints_generic<T: EaseFloat>() {
    for i in 0..ALL_EASES.len() {
        let kind: Ease = ALL_EASES[i];
        for j in 0..2 {
            let p: T = T::from_f64(j as f64);
            let got: T = ease(kind, p);
            assert!(
                got == p,
                "{:?}({}) = {}, want {}",
                kind,
                p.to_f64(),
                got.to_f64(),
                p.to_f64()
            );
            if !is_non_invertible(kind) {
                let inv: T = ease_inverse(kind, p);
                assert!(
                    inv == p,
                    "{:?}_inverse({}) = {}, want {}",
                    kind,
                    p.to_f64(),
                    inv.to_f64(),
                    p.to_f64()
                );
            }
        }
    }
    return;
}

#[test]
fn test_endpoints() {
    endpoints_generic::<f16>();
    endpoints_generic::<f32>();
    endpoints_generic::<f64>();
    return;
}

struct Case {
    kind: Ease,
    inverse: bool,
    p: f64,
    want: f64,
}

fn check_cases_generic<T: EaseFloat>(cases: &[Case], tolerance: f64) {
    for i in 0..cases.len() {
        let c = &cases[i];
        let p: T = T::from_f64(c.p);
        let got: f64;
        if c.inverse {
            got = ease_inverse(c.kind, p).to_f64();
        } else {
            got = ease(c.kind, p).to_f64();
        }
        assert!(
            (got - c.want).abs() <= tolerance,
            "{:?}{}({}) = {}, want {}",
            c.kind,
            if c.inverse { "_inverse" } else { "" },
            c.p,
            got,
            c.want
        );
    }
    return;
}

#[test]
fn test_accuracy() {
    let f64_cases: [Case; 8] = [
        Case {
            kind: Ease::Bounce_Out,
            inverse: false,
            p: 0.9486783622955235,
            want: 0.9730188646431964,
        },
        Case {
            kind: Ease::Bounce_In,
            inverse: false,
            p: 0.031,
            want: 0.0231012,
        },
        Case {
            kind: Ease::Bounce_In_Out,
            inverse: false,
            p: 0.9999999999990004,
            want: 0.9999999999989204,
        },
        Case {
            kind: Ease::Circular_In,
            inverse: false,
            p: 0.9999999899999996,
            want: 0.9998585786414058,
        },
        Case {
            kind: Ease::Circular_Out,
            inverse: true,
            p: 0.9999999899999996,
            want: 0.9998585786414058,
        },
        Case {
            kind: Ease::Sine_In,
            inverse: true,
            p: 1.0000000000000006e-12,
            want: 9.003163161571813e-07,
        },
        Case {
            kind: Ease::Sine_In_Out,
            inverse: true,
            p: 1.0000000000000006e-12,
            want: 6.366197723676876e-07,
        },
        Case {
            kind: Ease::Circular_In_Out,
            inverse: true,
            p: 1.0000000000000006e-12,
            want: 9.999999999995002e-07,
        },
    ];
    check_cases_generic::<f64>(&f64_cases, 2.0 / ((1u64 << 52) as f64));

    let f32_cases: [Case; 7] = [
        Case {
            kind: Ease::Bounce_Out,
            inverse: false,
            p: 0.834,
            want: 0.9150036966130062,
        },
        Case {
            kind: Ease::Bounce_In,
            inverse: false,
            p: 0.166,
            want: 0.08499629606404349,
        },
        Case {
            kind: Ease::Elastic_Out,
            inverse: false,
            p: 0.077754684,
            want: 1.0099059356525761,
        },
        Case {
            kind: Ease::Elastic_In,
            inverse: false,
            p: 0.933,
            want: 0.12648664914202226,
        },
        Case {
            kind: Ease::Sine_In,
            inverse: true,
            p: 1.0000003e-08,
            want: 9.003164341177676e-05,
        },
        Case {
            kind: Ease::Sine_In_Out,
            inverse: true,
            p: 1.0000003e-08,
            want: 6.366198563088817e-05,
        },
        Case {
            kind: Ease::Circular_In_Out,
            inverse: true,
            p: 1.0000003e-08,
            want: 0.0001000000125188017,
        },
    ];
    check_cases_generic::<f32>(&f32_cases, 1.0 / ((1u64 << 23) as f64));

    let f16_cases: [Case; 6] = [
        Case {
            kind: Ease::Bounce_In,
            inverse: false,
            p: 0.122,
            want: 0.04002686361691958,
        },
        Case {
            kind: Ease::Bounce_Out,
            inverse: false,
            p: 0.878,
            want: 0.9598783899872587,
        },
        Case {
            kind: Ease::Elastic_Out,
            inverse: false,
            p: 0.065,
            want: 0.8464010432810187,
        },
        Case {
            kind: Ease::Cubic_In_Out,
            inverse: true,
            p: 1e-07,
            want: 0.00310039267962539,
        },
        Case {
            kind: Ease::Quartic_In_Out,
            inverse: true,
            p: 2e-07,
            want: 0.012227223281822557,
        },
        Case {
            kind: Ease::Quintic_In_Out,
            inverse: true,
            p: 2e-07,
            want: 0.025683622336206652,
        },
    ];
    check_cases_generic::<f16>(&f16_cases, 1.0 / ((1u64 << 10) as f64));
    return;
}

#[test]
fn test_flux_delay() {
    let mut m: Flux_Map<f64> = flux_init(8);
    let mut a: f64 = 0.0;
    let mut b: f64 = 0.0;
    let ap: *mut f64 = &mut a;
    let bp: *mut f64 = &mut b;
    let _ = flux_to(
        &mut m,
        ap,
        1.0,
        Ease::Linear,
        std::time::Duration::from_secs(1),
        0.25,
    );
    let _ = flux_to(
        &mut m,
        bp,
        1.0,
        Ease::Linear,
        std::time::Duration::from_secs(1),
        1.0,
    );
    flux_update(&mut m, 1.0);
    assert!(a == 0.75);
    assert!(b == 0.0);
    flux_update(&mut m, 0.25);
    assert!(a == 1.0);
    assert!(b == 0.25);
    assert!(m.values.len() == 1);
    crate::flux::flux_destroy(m);
    return;
}

#[test]
fn test_flux_time_left() {
    let mut m: Flux_Map<f64> = flux_init(8);
    let mut v: f64 = 0.0;
    let vp: *mut f64 = &mut v;
    let _ = flux_to(
        &mut m,
        vp,
        1.0,
        Ease::Linear,
        std::time::Duration::from_secs(2),
        0.5,
    );
    assert!(flux_tween_time_left(&m, vp) == 2.5);
    flux_update(&mut m, 1.0);
    assert!(flux_tween_time_left(&m, vp) == 1.5);
    flux_update(&mut m, 1.5);
    assert!(flux_tween_time_left(&m, vp) == 0.0);
    crate::flux::flux_destroy(m);
    return;
}

#[test]
fn test_flux_goal() {
    let mut m: Flux_Map<f32> = flux_init(8);
    let mut vs: [f32; 3] = [1000.0, 1.0, -3.7];
    let goals: [f32; 3] = [0.001, 1e-8, 12.9];
    for i in 0..3 {
        let ptr: *mut f32 = &mut vs[i];
        let _ = flux_to(
            &mut m,
            ptr,
            goals[i],
            Ease::Linear,
            std::time::Duration::from_secs(1),
            0.0,
        );
    }
    flux_update(&mut m, 1.0);
    for i in 0..3 {
        assert!(vs[i] == goals[i]);
    }
    crate::flux::flux_destroy(m);
    return;
}

struct Restart_State {
    value: f64,
    restarts: i32,
}

fn on_complete_restart(flux: &mut Flux_Map<f64>, data: *mut ()) {
    unsafe {
        let s: *mut Restart_State = data as *mut Restart_State;
        (*s).restarts += 1;
        let value_ptr: *mut f64 = &mut (*s).value;
        let _ = flux_to(
            flux,
            value_ptr,
            0.0,
            Ease::Linear,
            std::time::Duration::from_secs(1),
            0.0,
        );
    }
    return;
}

#[test]
fn test_flux_restart_from_on_complete() {
    let mut m: Flux_Map<f64> = flux_init(8);
    let mut s = Restart_State {
        value: 0.0,
        restarts: 0,
    };
    let sp: *mut Restart_State = &mut s;
    let vp: *mut f64 = &mut s.value;
    {
        let tween = flux_to(
            &mut m,
            vp,
            1.0,
            Ease::Linear,
            std::time::Duration::from_secs(1),
            0.0,
        );
        tween.data = sp as *mut ();
        tween.on_complete = Some(on_complete_restart);
    }
    flux_update(&mut m, 1.0);
    assert!(s.value == 1.0);
    assert!(s.restarts == 1);
    assert!(m.values.len() == 1);
    flux_update(&mut m, 0.5);
    assert!(s.value == 0.5);
    flux_update(&mut m, 0.5);
    assert!(s.value == 0.0);
    assert!(s.restarts == 1);
    assert!(m.values.len() == 0);
    crate::flux::flux_destroy(m);
    return;
}

fn on_start_adds_tweens(flux: &mut Flux_Map<f64>, data: *mut ()) {
    unsafe {
        let vs: *mut [f64; 64] = data as *mut [f64; 64];
        for i in 1..64 {
            let ptr: *mut f64 = &mut (*vs)[i];
            let _ = flux_to(
                flux,
                ptr,
                1.0,
                Ease::Linear,
                std::time::Duration::from_secs(1),
                0.0,
            );
        }
    }
    return;
}

#[test]
fn test_flux_callback_adds_tweens() {
    let mut m: Flux_Map<f64> = flux_init(1);
    let mut vs: [f64; 64] = [0.0; 64];
    let vsp: *mut [f64; 64] = &mut vs;
    let v0: *mut f64 = &mut vs[0];
    {
        let tween = flux_to(
            &mut m,
            v0,
            1.0,
            Ease::Linear,
            std::time::Duration::from_secs(1),
            0.0,
        );
        tween.data = vsp as *mut ();
        tween.on_start = Some(on_start_adds_tweens);
    }
    flux_update(&mut m, 0.5);
    assert!(m.values.len() == 64);
    assert!(vs[0] == 0.5);
    match m.values.get(&(v0 as usize)) {
        Some(tween) => assert!(tween.progress == 0.5),
        None => panic!("tween for vs[0] missing"),
    }
    let mut started: i32 = 0;
    for i in 1..64 {
        let key: usize = (&vs[i] as *const f64) as usize;
        match m.values.get(&key) {
            Some(tween) => {
                if tween.inited {
                    started += 1;
                }
            }
            None => {}
        }
    }
    assert!(started == 0);
    flux_update(&mut m, 0.5);
    assert!(m.values.len() == 63);
    assert!(vs[0] == 1.0);
    let mut halfway: i32 = 0;
    for i in 1..64 {
        if vs[i] == 0.5 {
            halfway += 1;
        }
    }
    assert!(halfway == 63);
    crate::flux::flux_destroy(m);
    return;
}

struct Change_State {
    value: f64,
    other: f64,
    completes: i32,
}

fn on_update_retarget(flux: &mut Flux_Map<f64>, data: *mut ()) {
    unsafe {
        let s: *mut Change_State = data as *mut Change_State;
        let ptr: *mut f64 = &mut (*s).value;
        let _ = flux_to(
            flux,
            ptr,
            0.0,
            Ease::Linear,
            std::time::Duration::from_secs(1),
            0.0,
        );
    }
    return;
}

fn on_update_stop(flux: &mut Flux_Map<f64>, data: *mut ()) {
    unsafe {
        let s: *mut Change_State = data as *mut Change_State;
        let ptr: *mut f64 = &mut (*s).value;
        let _ = flux_stop(flux, ptr);
    }
    return;
}

fn on_complete_change(_flux: &mut Flux_Map<f64>, data: *mut ()) {
    unsafe {
        let s: *mut Change_State = data as *mut Change_State;
        (*s).completes += 1;
    }
    return;
}

fn on_start_clear(flux: &mut Flux_Map<f64>, _data: *mut ()) {
    crate::flux::flux_clear(flux);
    return;
}

#[test]
fn test_flux_callback_changes() {
    {
        let mut m: Flux_Map<f64> = flux_init(8);
        let mut s = Change_State {
            value: 0.0,
            other: 0.0,
            completes: 0,
        };
        let sp: *mut Change_State = &mut s;
        let vp: *mut f64 = &mut s.value;
        {
            let tween = flux_to(
                &mut m,
                vp,
                1.0,
                Ease::Linear,
                std::time::Duration::from_secs(1),
                0.0,
            );
            tween.data = sp as *mut ();
            tween.on_update = Some(on_update_retarget);
        }
        flux_update(&mut m, 1.0);
        assert!(s.value == 1.0);
        assert!(m.values.len() == 1);
        flux_update(&mut m, 0.5);
        assert!(s.value == 0.5);
        crate::flux::flux_destroy(m);
    }
    {
        let mut m: Flux_Map<f64> = flux_init(8);
        let mut s = Change_State {
            value: 0.0,
            other: 0.0,
            completes: 0,
        };
        let sp: *mut Change_State = &mut s;
        let vp: *mut f64 = &mut s.value;
        {
            let tween = flux_to(
                &mut m,
                vp,
                1.0,
                Ease::Linear,
                std::time::Duration::from_secs(1),
                0.0,
            );
            tween.data = sp as *mut ();
            tween.on_update = Some(on_update_stop);
            tween.on_complete = Some(on_complete_change);
        }
        flux_update(&mut m, 1.0);
        assert!(s.value == 1.0);
        assert!(s.completes == 0);
        assert!(m.values.len() == 0);
        crate::flux::flux_destroy(m);
    }
    {
        let mut m: Flux_Map<f64> = flux_init(8);
        let mut s = Change_State {
            value: 0.0,
            other: 0.0,
            completes: 0,
        };
        let sp: *mut Change_State = &mut s;
        let vp: *mut f64 = &mut s.value;
        let op: *mut f64 = &mut s.other;
        {
            let tween = flux_to(
                &mut m,
                vp,
                1.0,
                Ease::Linear,
                std::time::Duration::from_secs(1),
                0.0,
            );
            tween.data = sp as *mut ();
            tween.on_start = Some(on_start_clear);
        }
        let _ = flux_to(
            &mut m,
            op,
            1.0,
            Ease::Linear,
            std::time::Duration::from_secs(1),
            0.0,
        );
        flux_update(&mut m, 0.5);
        assert!(s.value == 0.0);
        assert!(m.values.len() == 0);
        crate::flux::flux_destroy(m);
    }
    return;
}
