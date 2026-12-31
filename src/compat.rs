//! Compatibility layer for non-Linux builds.
//!
//!

// input_absinfo, input_id, input_keymap_entry, uinput_abs_setup, uinput_setup input_event

// ff_envelope ff_condition_effect ff_trigger ff_replay

// EV_CNT INPUT_PROP_CNT REL_CNT ABS_CNT SW_CNT LED_CNT MSC_CNT FF_CNT SND_CNT

use std::mem;

use cfg_if::cfg_if;

cfg_if! {
    if #[cfg(any(
        target_os = "linux",
        target_os = "l4re",
        target_os = "android",
        target_os = "emscripten"
    ))] {
        pub(crate) use libc::{
            ff_condition_effect, ff_constant_effect, ff_envelope, ff_periodic_effect, ff_ramp_effect,
            ff_replay, ff_rumble_effect, ff_trigger, input_absinfo, input_event, input_id,
            input_keymap_entry, uinput_abs_setup, uinput_setup, ABS_CNT, EV_CNT, FF_CNT, INPUT_PROP_CNT,
            KEY_CNT, LED_CNT, MSC_CNT, REL_CNT, SND_CNT, SW_CNT, UINPUT_MAX_NAME_SIZE,
        };
    } else {
        mod non_linux;
        pub(crate) use non_linux::{
            ff_condition_effect, ff_constant_effect, ff_envelope, ff_periodic_effect, ff_ramp_effect,
            ff_replay, ff_rumble_effect, ff_trigger, input_absinfo, input_event, input_id,
            input_keymap_entry, uinput_abs_setup, uinput_setup, ABS_CNT, EV_CNT, FF_CNT, INPUT_PROP_CNT,
            KEY_CNT, LED_CNT, MSC_CNT, REL_CNT, SND_CNT, SW_CNT, UINPUT_MAX_NAME_SIZE,
        };
    }
}

/// A zeroed `input_event`. Its time fields can't be named, they depend on the target and on libc.
pub(crate) const EMPTY_EVENT: input_event =
    // SAFETY: input_event only has integer fields.
    unsafe { mem::transmute([0u8; mem::size_of::<input_event>()]) };

/// Size of the time at the start of `input_event`, before `type_`, `code` and `value`.
const EVENT_TIME_SIZE: usize = mem::size_of::<input_event>() - 8;

/// The time is a `timeval`, or two `c_ulong` on 32-bit targets with a 64-bit `time_t`.
const EVENT_TIME_IS_TIMEVAL: bool = EVENT_TIME_SIZE == mem::size_of::<libc::timeval>();

const _: () =
    assert!(EVENT_TIME_IS_TIMEVAL || EVENT_TIME_SIZE == mem::size_of::<[libc::c_ulong; 2]>());

pub(crate) fn event_time(event: &input_event) -> libc::timeval {
    let time: *const input_event = event;
    // SAFETY: the time comes first in the struct, its size tells which of the two types it is.
    unsafe {
        if EVENT_TIME_IS_TIMEVAL {
            time.cast::<libc::timeval>().read()
        } else {
            let [sec, usec] = time.cast::<[libc::c_ulong; 2]>().read();
            libc::timeval {
                tv_sec: sec as _,
                tv_usec: usec as _,
            }
        }
    }
}

pub(crate) fn set_event_time(event: &mut input_event, time: libc::timeval) {
    let event: *mut input_event = event;
    // SAFETY: as in event_time.
    unsafe {
        if EVENT_TIME_IS_TIMEVAL {
            event.cast::<libc::timeval>().write(time);
        } else {
            event
                .cast::<[libc::c_ulong; 2]>()
                .write([time.tv_sec as _, time.tv_usec as _]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_time_roundtrip() {
        let mut event = input_event {
            type_: 1,
            code: 2,
            value: 3,
            ..EMPTY_EVENT
        };
        let time = libc::timeval {
            tv_sec: 1_700_000_000,
            tv_usec: 999_999,
        };
        set_event_time(&mut event, time);
        assert_eq!(event_time(&event), time);
        // The kernel puts the seconds first, then the microseconds.
        #[cfg(target_os = "linux")]
        {
            #[cfg(target_arch = "sparc64")]
            type Usec = libc::c_uint;
            #[cfg(not(target_arch = "sparc64"))]
            type Usec = libc::c_ulong;
            let time = (&event as *const input_event).cast::<u8>();
            let sec = unsafe { time.cast::<libc::c_ulong>().read() };
            let usec = unsafe { time.add(EVENT_TIME_SIZE / 2).cast::<Usec>().read() };
            assert_eq!((sec, usec), (1_700_000_000, 999_999));
        }
        assert_eq!((event.type_, event.code, event.value), (1, 2, 3));
    }
}
