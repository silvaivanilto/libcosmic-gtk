// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo Gomes
// Copyright (C) 2026 Ivanilton Santos

//! GTK 3: the portal's `FileChooser` asked directly, in place of the dialog.
//!
//! The request is GTK's own (`gtkfilechoosernativeportal.c`): `OpenFile` or
//! `SaveFile` with the dialog's title, accept label, modality, folder, name
//! and filters, the parent window exported to the compositor, and the answer
//! awaited as the `Response` of the request object. The chosen file then goes
//! into the hidden dialog (`select_file`, or the folder and name to save as),
//! which takes a moment to report it while its folder loads; once it does,
//! the dialog answers the application.
//!
//! Several files: the dialog's `select_file` selects each one and then moves
//! the cursor to it, which clears the rest of the selection
//! (`show_and_select_files`), so only the last stays. Once the dialog reports
//! that one, its folder is loaded and the others are selected in its file
//! list directly; `get_files` reads that selection. A dialog choosing several
//! folders keeps GTK's window.

use std::ffi::{c_char, c_int, c_uint, c_ulong, c_void, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering};

use super::{Symbols, ACTION_SAVE, ACTION_SELECT_FOLDER, CHOOSERS, DESTROY_SIGNAL, REDIRECT_KEY};
use crate::log;
use crate::platform::ffi::{resolve, GBoolean, GType, Library};

const PORTAL_BUS_NAME: &CStr = c"org.freedesktop.portal.Desktop";
const PORTAL_PATH: &CStr = c"/org/freedesktop/portal/desktop";
const FILE_CHOOSER_INTERFACE: &CStr = c"org.freedesktop.portal.FileChooser";
const REQUEST_INTERFACE: &CStr = c"org.freedesktop.portal.Request";
const RESPONSE_SIGNAL: &CStr = c"Response";
const CLOSE_METHOD: &CStr = c"Close";
const OPEN_METHOD: &CStr = c"OpenFile";
const SAVE_METHOD: &CStr = c"SaveFile";
const REQUEST_PATH_PREFIX: &str = "/org/freedesktop/portal/desktop/request";
/// `G_BUS_TYPE_SESSION`.
const SESSION_BUS: c_int = 2;
/// `G_MAXINT`: no timeout, the user takes their time.
const NO_TIMEOUT: c_int = c_int::MAX;
/// The portal's `Response`: 0 is success.
const PORTAL_SUCCESS: u32 = 0;
/// How often, and how many times, the dialog is asked for the chosen file
/// while its folder loads: 3 seconds in all.
const POLL_INTERVAL_MS: c_uint = 20;
const MAX_POLLS: u32 = 150;

type VariantBuilderAdd = unsafe extern "C" fn(*mut c_void, *const c_char, ...);
type VariantNew = unsafe extern "C" fn(*const c_char, ...) -> *mut c_void;
type VariantGet = unsafe extern "C" fn(*mut c_void, *const c_char, ...);
type SignalCallback = extern "C" fn(
    *mut c_void,
    *const c_char,
    *const c_char,
    *const c_char,
    *const c_char,
    *mut c_void,
    *mut c_void,
);
type ReplyCallback = extern "C" fn(*mut c_void, *mut c_void, *mut c_void);
type Exported = extern "C" fn(*mut c_void, *const c_char, *mut c_void);

#[repr(C)]
struct GError {
    domain: u32,
    code: c_int,
    message: *const c_char,
}

/// `GtkTreeIter`.
#[repr(C)]
struct TreeIter {
    stamp: c_int,
    user_data: *mut c_void,
    user_data2: *mut c_void,
    user_data3: *mut c_void,
}

/// `GTK_SELECTION_MULTIPLE`: the dialog's file list, when several files may
/// be chosen.
const SELECTION_MULTIPLE: c_int = 3;

type TreeModelGet = unsafe extern "C" fn(*mut c_void, *mut TreeIter, ...);
type ContainerForall =
    extern "C" fn(*mut c_void, extern "C" fn(*mut c_void, *mut c_void), *mut c_void);

#[repr(C)]
struct GSList {
    data: *mut c_void,
    next: *mut GSList,
}

