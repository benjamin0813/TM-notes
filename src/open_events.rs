use eframe::egui;
use std::path::PathBuf;

#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use std::{
        collections::VecDeque,
        ffi::{c_char, c_void, CStr},
        sync::{Mutex, OnceLock},
    };
    type Id = *mut c_void;
    static FILES: OnceLock<Mutex<VecDeque<PathBuf>>> = OnceLock::new();
    static INSTALLED: OnceLock<()> = OnceLock::new();
    static CONTEXT: OnceLock<egui::Context> = OnceLock::new();

    #[link(name = "objc")]
    extern "C" {
        fn objc_getClass(name: *const c_char) -> Id;
        fn sel_registerName(name: *const c_char) -> Id;
        fn objc_allocateClassPair(superclass: Id, name: *const c_char, extra: usize) -> Id;
        fn objc_registerClassPair(cls: Id);
        fn class_addMethod(cls: Id, sel: Id, imp: *const c_void, types: *const c_char) -> bool;
        fn objc_msgSend();
    }
    #[link(name = "Foundation", kind = "framework")]
    extern "C" {}
    fn sel(name: &'static [u8]) -> Id {
        unsafe { sel_registerName(name.as_ptr().cast()) }
    }
    fn cls(name: &'static [u8]) -> Id {
        unsafe { objc_getClass(name.as_ptr().cast()) }
    }
    unsafe fn send0(obj: Id, selector: &'static [u8]) -> Id {
        let f: unsafe extern "C" fn(Id, Id) -> Id = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(selector))
    }
    unsafe fn indexed(obj: Id, index: isize) -> Id {
        let f: unsafe extern "C" fn(Id, Id, isize) -> Id =
            std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(b"descriptorAtIndex:\0"), index)
    }
    unsafe fn count(obj: Id) -> isize {
        let f: unsafe extern "C" fn(Id, Id) -> isize =
            std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(b"numberOfItems\0"))
    }
    unsafe extern "C" fn receive(_this: Id, _cmd: Id, event: Id, _reply: Id) {
        let get: unsafe extern "C" fn(Id, Id, u32) -> Id =
            std::mem::transmute(objc_msgSend as *const ());
        let list = get(event, sel(b"paramDescriptorForKeyword:\0"), 0x2d2d2d2d);
        if list.is_null() {
            return;
        }
        for i in 1..=count(list) {
            let descriptor = indexed(list, i);
            let url = send0(descriptor, b"fileURLValue\0");
            let path = if url.is_null() {
                send0(descriptor, b"stringValue\0")
            } else {
                send0(url, b"path\0")
            };
            if path.is_null() {
                continue;
            }
            let utf8 = send0(path, b"UTF8String\0") as *const c_char;
            if utf8.is_null() {
                continue;
            }
            let value = CStr::from_ptr(utf8).to_string_lossy().into_owned();
            FILES
                .get_or_init(Default::default)
                .lock()
                .unwrap()
                .push_back(PathBuf::from(value));
        }
        if let Some(ctx) = CONTEXT.get() {
            ctx.request_repaint();
        }
    }
    pub fn install(ctx: egui::Context) {
        let _ = CONTEXT.set(ctx);
        INSTALLED.get_or_init(|| unsafe {
            let class = objc_allocateClassPair(
                cls(b"NSObject\0"),
                b"TMNotesOpenHandler\0".as_ptr().cast(),
                0,
            );
            if class.is_null() {
                return;
            }
            let selector = sel(b"handleOpenDocuments:withReplyEvent:\0");
            class_addMethod(
                class,
                selector,
                receive as *const c_void,
                b"v@:@@\0".as_ptr().cast(),
            );
            objc_registerClassPair(class);
            let handler = send0(class, b"new\0");
            let manager = send0(cls(b"NSAppleEventManager\0"), b"sharedAppleEventManager\0");
            let set: unsafe extern "C" fn(Id, Id, Id, Id, u32, u32) =
                std::mem::transmute(objc_msgSend as *const ());
            set(
                manager,
                sel(b"setEventHandler:andSelector:forEventClass:andEventID:\0"),
                handler,
                selector,
                0x61657674,
                0x6f646f63,
            );
        });
    }
    pub fn take() -> Option<PathBuf> {
        FILES.get().and_then(|q| q.lock().ok()?.pop_front())
    }
}
pub fn install(ctx: egui::Context) {
    #[cfg(target_os = "macos")]
    mac::install(ctx);
    #[cfg(not(target_os = "macos"))]
    let _ = ctx;
}
pub fn take() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        mac::take()
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}
