//! macOS brightness keys via a CoreGraphics event tap.
//!
//! The brightness keys arrive as `NSSystemDefined` events (subtype 8, "aux control
//! buttons") with key codes `NX_KEYTYPE_BRIGHTNESS_UP` (2) and `_DOWN` (3). The tap
//! swallows exactly those and passes every other event through unchanged.

use std::ffi::c_void;

use anyhow::bail;
use core_foundation::{
    base::TCFType, boolean::CFBoolean, dictionary::CFDictionary, string::CFString,
};
use core_foundation_sys::{
    base::CFRelease,
    dictionary::CFDictionaryRef,
    mach_port::{CFMachPortCreateRunLoopSource, CFMachPortRef},
    runloop::{CFRunLoopAddSource, CFRunLoopGetMain, kCFRunLoopCommonModes},
};
use objc2::{Encoding, RefEncode, class, msg_send, rc::autoreleasepool, runtime::AnyObject};

use super::{FINE_STEP, KeyPress, STEP};

#[repr(C)]
#[derive(Clone, Copy)]
struct CGPoint {
    x: f64,
    y: f64,
}

/// Opaque `CGEvent`, typed so objc2 can check the `eventWithCGEvent:` signature.
#[repr(C)]
struct CGEvent {
    _private: [u8; 0],
}
// SAFETY: matches the Objective-C encoding of `CGEventRef` (`^{__CGEvent=}`).
unsafe impl RefEncode for CGEvent {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Encoding::Struct("__CGEvent", &[]));
}

type TapCallback =
    unsafe extern "C" fn(*mut c_void, u32, *mut CGEvent, *mut c_void) -> *mut CGEvent;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: TapCallback,
        user_info: *mut c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventGetLocation(event: *mut CGEvent) -> CGPoint;
    fn CGEventGetFlags(event: *mut CGEvent) -> u64;
    fn CGEventGetIntegerValueField(event: *mut CGEvent, field: u32) -> i64;
    fn CGGetDisplaysWithPoint(point: CGPoint, max: u32, displays: *mut u32, count: *mut u32)
    -> i32;
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> bool;
}

const K_CG_SESSION_EVENT_TAP: u32 = 1;
const K_CG_HEAD_INSERT_EVENT_TAP: u32 = 0;
const K_CG_EVENT_TAP_OPTION_DEFAULT: u32 = 0;
const NX_SYSDEFINED: u32 = 14;
const KEY_DOWN: u32 = 10;
const KEY_UP: u32 = 11;
const FIELD_KEYCODE: u32 = 9; // kCGKeyboardEventKeycode
/// Newer Apple keyboards (Apple silicon MacBooks, Magic Keyboard with Touch ID) send the
/// brightness keys as ordinary key events with these virtual key codes.
const KEYCODE_BRIGHTNESS_UP: i64 = 144;
const KEYCODE_BRIGHTNESS_DOWN: i64 = 145;
const TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const TAP_DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;
const NX_SUBTYPE_AUX_CONTROL_BUTTONS: i16 = 8;
const NX_KEYTYPE_BRIGHTNESS_UP: isize = 2;
const NX_KEYTYPE_BRIGHTNESS_DOWN: isize = 3;
const FLAG_SHIFT: u64 = 0x0002_0000;
const FLAG_OPTION: u64 = 0x0008_0000;

/// Whether the Accessibility permission (needed to modify input events) is granted.
pub fn is_trusted() -> bool {
    // SAFETY: plain C call.
    unsafe { AXIsProcessTrusted() }
}

/// Shows the system prompt that leads to System Settings › Privacy › Accessibility.
pub fn request_permission() {
    let key = CFString::new("AXTrustedCheckOptionPrompt");
    let options =
        CFDictionary::from_CFType_pairs(&[(key.as_CFType(), CFBoolean::true_value().as_CFType())]);
    // SAFETY: `options` is a valid CFDictionary for the duration of the call.
    unsafe {
        AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef());
    }
}

struct State {
    on_key: Box<dyn Fn(KeyPress) + Send + Sync>,
    port: CFMachPortRef,
}

/// A live event tap. It lives for the rest of the process (the state is leaked on purpose:
/// the C callback holds a pointer to it).
pub struct Tap;