pub(super) struct Portal {
    get_extra_widget: extern "C" fn(*mut c_void) -> *mut c_void,
    get_preview_widget: extern "C" fn(*mut c_void) -> *mut c_void,
    get_current_folder_file: extern "C" fn(*mut c_void) -> *mut c_void,
    set_current_folder_file: extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> GBoolean,
    set_current_name: extern "C" fn(*mut c_void, *const c_char),
    select_file: extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> GBoolean,
    get_file: extern "C" fn(*mut c_void) -> *mut c_void,
    get_files: extern "C" fn(*mut c_void) -> *mut GSList,
    slist_free_full: extern "C" fn(*mut GSList, extern "C" fn(*mut c_void)),
    file_type: GType,
    container_type: GType,
    container_forall: ContainerForall,
    tree_view_type: GType,
    tree_view_get_selection: extern "C" fn(*mut c_void) -> *mut c_void,
    tree_view_get_model: extern "C" fn(*mut c_void) -> *mut c_void,
    selection_get_mode: extern "C" fn(*mut c_void) -> c_int,
    selection_select_iter: extern "C" fn(*mut c_void, *mut TreeIter),
    model_get_n_columns: extern "C" fn(*mut c_void) -> c_int,
    model_get_column_type: extern "C" fn(*mut c_void, c_int) -> GType,
    model_get_iter_first: extern "C" fn(*mut c_void, *mut TreeIter) -> GBoolean,
    model_iter_next: extern "C" fn(*mut c_void, *mut TreeIter) -> GBoolean,
    model_get: TreeModelGet,
    list_filters: extern "C" fn(*mut c_void) -> *mut GSList,
    slist_free: extern "C" fn(*mut GSList),
    filter_get_name: extern "C" fn(*mut c_void) -> *const c_char,
    filter_set_name: extern "C" fn(*mut c_void, *const c_char),
    filter_to_gvariant: extern "C" fn(*mut c_void) -> *mut c_void,
    builder_new: extern "C" fn(*const c_char) -> *mut c_void,
    builder_add: VariantBuilderAdd,
    builder_add_value: extern "C" fn(*mut c_void, *mut c_void),
    builder_end: extern "C" fn(*mut c_void) -> *mut c_void,
    builder_unref: extern "C" fn(*mut c_void),
    variant_new: VariantNew,
    variant_get: VariantGet,
    new_string: extern "C" fn(*const c_char) -> *mut c_void,
    new_boolean: extern "C" fn(GBoolean) -> *mut c_void,
    new_bytestring: extern "C" fn(*const c_char) -> *mut c_void,
    lookup_value: extern "C" fn(*mut c_void, *const c_char, *const c_char) -> *mut c_void,
    get_strv: extern "C" fn(*mut c_void, *mut usize) -> *mut *const c_char,
    variant_unref: extern "C" fn(*mut c_void),
    bus_get_sync: extern "C" fn(c_int, *mut c_void, *mut *mut GError) -> *mut c_void,
    unique_name: extern "C" fn(*mut c_void) -> *const c_char,
    signal_subscribe: extern "C" fn(
        *mut c_void,
        *const c_char,
        *const c_char,
        *const c_char,
        *const c_char,
        *const c_char,
        c_int,
        SignalCallback,
        *mut c_void,
        Option<extern "C" fn(*mut c_void)>,
    ) -> c_uint,
    signal_unsubscribe: extern "C" fn(*mut c_void, c_uint),
    call: extern "C" fn(
        *mut c_void,
        *const c_char,
        *const c_char,
        *const c_char,
        *const c_char,
        *mut c_void,
        *const c_char,
        c_int,
        c_int,
        *mut c_void,
        Option<ReplyCallback>,
        *mut c_void,
    ),
    call_finish: extern "C" fn(*mut c_void, *mut c_void, *mut *mut GError) -> *mut c_void,
    error_free: extern "C" fn(*mut GError),
    file_new_for_uri: extern "C" fn(*const c_char) -> *mut c_void,
    file_get_parent: extern "C" fn(*mut c_void) -> *mut c_void,
    file_get_basename: extern "C" fn(*mut c_void) -> *mut c_char,
    file_equal: extern "C" fn(*mut c_void, *mut c_void) -> GBoolean,
    widget_get_window: extern "C" fn(*mut c_void) -> *mut c_void,
    widget_get_display: extern "C" fn(*mut c_void) -> *mut c_void,
    wayland: Option<Wayland>,
    x11: Option<X11>,
}

/// Exporting the parent window to the compositor (`xdg_foreign`).
struct Wayland {
    display_type: GType,
    export_handle: extern "C" fn(*mut c_void, Exported, *mut c_void, *const c_void) -> GBoolean,
    unexport_handle: extern "C" fn(*mut c_void),
}

struct X11 {
    display_type: GType,
    get_xid: extern "C" fn(*mut c_void) -> c_ulong,
}

