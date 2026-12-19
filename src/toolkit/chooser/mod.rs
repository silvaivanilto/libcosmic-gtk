// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo Gomes
// Copyright (C) 2026 Ivanilton Santos

//! COSMIC's file chooser in place of `GtkFileChooserDialog`.
//!
//! GTK 4's `GtkFileDialog` and `GtkFileChooserNative` already ask the desktop
//! portal, which on COSMIC is `xdg-desktop-portal-cosmic`. A
//! `GtkFileChooserDialog` is GTK's own window, and no variable sends it there.
//! So when an application shows one, it stays hidden, COSMIC's chooser opens
//! with the same settings, and the dialog then answers the application with
//! the choice, as if its accept button had been clicked:
//!
//! - GTK 3 (`portal.rs`) asks the portal itself. Its `GtkFileChooserNative`
//!   would only do so with `GTK_USE_PORTAL=1`, which would send printing to
//!   the portal too, without the application's own print settings. The
//!   choice goes into the hidden dialog.
//! - GTK 4 (`native.rs`) opens a `GtkFileChooserNative`, which then answers
//!   for the dialog.
//!
//! A dialog whose content would be lost on the way (an extra or a preview
//! widget, a button with a response of its own) keeps GTK's window.

mod native;
mod portal;

use std::ffi::{c_char, c_int, c_uint, c_ulong, c_void, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::OnceLock;

use crate::log;
use crate::platform::ffi::{resolve, GBoolean, GQuark, GType, Library};
use crate::platform::gtk::{GList, Gtk, SourceFunc, TimeoutAdd};

/// `0` keeps GTK's own file chooser window.
const ENV_SWITCH: &str = "LIBCOSMIC_GTK_NATIVE_CHOOSER";
const ENV_DESKTOP: &str = "XDG_CURRENT_DESKTOP";
const COSMIC_DESKTOP: &str = "COSMIC";
const DIALOG_TYPE_NAME: &CStr = c"GtkFileChooserDialog";
const SHOW_SIGNAL: &CStr = c"show";
const DESTROY_SIGNAL: &CStr = c"destroy";
/// GTK 3's request for an accept, from the widget to its dialog.
const RESPONSE_REQUESTED_SIGNAL: &CStr = c"response-requested";
/// GTK 4's request for an accept, the same thing as an action.
const RESPONSE_ACTIVATE_ACTION: &CStr = c"response.activate";
/// Where `GtkFileChooserDialog` and `GtkFileChooserNative` keep the chooser
/// that answers for them (`gtkfilechooserutils.c`).
const DELEGATE_KEY: &CStr = c"gtk-file-chooser-delegate";
/// On the dialog's type: one override per process, even with two copies of
/// this library loaded.
const OVERRIDE_KEY: &CStr = c"libcosmic-gtk-chooser";
/// On a dialog COSMIC's chooser is open for.
const REDIRECT_KEY: &CStr = c"libcosmic-gtk-chooser-redirect";
/// On a dialog that shows GTK's own window: the one inside a native chooser
/// of ours, or one the portal could not take.
const KEEP_KEY: &CStr = c"libcosmic-gtk-chooser-keep";
const MAX_WALK_DEPTH: u32 = 8;

/// `GtkFileChooserAction`: `OPEN`, `SAVE`, `SELECT_FOLDER`. GTK 3's
/// `CREATE_FOLDER` (3) has no portal counterpart.
const ACTION_OPEN: c_int = 0;
const ACTION_SAVE: c_int = 1;
const ACTION_SELECT_FOLDER: c_int = 2;

/// `GtkResponseType`.
const RESPONSE_NONE: c_int = -1;
const RESPONSE_REJECT: c_int = -2;
const RESPONSE_ACCEPT: c_int = -3;
const RESPONSE_DELETE_EVENT: c_int = -4;
const RESPONSE_OK: c_int = -5;
const RESPONSE_CANCEL: c_int = -6;
const RESPONSE_CLOSE: c_int = -7;
const RESPONSE_YES: c_int = -8;
const RESPONSE_NO: c_int = -9;
const RESPONSE_APPLY: c_int = -10;
/// The responses `GtkFileChooserDialog` takes as an accept.
const ACCEPT_RESPONSES: [c_int; 4] = [RESPONSE_ACCEPT, RESPONSE_OK, RESPONSE_YES, RESPONSE_APPLY];
/// The responses that only close the dialog.
const CANCEL_RESPONSES: [c_int; 5] = [
    RESPONSE_REJECT,
    RESPONSE_DELETE_EVENT,
    RESPONSE_CANCEL,
    RESPONSE_CLOSE,
    RESPONSE_NO,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Generation {
    Gtk3,
    Gtk4,
}

type ChainUp = unsafe extern "C" fn(*mut c_void, ...);
type EmitByName = unsafe extern "C" fn(*mut c_void, *const c_char, ...);
type OverrideClassHandler = extern "C" fn(*const c_char, GType, *const c_void);
type DestroyNotify = extern "C" fn(*mut c_void);

/// Where a dialog keeps its buttons.
enum Buttons {
    /// The action area, or the header bar with `use-header-bar`.
    Gtk3 {
        get_action_area: extern "C" fn(*mut c_void) -> *mut c_void,
        get_header_bar: extern "C" fn(*mut c_void) -> *mut c_void,
        container_get_children: extern "C" fn(*mut c_void) -> *mut GList,
    },
    /// The dialog's widget tree, the content area aside.
    Gtk4 {
        get_content_area: extern "C" fn(*mut c_void) -> *mut c_void,
        first_child: extern "C" fn(*mut c_void) -> *mut c_void,
        next_sibling: extern "C" fn(*mut c_void) -> *mut c_void,
    },
}

enum RequestAccept {
    Gtk3(EmitByName),
    Gtk4(extern "C" fn(*mut c_void, *const c_char, *mut c_void) -> GBoolean),
}

enum Backend {
    Portal(Box<portal::Portal>),
    Native(native::Native),
}

struct Symbols {
    is_a: extern "C" fn(*mut c_void, GType) -> GBoolean,
    dialog_type: GType,
    button_type: GType,
    object_ref: extern "C" fn(*mut c_void) -> *mut c_void,
    object_unref: extern "C" fn(*mut c_void),
    get_qdata: extern "C" fn(*mut c_void, GQuark) -> *mut c_void,
    set_qdata: extern "C" fn(*mut c_void, GQuark, *mut c_void),
    delegate_quark: GQuark,
    get_data: extern "C" fn(*mut c_void, *const c_char) -> *mut c_void,
    set_data_full: extern "C" fn(*mut c_void, *const c_char, *mut c_void, Option<DestroyNotify>),
    signal_connect_data: extern "C" fn(
        *mut c_void,
        *const c_char,
        *const c_void,
        *mut c_void,
        *const c_void,
        c_uint,
    ) -> c_ulong,
    handler_is_connected: extern "C" fn(*mut c_void, c_ulong) -> GBoolean,
    handler_disconnect: extern "C" fn(*mut c_void, c_ulong),
    chain_up: ChainUp,
    free: extern "C" fn(*mut c_void),
    list_free: extern "C" fn(*mut GList),
    timeout_add: TimeoutAdd,
    idle_add: extern "C" fn(SourceFunc, *mut c_void) -> c_uint,
    file_get_path: extern "C" fn(*mut c_void) -> *mut c_char,
    window_get_title: extern "C" fn(*mut c_void) -> *const c_char,
    window_get_transient_for: extern "C" fn(*mut c_void) -> *mut c_void,
    window_get_modal: extern "C" fn(*mut c_void) -> GBoolean,
    widget_show: extern "C" fn(*mut c_void),
    widget_realize: extern "C" fn(*mut c_void),
    widget_set_sensitive: extern "C" fn(*mut c_void, GBoolean),
    widget_get_realized: extern "C" fn(*mut c_void) -> GBoolean,
    button_get_label: extern "C" fn(*mut c_void) -> *const c_char,
    dialog_get_widget_for_response: extern "C" fn(*mut c_void, c_int) -> *mut c_void,
    dialog_get_response_for_widget: extern "C" fn(*mut c_void, *mut c_void) -> c_int,
    dialog_set_default_response: extern "C" fn(*mut c_void, c_int),
    dialog_response: extern "C" fn(*mut c_void, c_int),
    get_action: extern "C" fn(*mut c_void) -> c_int,
    get_select_multiple: extern "C" fn(*mut c_void) -> GBoolean,
    get_create_folders: extern "C" fn(*mut c_void) -> GBoolean,
    get_current_name: extern "C" fn(*mut c_void) -> *mut c_char,
    get_filter: extern "C" fn(*mut c_void) -> *mut c_void,
    buttons: Buttons,
    request_accept: RequestAccept,
    backend: Backend,
}

/// What a dialog's buttons allow.
struct Plan {
    action: c_int,
    accept: c_int,
    cancel: c_int,
    accept_label: *const c_char,
    cancel_label: *const c_char,
}

impl Symbols {
    unsafe fn load(
        library: &Library,
        gtk: &Gtk,
        generation: Generation,
        dialog_type: GType,
    ) -> Option<Self> {
        let quark_from_string: extern "C" fn(*const c_char) -> GQuark =
            resolve!(library, c"g_quark_from_string");
        let button_get_type: extern "C" fn() -> GType = resolve!(library, c"gtk_button_get_type");
        let Some(timeout_add) = gtk.timeout_add else {
            log!("missing symbol: g_timeout_add");
            return None;
        };
        let (buttons, request_accept, backend) = match generation {
            Generation::Gtk3 => (
                Buttons::Gtk3 {
                    get_action_area: resolve!(library, c"gtk_dialog_get_action_area"),
                    get_header_bar: resolve!(library, c"gtk_dialog_get_header_bar"),
                    container_get_children: resolve!(library, c"gtk_container_get_children"),
                },
                RequestAccept::Gtk3(resolve!(library, c"g_signal_emit_by_name")),
                Backend::Portal(Box::new(portal::Portal::load(library)?)),
            ),
            Generation::Gtk4 => (
                Buttons::Gtk4 {
                    get_content_area: resolve!(library, c"gtk_dialog_get_content_area"),
                    first_child: resolve!(library, c"gtk_widget_get_first_child"),
                    next_sibling: resolve!(library, c"gtk_widget_get_next_sibling"),
                },
                RequestAccept::Gtk4(resolve!(library, c"gtk_widget_activate_action_variant")),
                Backend::Native(native::Native::load(library)?),
            ),
        };
        Some(Self {
            is_a: gtk.type_check_instance_is_a,
            dialog_type,
            button_type: button_get_type(),
            object_ref: resolve!(library, c"g_object_ref"),
            object_unref: resolve!(library, c"g_object_unref"),
            get_qdata: resolve!(library, c"g_object_get_qdata"),
            set_qdata: resolve!(library, c"g_object_set_qdata"),
            delegate_quark: quark_from_string(DELEGATE_KEY.as_ptr()),
            get_data: gtk.object_get_data,
            set_data_full: resolve!(library, c"g_object_set_data_full"),
            signal_connect_data: gtk.signal_connect_data,
            handler_is_connected: resolve!(library, c"g_signal_handler_is_connected"),
            handler_disconnect: resolve!(library, c"g_signal_handler_disconnect"),
            chain_up: resolve!(library, c"g_signal_chain_from_overridden_handler"),
            free: resolve!(library, c"g_free"),
            list_free: gtk.list_free,
            timeout_add,
            idle_add: gtk.idle_add,
            file_get_path: resolve!(library, c"g_file_get_path"),
            window_get_title: resolve!(library, c"gtk_window_get_title"),
            window_get_transient_for: resolve!(library, c"gtk_window_get_transient_for"),
            window_get_modal: resolve!(library, c"gtk_window_get_modal"),
            widget_show: resolve!(library, c"gtk_widget_show"),
            widget_realize: resolve!(library, c"gtk_widget_realize"),
            widget_set_sensitive: resolve!(library, c"gtk_widget_set_sensitive"),
            widget_get_realized: resolve!(library, c"gtk_widget_get_realized"),
            button_get_label: resolve!(library, c"gtk_button_get_label"),
            dialog_get_widget_for_response: resolve!(
                library,
                c"gtk_dialog_get_widget_for_response"
            ),
            dialog_get_response_for_widget: resolve!(
                library,
                c"gtk_dialog_get_response_for_widget"
            ),
            dialog_set_default_response: resolve!(library, c"gtk_dialog_set_default_response"),
            dialog_response: resolve!(library, c"gtk_dialog_response"),
            get_action: resolve!(library, c"gtk_file_chooser_get_action"),
            get_select_multiple: resolve!(library, c"gtk_file_chooser_get_select_multiple"),
            get_create_folders: resolve!(library, c"gtk_file_chooser_get_create_folders"),
            get_current_name: resolve!(library, c"gtk_file_chooser_get_current_name"),
            get_filter: resolve!(library, c"gtk_file_chooser_get_filter"),
            buttons,
            request_accept,
            backend,
        })
    }

    unsafe fn is_a(&self, instance: *mut c_void, kind: GType) -> bool {
        !instance.is_null() && (self.is_a)(instance, kind) != 0
    }

    unsafe fn marked(&self, object: *mut c_void, key: &CStr) -> bool {
        !(self.get_data)(object, key.as_ptr()).is_null()
    }

    unsafe fn mark(&self, object: *mut c_void, key: &CStr) {
        (self.set_data_full)(object, key.as_ptr(), object, None);
    }

    /// Every button of the dialog that carries a response, with it.
    unsafe fn responses(&self, dialog: *mut c_void) -> Vec<(c_int, *mut c_void)> {
        let mut found = Vec::new();
        match self.buttons {
            Buttons::Gtk3 {
                get_action_area,
                get_header_bar,
                container_get_children,
            } => {
                for area in [get_action_area(dialog), get_header_bar(dialog)] {
                    if area.is_null() {
                        continue;
                    }
                    let children = container_get_children(area);
                    let mut node = children;
                    while !node.is_null() {
                        self.note_response(dialog, (*node).data, &mut found);
                        node = (*node).next;
                    }
                    if !children.is_null() {
                        (self.list_free)(children);
                    }
                }
            }
            Buttons::Gtk4 {
                get_content_area,
                first_child,
                next_sibling,
            } => {
                let content = get_content_area(dialog);
                let mut pending = vec![(first_child(dialog), 0)];
                while let Some((mut child, depth)) = pending.pop() {
                    while !child.is_null() {
                        if child != content
                            && !self.note_response(dialog, child, &mut found)
                            && depth < MAX_WALK_DEPTH
                        {
                            pending.push((first_child(child), depth + 1));
                        }
                        child = next_sibling(child);
                    }
                }
            }
        }
        found
    }

    unsafe fn note_response(
        &self,
        dialog: *mut c_void,
        widget: *mut c_void,
        found: &mut Vec<(c_int, *mut c_void)>,
    ) -> bool {
        let response = (self.dialog_get_response_for_widget)(dialog, widget);
        if response == RESPONSE_NONE {
            return false;
        }
        found.push((response, widget));
        true
    }

    unsafe fn label(&self, widget: *mut c_void) -> *const c_char {
        if self.is_a(widget, self.button_type) {
            (self.button_get_label)(widget)
        } else {
            ptr::null()
        }
    }

    /// Whether the dialog fits COSMIC's chooser, and how to answer it.
    unsafe fn plan(&self, dialog: *mut c_void) -> Result<Plan, &'static str> {
        let action = (self.get_action)(dialog);
        if ![ACTION_OPEN, ACTION_SAVE, ACTION_SELECT_FOLDER].contains(&action) {
            return Err("asks to create a folder");
        }
        if let Backend::Portal(portal) = &self.backend {
            portal.fits(self, dialog)?;
        }
        let mut accept = None;
        let mut cancel = None;
        for (response, widget) in self.responses(dialog) {
            if ACCEPT_RESPONSES.contains(&response) {
                if accept.is_some() {
                    return Err("has more than one accept button");
                }
                accept = Some((response, widget));
            } else if CANCEL_RESPONSES.contains(&response) {
                cancel.get_or_insert((response, widget));
            } else {
                return Err("has a button with a response of its own");
            }
        }
        let Some((accept, accept_widget)) = accept else {
            return Err("has no accept button");
        };
        let (cancel, cancel_label) = match cancel {
            Some((response, widget)) => (response, self.label(widget)),
            None => (RESPONSE_DELETE_EVENT, ptr::null()),
        };
        Ok(Plan {
            action,
            accept,
            cancel,
            accept_label: self.label(accept_widget),
            cancel_label,
        })
    }

    /// The folder the application chose, if it chose one. An unshown GTK 3
    /// dialog reports the working directory when none was chosen, and GTK
    /// would not open there: that one is left to COSMIC's chooser. Owned.
    unsafe fn chosen_folder(
        &self,
        dialog: *mut c_void,
        get_current_folder: extern "C" fn(*mut c_void) -> *mut c_void,
    ) -> *mut c_void {
        let folder = get_current_folder(dialog);
        if folder.is_null() {
            return folder;
        }
        let path = (self.file_get_path)(folder);
        if path.is_null() {
            return folder;
        }
        let is_working_directory = std::env::current_dir()
            .is_ok_and(|cwd| cwd.as_os_str().as_encoded_bytes() == CStr::from_ptr(path).to_bytes());
        (self.free)(path.cast());
        if is_working_directory {
            (self.object_unref)(folder);
            return ptr::null_mut();
        }
        folder
    }

    /// The dialog's `show`, ours: TRUE when COSMIC's chooser took its place.
    unsafe fn redirect(&self, dialog: *mut c_void) -> bool {
        if self.marked(dialog, KEEP_KEY) {
            return false;
        }
        let redirected = match &self.backend {
            Backend::Portal(portal) => portal.redirect(self, dialog),
            Backend::Native(native) => native.redirect(self, dialog),
        };
        // `gtk_window_present`, after `show`, hands the window's surface to
        // the compositor for startup notification: the dialog gets one, which
        // stays unmapped.
        if redirected {
            (self.widget_realize)(dialog);
        }
        redirected
    }

    /// GTK's own window after all, for a dialog COSMIC's chooser could not
    /// take: shown again, it passes through.
    unsafe fn show_gtk_window(&self, dialog: *mut c_void) {
        self.mark(dialog, KEEP_KEY);
        (self.widget_show)(dialog);
    }

    /// The dialog answers the application with an accept, once its own
    /// widget (`widget`) reports the choice. The dialog lets an accept
    /// through only after its widget asks for one, and it is asked: that
    /// activates the accept button, which does nothing while unrealized. The
    /// response then comes from here, or, if the application realized the
    /// dialog, from the button.
    unsafe fn accept(&self, dialog: *mut c_void, widget: *mut c_void, accept: c_int) {
        let button = (self.dialog_get_widget_for_response)(dialog, accept);
        if !button.is_null() {
            (self.widget_set_sensitive)(button, 1);
        }
        (self.dialog_set_default_response)(dialog, accept);
        match self.request_accept {
            RequestAccept::Gtk3(emit_by_name) => {
                emit_by_name(widget, RESPONSE_REQUESTED_SIGNAL.as_ptr());
            }
            RequestAccept::Gtk4(activate_action) => {
                activate_action(widget, RESPONSE_ACTIVATE_ACTION.as_ptr(), ptr::null_mut());
            }
        }
        if button.is_null() || (self.widget_get_realized)(button) == 0 {
            (self.dialog_response)(dialog, accept);
        }
    }

    unsafe fn disconnect(&self, instance: *mut c_void, handler: c_ulong) {
        if handler != 0 && (self.handler_is_connected)(instance, handler) != 0 {
            (self.handler_disconnect)(instance, handler);
        }
    }
}

static CHOOSERS: OnceLock<Symbols> = OnceLock::new();

/// Whether this process should send its file chooser dialogs to COSMIC's
/// chooser: on the COSMIC desktop, unless `LIBCOSMIC_GTK_NATIVE_CHOOSER=0`.
pub(crate) fn wanted() -> bool {
    let desktop = std::env::var(ENV_DESKTOP).unwrap_or_default();
    wanted_with(&desktop, std::env::var(ENV_SWITCH).ok().as_deref())
}

fn wanted_with(desktop: &str, switch: Option<&str>) -> bool {
    switch.is_none_or(|value| value.trim() != "0")
        && desktop
            .split(':')
            .any(|name| name.eq_ignore_ascii_case(COSMIC_DESKTOP))
}

/// Takes over `GtkFileChooserDialog`'s `show` class handler, once per
/// process. `may_register` is false while GObject is setting a class up:
/// the dialog's type is then only looked up, never registered.
pub(crate) unsafe fn install(
    library: &Library,
    gtk: &Gtk,
    generation: Generation,
    may_register: bool,
) {
    if CHOOSERS.get().is_some() {
        return;
    }
    let Some(from_name) =
        library.symbol::<extern "C" fn(*const c_char) -> GType>(c"g_type_from_name")
    else {
        return;
    };
    let mut dialog_type = from_name(DIALOG_TYPE_NAME.as_ptr());
    if dialog_type == 0 && may_register {
        if let Some(get_type) =
            library.symbol::<extern "C" fn() -> GType>(c"gtk_file_chooser_dialog_get_type")
        {
            dialog_type = get_type();
        }
    }
    if dialog_type == 0 {
        return;
    }
    let quark = (gtk.quark_from_static_string)(OVERRIDE_KEY.as_ptr());
    if !(gtk.type_get_qdata)(dialog_type, quark).is_null() {
        return;
    }
    let (Some(symbols), Some(override_handler)) = (
        Symbols::load(library, gtk, generation, dialog_type),
        library.symbol::<OverrideClassHandler>(c"g_signal_override_class_handler"),
    ) else {
        log!("file chooser symbols missing, GTK's own chooser stays");
        return;
    };
    if CHOOSERS.set(symbols).is_err() {
        return;
    }
    (gtk.type_set_qdata)(dialog_type, quark, OVERRIDE_KEY.as_ptr().cast_mut().cast());
    override_handler(
        SHOW_SIGNAL.as_ptr(),
        dialog_type,
        show_dialog as *const c_void,
    );
    log!("file chooser dialogs open COSMIC's chooser");
}

/// `GtkFileChooserDialog`'s `show`, ours: COSMIC's chooser, or GTK's own
/// handler.
extern "C" fn show_dialog(dialog: *mut c_void) {
    let redirected = catch_unwind(AssertUnwindSafe(|| unsafe {
        CHOOSERS
            .get()
            .is_some_and(|symbols| symbols.redirect(dialog))
    }))
    .unwrap_or(false);
    if redirected {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        if let Some(symbols) = CHOOSERS.get() {
            (symbols.chain_up)(dialog);
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::wanted_with;

    #[test]
    fn file_choosers_go_to_cosmic_only_on_cosmic_unless_turned_off() {
        assert!(wanted_with("COSMIC", None));
        assert!(wanted_with("pop:COSMIC", Some("1")));
        assert!(!wanted_with("GNOME", None));
        assert!(!wanted_with("", None));
        assert!(!wanted_with("COSMIC", Some("0")));
        assert!(!wanted_with("COSMIC", Some(" 0 ")));
    }
}
