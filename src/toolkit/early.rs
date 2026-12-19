// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo Gomes
// Copyright (C) 2026 Ivanilton Santos

//! Waiting for GTK 3 to load, for what has to be in place before its first
//! window or file chooser: client-side title bars and COSMIC's file chooser.
//!
//! When GIO loads this library before GTK 3, as in a Python application
//! (PyGObject opens the display through GDK and loads GTK after it), GDK 3 is
//! already there. GObject then calls back as each class sets up an interface
//! (`g_type_add_interface_check`): the first `GtkWindow` class to do so comes
//! before any window exists, and the first `GtkFileChooserDialog` class before
//! any file chooser dialog.

use std::ffi::{c_char, c_void, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use crate::log;
use crate::platform::ffi::{GBoolean, GType, Library};

const WINDOW_TYPE_NAME: &CStr = c"GtkWindow";
const FILE_CHOOSER_DIALOG_TYPE_NAME: &CStr = c"GtkFileChooserDialog";

type AddInterfaceCheck = extern "C" fn(*mut c_void, extern "C" fn(*mut c_void, *mut c_void));

/// GObject's type functions, for the interface check below.
struct TypeQueries {
    from_name: extern "C" fn(*const c_char) -> GType,
    is_a: extern "C" fn(GType, GType) -> GBoolean,
}

static TYPE_QUERIES: OnceLock<TypeQueries> = OnceLock::new();
/// The interface check is added once.
static WAITING_FOR_GTK: AtomicBool = AtomicBool::new(false);
/// The first `GtkWindow` class tries once, whatever comes of it.
static TRIED_WITH_WINDOW: AtomicBool = AtomicBool::new(false);
/// The same for the first `GtkFileChooserDialog` class.
static TRIED_WITH_CHOOSER: AtomicBool = AtomicBool::new(false);

pub(crate) unsafe fn install_when_gtk_loads(gdk: &Library) {
    if WAITING_FOR_GTK.swap(true, Ordering::Relaxed) {
        return;
    }
    let (Some(from_name), Some(is_a), Some(add_check)) = (
        gdk.symbol(c"g_type_from_name"),
        gdk.symbol(c"g_type_is_a"),
        gdk.symbol::<AddInterfaceCheck>(c"g_type_add_interface_check"),
    ) else {
        return;
    };
    if TYPE_QUERIES.set(TypeQueries { from_name, is_a }).is_err() {
        return;
    }
    add_check(ptr::null_mut(), on_interface_ready);
    log!("GTK 3 is not loaded yet, waiting for its first window class");
}

/// `GTypeInterface`: the interface's type and the type of the class that
/// implements it.
#[repr(C)]
struct TypeInterface {
    interface_type: GType,
    instance_type: GType,
}

impl TypeQueries {
    /// Types are found by name, never by `gtk_*_get_type`, which could be the
    /// call still registering them.
    fn is(&self, instance_type: GType, name: &CStr) -> bool {
        let kind = (self.from_name)(name.as_ptr());
        kind != 0 && (self.is_a)(instance_type, kind) != 0
    }
}

/// Every class's interface setup: cheap until the classes above come, then
/// nothing.
extern "C" fn on_interface_ready(_data: *mut c_void, interface: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        if TRIED_WITH_WINDOW.load(Ordering::Relaxed) && TRIED_WITH_CHOOSER.load(Ordering::Relaxed) {
            return;
        }
        let (Some(queries), Some(interface)) = (
            TYPE_QUERIES.get(),
            interface.cast::<TypeInterface>().as_ref(),
        ) else {
            return;
        };
        let instance_type = interface.instance_type;
        if !TRIED_WITH_WINDOW.load(Ordering::Relaxed)
            && queries.is(instance_type, WINDOW_TYPE_NAME)
            && !TRIED_WITH_WINDOW.swap(true, Ordering::Relaxed)
        {
            crate::adapt_gtk(true);
        }
        if !TRIED_WITH_CHOOSER.load(Ordering::Relaxed)
            && queries.is(instance_type, FILE_CHOOSER_DIALOG_TYPE_NAME)
            && !TRIED_WITH_CHOOSER.swap(true, Ordering::Relaxed)
        {
            crate::adapt_gtk(true);
        }
    }));
}