/// One request to the portal, for one showing of the dialog. Its callbacks
/// outlive one another in any order: each holds a count, and the request is
/// freed once it is over and no callback is left to come.
struct Request {
    dialog: *mut c_void,
    /// The dialog's own `GtkFileChooserWidget`.
    widget: *mut c_void,
    action: c_int,
    accept: c_int,
    cancel: c_int,
    accept_label: Option<CString>,
    connection: *mut c_void,
    /// The parent window, while it is exported.
    exported: *mut c_void,
    path: CString,
    subscription: c_uint,
    destroy_handler: c_ulong,
    /// Whether several files may be chosen.
    multiple: bool,
    /// The files the dialog has to report before it answers.
    expected: Vec<*mut c_void>,
    polls: u32,
    outstanding: u32,
    done: bool,
}

static TOKENS: AtomicU32 = AtomicU32::new(0);

impl Portal {
    pub(super) unsafe fn load(library: &Library) -> Option<Self> {
        let wayland_display_type: Option<extern "C" fn() -> GType> =
            library.symbol(c"gdk_wayland_display_get_type");
        let wayland = match (
            wayland_display_type,
            library.symbol(c"gdk_wayland_window_export_handle"),
            library.symbol(c"gdk_wayland_window_unexport_handle"),
        ) {
            (Some(display_type), Some(export_handle), Some(unexport_handle)) => Some(Wayland {
                display_type: display_type(),
                export_handle,
                unexport_handle,
            }),
            _ => None,
        };
        let x11_display_type: Option<extern "C" fn() -> GType> =
            library.symbol(c"gdk_x11_display_get_type");
        let x11 = match (x11_display_type, library.symbol(c"gdk_x11_window_get_xid")) {
            (Some(display_type), Some(get_xid)) => Some(X11 {
                display_type: display_type(),
                get_xid,
            }),
            _ => None,
        };
        Some(Self {
            get_extra_widget: resolve!(library, c"gtk_file_chooser_get_extra_widget"),
            get_preview_widget: resolve!(library, c"gtk_file_chooser_get_preview_widget"),
            get_current_folder_file: resolve!(library, c"gtk_file_chooser_get_current_folder_file"),
            set_current_folder_file: resolve!(library, c"gtk_file_chooser_set_current_folder_file"),
            set_current_name: resolve!(library, c"gtk_file_chooser_set_current_name"),
            select_file: resolve!(library, c"gtk_file_chooser_select_file"),
            get_file: resolve!(library, c"gtk_file_chooser_get_file"),
            get_files: resolve!(library, c"gtk_file_chooser_get_files"),
            slist_free_full: resolve!(library, c"g_slist_free_full"),
            file_type: type_of(library, c"g_file_get_type")?,
            container_type: type_of(library, c"gtk_container_get_type")?,
            container_forall: resolve!(library, c"gtk_container_forall"),
            tree_view_type: type_of(library, c"gtk_tree_view_get_type")?,
            tree_view_get_selection: resolve!(library, c"gtk_tree_view_get_selection"),
            tree_view_get_model: resolve!(library, c"gtk_tree_view_get_model"),
            selection_get_mode: resolve!(library, c"gtk_tree_selection_get_mode"),
            selection_select_iter: resolve!(library, c"gtk_tree_selection_select_iter"),
            model_get_n_columns: resolve!(library, c"gtk_tree_model_get_n_columns"),
            model_get_column_type: resolve!(library, c"gtk_tree_model_get_column_type"),
            model_get_iter_first: resolve!(library, c"gtk_tree_model_get_iter_first"),
            model_iter_next: resolve!(library, c"gtk_tree_model_iter_next"),
            model_get: resolve!(library, c"gtk_tree_model_get"),
            list_filters: resolve!(library, c"gtk_file_chooser_list_filters"),
            slist_free: resolve!(library, c"g_slist_free"),
            filter_get_name: resolve!(library, c"gtk_file_filter_get_name"),
            filter_set_name: resolve!(library, c"gtk_file_filter_set_name"),
            filter_to_gvariant: resolve!(library, c"gtk_file_filter_to_gvariant"),
            builder_new: resolve!(library, c"g_variant_builder_new"),
            builder_add: resolve!(library, c"g_variant_builder_add"),
            builder_add_value: resolve!(library, c"g_variant_builder_add_value"),
            builder_end: resolve!(library, c"g_variant_builder_end"),
            builder_unref: resolve!(library, c"g_variant_builder_unref"),
            variant_new: resolve!(library, c"g_variant_new"),
            variant_get: resolve!(library, c"g_variant_get"),
            new_string: resolve!(library, c"g_variant_new_string"),
            new_boolean: resolve!(library, c"g_variant_new_boolean"),
            new_bytestring: resolve!(library, c"g_variant_new_bytestring"),
            lookup_value: resolve!(library, c"g_variant_lookup_value"),
            get_strv: resolve!(library, c"g_variant_get_strv"),
            variant_unref: resolve!(library, c"g_variant_unref"),
            bus_get_sync: resolve!(library, c"g_bus_get_sync"),
            unique_name: resolve!(library, c"g_dbus_connection_get_unique_name"),
            signal_subscribe: resolve!(library, c"g_dbus_connection_signal_subscribe"),
            signal_unsubscribe: resolve!(library, c"g_dbus_connection_signal_unsubscribe"),
            call: resolve!(library, c"g_dbus_connection_call"),
            call_finish: resolve!(library, c"g_dbus_connection_call_finish"),
            error_free: resolve!(library, c"g_error_free"),
            file_new_for_uri: resolve!(library, c"g_file_new_for_uri"),
            file_get_parent: resolve!(library, c"g_file_get_parent"),
            file_get_basename: resolve!(library, c"g_file_get_basename"),
            file_equal: resolve!(library, c"g_file_equal"),
            widget_get_window: resolve!(library, c"gtk_widget_get_window"),
            widget_get_display: resolve!(library, c"gtk_widget_get_display"),
            wayland,
            x11,
        })
    }