impl Tap {
    pub fn install(on_key: impl Fn(KeyPress) + Send + Sync + 'static) -> anyhow::Result<Self> {
        let state = Box::into_raw(Box::new(State {
            on_key: Box::new(on_key),
            port: std::ptr::null_mut(),
        }));
        // SAFETY: FFI calls with valid arguments; `state` outlives the tap (never freed).
        unsafe {
            let port = CGEventTapCreate(
                K_CG_SESSION_EVENT_TAP,
                K_CG_HEAD_INSERT_EVENT_TAP,
                K_CG_EVENT_TAP_OPTION_DEFAULT,
                (1 << NX_SYSDEFINED) | (1 << KEY_DOWN) | (1 << KEY_UP),
                callback,
                state.cast(),
            );
            if port.is_null() {
                drop(Box::from_raw(state));
                bail!("CGEventTapCreate failed (is the Accessibility permission granted?)");
            }
            (*state).port = port;
            let source = CFMachPortCreateRunLoopSource(std::ptr::null(), port, 0);
            CFRunLoopAddSource(CFRunLoopGetMain(), source, kCFRunLoopCommonModes);
            CFRelease(source.cast());
            CGEventTapEnable(port, true);
        }
        log::info!("brightness keys: event tap installed");
        Ok(Tap)
    }
}

unsafe extern "C" fn callback(
    _proxy: *mut c_void,
    event_type: u32,
    event: *mut CGEvent,
    user_info: *mut c_void,
) -> *mut CGEvent {
    // SAFETY: `user_info` is the leaked `State` from `install`.
    let state = unsafe { &*user_info.cast::<State>() };

    // macOS disables slow taps; turn it back on.
    if event_type == TAP_DISABLED_BY_TIMEOUT || event_type == TAP_DISABLED_BY_USER_INPUT {
        // SAFETY: `port` is our live tap.
        unsafe { CGEventTapEnable(state.port, true) };
        return event;
    }
    if event.is_null() {
        return event;
    }

    // Newer keyboards: ordinary key events with the brightness key codes.
    if event_type == KEY_DOWN || event_type == KEY_UP {
        // SAFETY: `event` is a valid CGEvent for the duration of the callback.
        let code = unsafe { CGEventGetIntegerValueField(event, FIELD_KEYCODE) };
        let up = match code {
            KEYCODE_BRIGHTNESS_UP => true,
            KEYCODE_BRIGHTNESS_DOWN => false,
            _ => return event, // every other key passes through, unread
        };
        log::debug!(
            "brightness key (key code {code}, down={})",
            event_type == KEY_DOWN
        );
        if event_type == KEY_DOWN {
            // SAFETY: as above.
            unsafe { report(state, event, up) };
        }
        return std::ptr::null_mut();
    }

    if event_type != NX_SYSDEFINED {
        return event;
    }

    let (subtype, data1) = autoreleasepool(|_| {
        // SAFETY: `eventWithCGEvent:` takes a CGEventRef and returns an autoreleased NSEvent.
        unsafe {
            let ns: *mut AnyObject = msg_send![class!(NSEvent), eventWithCGEvent: event];
            if ns.is_null() {
                return (0i16, 0isize);
            }
            let subtype: i16 = msg_send![ns, subtype];
            let data1: isize = msg_send![ns, data1];
            (subtype, data1)
        }
    });
    if subtype != NX_SUBTYPE_AUX_CONTROL_BUTTONS {
        return event;
    }
    let key_code = (data1 & 0xFFFF_0000) >> 16;
    let key_state = (data1 & 0xFF00) >> 8; // 0xA = down, 0xB = up
    log::debug!("media/aux key {key_code} state {key_state:#x}");
    let up = match key_code {
        NX_KEYTYPE_BRIGHTNESS_UP => true,
        NX_KEYTYPE_BRIGHTNESS_DOWN => false,
        _ => return event,
    };

    if key_state == 0xA {
        // SAFETY: `event` is a valid CGEvent for the duration of the callback.
        unsafe { report(state, event, up) };
    }
    // Swallow both key-down and key-up so the system doesn't change brightness too.
    std::ptr::null_mut()
}

/// Reports one press for the display under the pointer.
///
/// # Safety
/// `event` must be a valid CGEvent.
unsafe fn report(state: &State, event: *mut CGEvent, up: bool) {
    // SAFETY: guaranteed by the caller.
    let (flags, point) = unsafe { (CGEventGetFlags(event), CGEventGetLocation(event)) };
    let fine = flags & FLAG_SHIFT != 0 && flags & FLAG_OPTION != 0;
    let step = if fine { FINE_STEP } else { STEP };
    let mut id = 0u32;
    let mut count = 0u32;
    // SAFETY: out-pointers are valid for one display id.
    let found = unsafe { CGGetDisplaysWithPoint(point, 1, &mut id, &mut count) } == 0 && count > 0;
    log::debug!(
        "brightness {} on display {:?}",
        if up { "up" } else { "down" },
        found.then_some(id)
    );
    (state.on_key)(KeyPress {
        delta: if up { step } else { -step },
        display: found.then(|| format!("cg:{id}")),
    });
}
