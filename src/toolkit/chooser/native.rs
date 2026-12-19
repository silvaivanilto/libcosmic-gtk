// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo Gomes
// Copyright (C) 2026 Ivanilton Santos

//! GTK 4: a `GtkFileChooserNative`, which asks the portal, in place of the
//! dialog.
//!
//! A `GtkFileChooserDialog` answers every `GtkFileChooser` call through its
//! delegate, its `GtkFileChooserWidget`. After an accept, the native chooser
//! becomes the delegate, and `gtk_file_chooser_get_file` and the rest return
//! what the portal returned.

use std::ffi::{c_char, c_int, c_uint, c_ulong, c_void};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;

use super::{Plan, Symbols, CHOOSERS, DESTROY_SIGNAL, KEEP_KEY, REDIRECT_KEY, RESPONSE_ACCEPT};
use crate::log;
use crate::platform::ffi::{resolve, GBoolean, Library};

const RESPONSE_SIGNAL: &std::ffi::CStr = c"response";

type ConnectObject =
    extern "C" fn(*mut c_void, *const c_char, *const c_void, *mut c_void, c_uint) -> c_ulong;

pub(super) struct Native {
    connect_object: ConnectObject,
    native_new: extern "C" fn(
        *const c_char,
        *mut c_void,
        c_int,
        *const c_char,
        *const c_char,
    ) -> *mut c_void,
    show: extern "C" fn(*mut c_void),
    hide: extern "C" fn(*mut c_void),
    set_modal: extern "C" fn(*mut c_void, GBoolean),
    get_visible: extern "C" fn(*mut c_void) -> GBoolean,
    set_select_multiple: extern "C" fn(*mut c_void, GBoolean),
    set_create_folders: extern "C" fn(*mut c_void, GBoolean),
    get_current_folder: extern "C" fn(*mut c_void) -> *mut c_void,
    set_current_folder: extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> GBoolean,
    set_current_name: extern "C" fn(*mut c_void, *const c_char),
    set_filter: extern "C" fn(*mut c_void, *mut c_void),
    add_filter: extern "C" fn(*mut c_void, *mut c_void),
    get_filters: extern "C" fn(*mut c_void) -> *mut c_void,
    n_items: extern "C" fn(*mut c_void) -> c_uint,
    get_item: extern "C" fn(*mut c_void, c_uint) -> *mut c_void,
}

/// A dialog sent to a native chooser: kept in its data, freed with it.
struct Redirect {
    native: *mut c_void,
    /// The dialog's own `GtkFileChooserWidget`, its delegate until an accept.
    widget: *mut c_void,
    accept: c_int,
    cancel: c_int,
    /// The native chooser answers for the dialog.
    swapped: bool,
}

impl Native {
    pub(super) unsafe fn load(library: &Library) -> Option<Self> {
        Some(Self {
            connect_object: resolve!(library, c"g_signal_connect_object"),
            native_new: resolve!(library, c"gtk_file_chooser_native_new"),
            show: resolve!(library, c"gtk_native_dialog_show"),
            hide: resolve!(library, c"gtk_native_dialog_hide"),
            set_modal: resolve!(library, c"gtk_native_dialog_set_modal"),
            get_visible: resolve!(library, c"gtk_native_dialog_get_visible"),
            set_select_multiple: resolve!(library, c"gtk_file_chooser_set_select_multiple"),
            set_create_folders: resolve!(library, c"gtk_file_chooser_set_create_folders"),
            get_current_folder: resolve!(library, c"gtk_file_chooser_get_current_folder"),
            set_current_folder: resolve!(library, c"gtk_file_chooser_set_current_folder"),
            set_current_name: resolve!(library, c"gtk_file_chooser_set_current_name"),
            set_filter: resolve!(library, c"gtk_file_chooser_set_filter"),
            add_filter: resolve!(library, c"gtk_file_chooser_add_filter"),
            get_filters: resolve!(library, c"gtk_file_chooser_get_filters"),
            n_items: resolve!(library, c"g_list_model_get_n_items"),
            get_item: resolve!(library, c"g_list_model_get_item"),
        })
    }

    pub(super) unsafe fn redirect(&self, symbols: &Symbols, dialog: *mut c_void) -> bool {
        let existing = (symbols.get_data)(dialog, REDIRECT_KEY.as_ptr()).cast::<Redirect>();
        if let Some(redirect) = existing.as_mut() {
            if (self.get_visible)(redirect.native) != 0 {
                return true;
            }
            if redirect.swapped {
                (symbols.set_qdata)(dialog, symbols.delegate_quark, redirect.widget);
                redirect.swapped = false;
            }
        }
        let widget = match existing.as_ref() {
            Some(redirect) => redirect.widget,
            None => (symbols.get_qdata)(dialog, symbols.delegate_quark),
        };
        if widget.is_null() {
            return false;
        }
        let plan = match symbols.plan(dialog) {
            Ok(plan) => plan,
            Err(reason) => {
                log!("file chooser {dialog:p} {reason}, GTK's window stays");
                return false;
            }
        };
        let Some(native) = self.native_for(symbols, dialog, &plan) else {
            return false;
        };
        let redirect = Box::new(Redirect {
            native,
            widget,
            accept: plan.accept,
            cancel: plan.cancel,
            swapped: false,
        });
        // Replaces, and frees, the previous one.
        (symbols.set_data_full)(
            dialog,
            REDIRECT_KEY.as_ptr(),
            Box::into_raw(redirect).cast(),
            Some(free_redirect),
        );
        (self.connect_object)(
            native,
            RESPONSE_SIGNAL.as_ptr(),
            on_native_response as *const c_void,
            dialog,
            0,
        );
        (self.connect_object)(
            dialog,
            DESTROY_SIGNAL.as_ptr(),
            on_dialog_destroyed as *const c_void,
            native,
            0,
        );
        (self.show)(native);
        log!("file chooser {dialog:p} opens COSMIC's chooser instead of GTK's");
        true
    }