    /// What the portal cannot take, or the dialog cannot be given back.
    pub(super) unsafe fn fits(
        &self,
        symbols: &Symbols,
        dialog: *mut c_void,
    ) -> Result<(), &'static str> {
        if !(self.get_extra_widget)(dialog).is_null() {
            return Err("has widgets of its own");
        }
        if !(self.get_preview_widget)(dialog).is_null() {
            return Err("has a preview");
        }
        if (symbols.get_select_multiple)(dialog) != 0
            && (symbols.get_action)(dialog) == ACTION_SELECT_FOLDER
        {
            return Err("lets several folders be chosen");
        }
        Ok(())
    }

    pub(super) unsafe fn redirect(&self, symbols: &Symbols, dialog: *mut c_void) -> bool {
        // Shown again while COSMIC's chooser is open for it.
        if symbols.marked(dialog, REDIRECT_KEY) {
            return true;
        }
        let widget = (symbols.get_qdata)(dialog, symbols.delegate_quark);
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
        let mut error = ptr::null_mut();
        let connection = (self.bus_get_sync)(SESSION_BUS, ptr::null_mut(), &raw mut error);
        if connection.is_null() {
            self.log_error("no session bus", error);
            return false;
        }
        let request = Box::into_raw(Box::new(Request {
            dialog: (symbols.object_ref)(dialog),
            widget,
            action: plan.action,
            accept: plan.accept,
            cancel: plan.cancel,
            accept_label: copy(plan.accept_label),
            connection,
            exported: ptr::null_mut(),
            path: CString::default(),
            subscription: 0,
            destroy_handler: 0,
            multiple: plan.action == super::ACTION_OPEN
                && (symbols.get_select_multiple)(dialog) != 0,
            expected: Vec::new(),
            polls: 0,
            outstanding: 0,
            done: false,
        }));
        (symbols.set_data_full)(dialog, REDIRECT_KEY.as_ptr(), request.cast(), None);
        (*request).destroy_handler = (symbols.signal_connect_data)(
            dialog,
            DESTROY_SIGNAL.as_ptr(),
            on_dialog_destroyed as *const c_void,
            request.cast(),
            ptr::null(),
            0,
        );
        log!("file chooser {dialog:p} opens COSMIC's chooser instead of GTK's");
        hold(request);
        self.start(symbols, request);
        release(request);
        true
    }

    /// The parent window, exported first when on Wayland.
    unsafe fn start(&self, symbols: &Symbols, request: *mut Request) {
        let parent = (symbols.window_get_transient_for)((*request).dialog);
        let window = if parent.is_null() {
            ptr::null_mut()
        } else {
            (self.widget_get_window)(parent)
        };
        if !window.is_null() {
            let display = (self.widget_get_display)(parent);
            if let Some(wayland) = self
                .wayland
                .as_ref()
                .filter(|wayland| symbols.is_a(display, wayland.display_type))
            {
                (*request).exported = (symbols.object_ref)(window);
                (*request).outstanding += 1;
                if (wayland.export_handle)(window, on_exported, request.cast(), ptr::null()) != 0 {
                    return;
                }
                (*request).outstanding -= 1;
                (symbols.object_unref)(window);
                (*request).exported = ptr::null_mut();
            } else if let Some(x11) = self
                .x11
                .as_ref()
                .filter(|x11| symbols.is_a(display, x11.display_type))
            {
                let handle = format!("x11:{:x}", (x11.get_xid)(window));
                self.send(symbols, request, &handle);
                return;
            }
        }
        self.send(symbols, request, "");
    }

    /// `OpenFile` or `SaveFile`, after listening for its answer.
    unsafe fn send(&self, symbols: &Symbols, request: *mut Request, parent: &str) {
        let connection = (*request).connection;
        let unique = (self.unique_name)(connection);
        if unique.is_null() {
            self.fall_back(symbols, request, "the session bus gave no name");
            return;
        }
        let sender = CStr::from_ptr(unique)
            .to_string_lossy()
            .trim_start_matches(':')
            .replace('.', "_");
        let token = format!("libcosmic_gtk{}", TOKENS.fetch_add(1, Ordering::Relaxed));
        let (Ok(path), Ok(token), Ok(parent)) = (
            CString::new(format!("{REQUEST_PATH_PREFIX}/{sender}/{token}")),
            CString::new(token),
            CString::new(parent),
        ) else {
            self.fall_back(symbols, request, "invalid portal handle or bus name");
            return;
        };
        (*request).path = path;
        (*request).outstanding += 1;
        (*request).subscription = (self.signal_subscribe)(
            connection,
            PORTAL_BUS_NAME.as_ptr(),
            REQUEST_INTERFACE.as_ptr(),
            RESPONSE_SIGNAL.as_ptr(),
            (*request).path.as_ptr(),
            ptr::null(),
            0,
            on_response,
            request.cast(),
            Some(release_subscription),
        );
        let dialog = (*request).dialog;
        let title = (symbols.window_get_title)(dialog);
        let options = self.options(symbols, request, &token);
        let parameters = (self.variant_new)(
            c"(ss@a{sv})".as_ptr(),
            parent.as_ptr(),
            if title.is_null() { c"".as_ptr() } else { title },
            options,
        );
        let method = if (*request).action == ACTION_SAVE {
            SAVE_METHOD
        } else {
            OPEN_METHOD
        };
        (*request).outstanding += 1;
        (self.call)(
            connection,
            PORTAL_BUS_NAME.as_ptr(),
            PORTAL_PATH.as_ptr(),
            FILE_CHOOSER_INTERFACE.as_ptr(),
            method.as_ptr(),
            parameters,
            ptr::null(),
            0,
            NO_TIMEOUT,
            ptr::null_mut(),
            Some(on_reply),
            request.cast(),
        );
    }

    /// The request's options, as GTK's own portal chooser sends them.
    unsafe fn options(
        &self,
        symbols: &Symbols,
        request: *mut Request,
        token: &CStr,
    ) -> *mut c_void {
        let dialog = (*request).dialog;
        let builder = (self.builder_new)(c"a{sv}".as_ptr());
        let add = |key: &CStr, value: *mut c_void| {
            if !value.is_null() {
                (self.builder_add)(builder, c"{sv}".as_ptr(), key.as_ptr(), value);
            }
        };
        add(c"handle_token", (self.new_string)(token.as_ptr()));
        if let Some(label) = &(*request).accept_label {
            add(c"accept_label", (self.new_string)(label.as_ptr()));
        }
        add(
            c"modal",
            (self.new_boolean)((symbols.window_get_modal)(dialog)),
        );
        if (*request).action == ACTION_SAVE {
            let name = (symbols.get_current_name)(dialog);
            if !name.is_null() {
                add(c"current_name", (self.new_string)(name));
                (symbols.free)(name.cast());
            }
        } else {
            add(
                c"multiple",
                (self.new_boolean)(GBoolean::from((*request).multiple)),
            );
            add(
                c"directory",
                (self.new_boolean)(GBoolean::from((*request).action == ACTION_SELECT_FOLDER)),
            );
        }
        let folder = symbols.chosen_folder(dialog, self.get_current_folder_file);
        if !folder.is_null() {
            let path = (symbols.file_get_path)(folder);
            if !path.is_null() {
                add(c"current_folder", (self.new_bytestring)(path));
                (symbols.free)(path.cast());
            }
            (symbols.object_unref)(folder);
        }
        let filters = (self.list_filters)(dialog);
        if !filters.is_null() {
            let list = (self.builder_new)(c"a(sa(us))".as_ptr());
            let mut node = filters;
            while !node.is_null() {
                (self.builder_add_value)(list, self.filter((*node).data));
                node = (*node).next;
            }
            add(c"filters", (self.builder_end)(list));
            (self.builder_unref)(list);
            (self.slist_free)(filters);
        }
        let current = (symbols.get_filter)(dialog);
        if !current.is_null() {
            add(c"current_filter", self.filter(current));
        }
        let options = (self.builder_end)(builder);
        (self.builder_unref)(builder);
        options
    }

    /// A filter as the portal takes it, `(sa(us))`. GTK's conversion needs a
    /// name, which a filter shown only by its rules may lack: it gets an
    /// empty one for the time it takes.
    unsafe fn filter(&self, filter: *mut c_void) -> *mut c_void {
        if !(self.filter_get_name)(filter).is_null() {
            return (self.filter_to_gvariant)(filter);
        }
        (self.filter_set_name)(filter, c"".as_ptr());
        let converted = (self.filter_to_gvariant)(filter);
        (self.filter_set_name)(filter, ptr::null());
        converted
    }

    /// The portal answered: the chosen file goes into the dialog, which is
    /// then watched until it reports it.
    unsafe fn answer(&self, symbols: &Symbols, request: *mut Request, parameters: *mut c_void) {
        let mut response: u32 = u32::MAX;
        let mut results: *mut c_void = ptr::null_mut();
        (self.variant_get)(
            parameters,
            c"(u@a{sv})".as_ptr(),
            &raw mut response,
            &raw mut results,
        );
        let mut uris = if results.is_null() {
            Vec::new()
        } else {
            let uris = self.uris(symbols, results);
            (self.variant_unref)(results);
            uris
        };
        self.stop_listening(request);
        if !(*request).multiple {
            uris.truncate(1);
        }
        if response != PORTAL_SUCCESS || uris.is_empty() {
            finish_with(symbols, request, Answer::Cancel);
            return;
        }
        let dialog = (*request).dialog;
        let files: Vec<*mut c_void> = uris
            .iter()
            .map(|uri| (self.file_new_for_uri)(uri.as_ptr()))
            .filter(|file| !file.is_null())
            .collect();
        let Some(&file) = files.first() else {
            finish_with(symbols, request, Answer::Cancel);
            return;
        };
        match (*request).action {
            ACTION_SAVE => {
                let folder = (self.file_get_parent)(file);
                let name = (self.file_get_basename)(file);
                if !folder.is_null() {
                    (self.set_current_folder_file)(dialog, folder, ptr::null_mut());
                    (symbols.object_unref)(folder);
                }
                if !name.is_null() {
                    (self.set_current_name)(dialog, name);
                    (symbols.free)(name.cast());
                }
            }
            ACTION_SELECT_FOLDER => {
                (self.set_current_folder_file)(dialog, file, ptr::null_mut());
            }
            _ => {
                for &file in &files {
                    (self.select_file)(dialog, file, ptr::null_mut());
                }
            }
        }
        (*request).expected = files;
        (*request).outstanding += 1;
        (symbols.timeout_add)(POLL_INTERVAL_MS, poll_dialog, request.cast());
    }

    unsafe fn uris(&self, symbols: &Symbols, results: *mut c_void) -> Vec<CString> {
        let uris = (self.lookup_value)(results, c"uris".as_ptr(), c"as".as_ptr());
        if uris.is_null() {
            return Vec::new();
        }
        let list = (self.get_strv)(uris, ptr::null_mut());
        let mut found = Vec::new();
        if !list.is_null() {
            let mut at = list;
            while !(*at).is_null() {
                found.push(CStr::from_ptr(*at).to_owned());
                at = at.add(1);
            }
            (symbols.free)(list.cast());
        }
        (self.variant_unref)(uris);
        found
    }

    /// Whether the dialog reports the chosen files yet. With several, the
    /// first one it reports means its folder is loaded: the rest are then
    /// selected in its file list.
    unsafe fn reports_choice(&self, symbols: &Symbols, request: *mut Request) -> bool {
        let expected = &(*request).expected;
        if !(*request).multiple {
            let file = (self.get_file)((*request).dialog);
            if file.is_null() {
                return false;
            }
            let same = (self.file_equal)(file, expected[0]) != 0;
            (symbols.object_unref)(file);
            return same;
        }
        let reported = self.reported(symbols, request);
        if reported == expected.len() {
            return true;
        }
        if reported > 0 {
            self.select_rest(request);
            return self.reported(symbols, request) == expected.len();
        }
        false
    }

    /// How many of the chosen files the dialog reports.
    unsafe fn reported(&self, symbols: &Symbols, request: *mut Request) -> usize {
        let files = (self.get_files)((*request).dialog);
        let mut count = 0;
        for &wanted in &(*request).expected {
            let mut node = files;
            while !node.is_null() {
                if (self.file_equal)((*node).data, wanted) != 0 {
                    count += 1;
                    break;
                }
                node = (*node).next;
            }
        }
        if !files.is_null() {
            (self.slist_free_full)(files, symbols.object_unref);
        }
        count
    }

    /// Selects the chosen files in the dialog's file list: the tree view
    /// that takes several rows, and the model column holding each `GFile`.
    unsafe fn select_rest(&self, request: *mut Request) {
        let mut search = Search {
            portal: self,
            found: ptr::null_mut(),
        };
        (self.container_forall)((*request).widget, find_file_list, (&raw mut search).cast());
        let view = search.found;
        if view.is_null() {
            return;
        }
        let selection = (self.tree_view_get_selection)(view);
        let model = (self.tree_view_get_model)(view);
        if selection.is_null() || model.is_null() {
            return;
        }
        let Some(column) = (0..(self.model_get_n_columns)(model))
            .find(|&column| (self.model_get_column_type)(model, column) == self.file_type)
        else {
            return;
        };
        let mut iter = TreeIter {
            stamp: 0,
            user_data: ptr::null_mut(),
            user_data2: ptr::null_mut(),
            user_data3: ptr::null_mut(),
        };
        let mut more = (self.model_get_iter_first)(model, &raw mut iter) != 0;
        while more {
            let mut file: *mut c_void = ptr::null_mut();
            (self.model_get)(model, &raw mut iter, column, &raw mut file, -1 as c_int);
            if !file.is_null() {
                if (*request)
                    .expected
                    .iter()
                    .any(|&wanted| (self.file_equal)(file, wanted) != 0)
                {
                    (self.selection_select_iter)(selection, &raw mut iter);
                }
                if let Some(symbols) = CHOOSERS.get() {
                    (symbols.object_unref)(file);
                }
            }
            more = (self.model_iter_next)(model, &raw mut iter) != 0;
        }
    }

    unsafe fn stop_listening(&self, request: *mut Request) {
        if (*request).subscription != 0 {
            let subscription = std::mem::take(&mut (*request).subscription);
            (self.signal_unsubscribe)((*request).connection, subscription);
        }
    }

    /// Asks the portal to close its window: the dialog is gone.
    unsafe fn close(&self, request: *mut Request) {
        if (*request).subscription == 0 {
            return;
        }
        (self.call)(
            (*request).connection,
            PORTAL_BUS_NAME.as_ptr(),
            (*request).path.as_ptr(),
            REQUEST_INTERFACE.as_ptr(),
            CLOSE_METHOD.as_ptr(),
            ptr::null_mut(),
            ptr::null(),
            0,
            -1,
            ptr::null_mut(),
            None,
            ptr::null_mut(),
        );
    }

    /// The portal could not take the dialog: GTK's window after all.
    unsafe fn fall_back(&self, symbols: &Symbols, request: *mut Request, reason: &str) {
        log!("COSMIC's chooser did not open ({reason}), GTK's window instead");
        let dialog = (symbols.object_ref)((*request).dialog);
        finish(symbols, request);
        symbols.show_gtk_window(dialog);
        (symbols.object_unref)(dialog);
    }

    unsafe fn log_error(&self, what: &str, error: *mut GError) {
        if error.is_null() {
            log!("{what}");
            return;
        }
        let message = (*error).message;
        if message.is_null() {
            log!("{what}");
        } else {
            log!("{what}: {}", CStr::from_ptr(message).to_string_lossy());
        }
        (self.error_free)(error);
    }
}

/// Looking for the dialog's file list among its widgets.
struct Search<'a> {
    portal: &'a Portal,
    found: *mut c_void,
}

extern "C" fn find_file_list(widget: *mut c_void, data: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        let search = &mut *data.cast::<Search>();
        let portal = search.portal;
        let Some(symbols) = CHOOSERS.get().filter(|_| search.found.is_null()) else {
            return;
        };
        if symbols.is_a(widget, portal.tree_view_type) {
            let selection = (portal.tree_view_get_selection)(widget);
            if !selection.is_null() && (portal.selection_get_mode)(selection) == SELECTION_MULTIPLE
            {
                search.found = widget;
            }
        } else if symbols.is_a(widget, portal.container_type) {
            (portal.container_forall)(widget, find_file_list, data);
        }
    }));
}

unsafe fn type_of(library: &Library, name: &CStr) -> Option<GType> {
    let get_type: extern "C" fn() -> GType = library.symbol(name)?;
    Some(get_type())
}

unsafe fn copy(text: *const c_char) -> Option<CString> {
    (!text.is_null()).then(|| CStr::from_ptr(text).to_owned())
}

fn portal() -> Option<(&'static Symbols, &'static Portal)> {
    let symbols = CHOOSERS.get()?;
    match &symbols.backend {
        super::Backend::Portal(portal) => Some((symbols, portal)),
        super::Backend::Native(_) => None,
    }
}