    /// A native chooser with the dialog's settings. The dialog inside it,
    /// which GTK shows when there is no portal, is marked to pass through.
    unsafe fn native_for(
        &self,
        symbols: &Symbols,
        dialog: *mut c_void,
        plan: &Plan,
    ) -> Option<*mut c_void> {
        let native = (self.native_new)(
            (symbols.window_get_title)(dialog),
            (symbols.window_get_transient_for)(dialog),
            plan.action,
            plan.accept_label,
            plan.cancel_label,
        );
        if native.is_null() {
            return None;
        }
        let inner = (symbols.get_qdata)(native, symbols.delegate_quark);
        if !symbols.is_a(inner, symbols.dialog_type) {
            (symbols.object_unref)(native);
            log!("a native file chooser keeps no dialog of its own here, GTK's stays");
            return None;
        }
        symbols.mark(inner, KEEP_KEY);
        (self.set_modal)(native, (symbols.window_get_modal)(dialog));
        (self.set_select_multiple)(native, (symbols.get_select_multiple)(dialog));
        (self.set_create_folders)(native, (symbols.get_create_folders)(dialog));
        let folder = symbols.chosen_folder(dialog, self.get_current_folder);
        if !folder.is_null() {
            (self.set_current_folder)(native, folder, ptr::null_mut());
            (symbols.object_unref)(folder);
        }
        if plan.action == super::ACTION_SAVE {
            let name = (symbols.get_current_name)(dialog);
            if !name.is_null() {
                (self.set_current_name)(native, name);
                (symbols.free)(name.cast());
            }
        }
        let filters = (self.get_filters)(dialog);
        if !filters.is_null() {
            for position in 0..(self.n_items)(filters) {
                let filter = (self.get_item)(filters, position);
                if !filter.is_null() {
                    (self.add_filter)(native, filter);
                    (symbols.object_unref)(filter);
                }
            }
            (symbols.object_unref)(filters);
        }
        let current = (symbols.get_filter)(dialog);
        if !current.is_null() {
            (self.set_filter)(native, current);
        }
        Some(native)
    }

    /// The native chooser answered: the dialog answers the application.
    unsafe fn answer(
        &self,
        symbols: &Symbols,
        native: *mut c_void,
        response: c_int,
        dialog: *mut c_void,
    ) {
        let Some(redirect) = (symbols.get_data)(dialog, REDIRECT_KEY.as_ptr())
            .cast::<Redirect>()
            .as_mut()
        else {
            return;
        };
        if redirect.native != native {
            return;
        }
        if response != RESPONSE_ACCEPT {
            (symbols.dialog_response)(dialog, redirect.cancel);
            return;
        }
        let (accept, widget) = (redirect.accept, redirect.widget);
        (symbols.set_qdata)(dialog, symbols.delegate_quark, native);
        redirect.swapped = true;
        symbols.accept(dialog, widget, accept);
    }
}

fn native() -> Option<(&'static Symbols, &'static Native)> {
    let symbols = CHOOSERS.get()?;
    match &symbols.backend {
        super::Backend::Native(native) => Some((symbols, native)),
        super::Backend::Portal(_) => None,
    }
}

extern "C" fn on_native_response(native_dialog: *mut c_void, response: c_int, dialog: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        let Some((symbols, native)) = native() else {
            return;
        };
        // The application may drop the dialog while it answers.
        (symbols.object_ref)(dialog);
        native.answer(symbols, native_dialog, response, dialog);
        (symbols.object_unref)(dialog);
    }));
}

/// The application destroyed the dialog while COSMIC's chooser was open. A
/// native chooser that already answered is no longer visible: the dialog was
/// destroyed from its answer, and the native chooser is still finishing it.
extern "C" fn on_dialog_destroyed(_dialog: *mut c_void, native_dialog: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some((_, native)) = native() {
            if (native.get_visible)(native_dialog) != 0 {
                (native.hide)(native_dialog);
            }
        }
    }));
}

/// The dialog is gone. Its native chooser may be in the middle of its
/// answer, which goes on after the signal: it is let go once that is over.
extern "C" fn free_redirect(redirect: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        let redirect = Box::from_raw(redirect.cast::<Redirect>());
        if let Some(symbols) = CHOOSERS.get() {
            (symbols.idle_add)(unref_later, redirect.native);
        }
    }));
}

extern "C" fn unref_later(native_dialog: *mut c_void) -> GBoolean {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some(symbols) = CHOOSERS.get() {
            (symbols.object_unref)(native_dialog);
        }
    }));
    0
}