unsafe fn hold(request: *mut Request) {
    (*request).outstanding += 1;
}

/// One callback less to come: the request goes once it is over and none is.
unsafe fn release(request: *mut Request) {
    (*request).outstanding = (*request).outstanding.saturating_sub(1);
    if (*request).done && (*request).outstanding == 0 {
        let request = Box::from_raw(request);
        if let Some(symbols) = CHOOSERS.get() {
            for &file in &request.expected {
                (symbols.object_unref)(file);
            }
            (symbols.object_unref)(request.connection);
        }
    }
}

/// The request is over: the dialog is let go. Its memory goes with the last
/// callback.
unsafe fn finish(symbols: &Symbols, request: *mut Request) {
    if (*request).done {
        return;
    }
    hold(request);
    (*request).done = true;
    if let Some((_, portal)) = portal() {
        portal.stop_listening(request);
        if !(*request).exported.is_null() {
            let window = std::mem::replace(&mut (*request).exported, ptr::null_mut());
            if let Some(wayland) = &portal.wayland {
                (wayland.unexport_handle)(window);
            }
            (symbols.object_unref)(window);
        }
    }
    let dialog = (*request).dialog;
    symbols.disconnect(dialog, std::mem::take(&mut (*request).destroy_handler));
    (symbols.set_data_full)(dialog, REDIRECT_KEY.as_ptr(), ptr::null_mut(), None);
    (symbols.object_unref)(dialog);
    release(request);
}

enum Answer {
    Accept,
    Cancel,
}

/// The request is over, and the dialog answers the application.
unsafe fn finish_with(symbols: &Symbols, request: *mut Request, answer: Answer) {
    let dialog = (symbols.object_ref)((*request).dialog);
    let (widget, accept, cancel) = ((*request).widget, (*request).accept, (*request).cancel);
    finish(symbols, request);
    match answer {
        Answer::Accept => symbols.accept(dialog, widget, accept),
        Answer::Cancel => (symbols.dialog_response)(dialog, cancel),
    }
    (symbols.object_unref)(dialog);
}

extern "C" fn on_exported(_window: *mut c_void, handle: *const c_char, data: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        let request = data.cast::<Request>();
        if let Some((symbols, portal)) = portal() {
            if !(*request).done {
                let handle = if handle.is_null() {
                    String::new()
                } else {
                    format!("wayland:{}", CStr::from_ptr(handle).to_string_lossy())
                };
                portal.send(symbols, request, &handle);
            }
        }
        release(request);
    }));
}

extern "C" fn on_reply(connection: *mut c_void, result: *mut c_void, data: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        let request = data.cast::<Request>();
        if let Some((symbols, portal)) = portal() {
            let mut error = ptr::null_mut();
            let reply = (portal.call_finish)(connection, result, &raw mut error);
            if reply.is_null() {
                if (*request).done {
                    portal.log_error("the portal refused a file chooser", error);
                } else {
                    let reason = if error.is_null() || (*error).message.is_null() {
                        String::from("the portal refused it")
                    } else {
                        CStr::from_ptr((*error).message)
                            .to_string_lossy()
                            .into_owned()
                    };
                    if !error.is_null() {
                        (portal.error_free)(error);
                    }
                    portal.fall_back(symbols, request, &reason);
                }
            } else {
                (portal.variant_unref)(reply);
            }
        }
        release(request);
    }));
}

extern "C" fn on_response(
    _connection: *mut c_void,
    _sender: *const c_char,
    _path: *const c_char,
    _interface: *const c_char,
    _signal: *const c_char,
    parameters: *mut c_void,
    data: *mut c_void,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        let request = data.cast::<Request>();
        let Some((symbols, portal)) = portal() else {
            return;
        };
        if (*request).done {
            return;
        }
        hold(request);
        portal.answer(symbols, request, parameters);
        release(request);
    }));
}

extern "C" fn release_subscription(data: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        release(data.cast::<Request>());
    }));
}

/// The dialog takes a moment to report a file in a folder it has not loaded.
extern "C" fn poll_dialog(data: *mut c_void) -> GBoolean {
    let again = match catch_unwind(AssertUnwindSafe(|| unsafe {
        let request = data.cast::<Request>();
        let Some((symbols, portal)) = portal() else {
            release(request);
            return false;
        };
        if (*request).done {
            release(request);
            return false;
        }
        if portal.reports_choice(symbols, request) {
            finish_with(symbols, request, Answer::Accept);
            release(request);
            return false;
        }
        (*request).polls += 1;
        if (*request).polls >= MAX_POLLS {
            log!("the file chooser never reported the chosen file, it answers cancel");
            finish_with(symbols, request, Answer::Cancel);
            release(request);
            return false;
        }
        true
    })) {
        Ok(again) => again,
        Err(_) => {
            let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
                release(data.cast::<Request>());
            }));
            false
        }
    };
    GBoolean::from(again)
}

/// The application destroyed the dialog while COSMIC's chooser was open.
extern "C" fn on_dialog_destroyed(_dialog: *mut c_void, data: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        let request = data.cast::<Request>();
        let Some((symbols, portal)) = portal() else {
            return;
        };
        if (*request).done {
            return;
        }
        portal.close(request);
        finish(symbols, request);
    }));
}
