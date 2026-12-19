// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo Gomes
// Copyright (C) 2026 Ivanilton Santos

//! XWayland: the desktop's settings, as GDK reads them on Wayland.
//!
//! On Wayland, GDK takes the theme, icons, font, cursor, window buttons and
//! the rest from GSettings (`gdkscreen-wayland.c` in GTK 3,
//! `gdksettings-wayland.c` in GTK 4), and GTK 4 also takes the colour scheme,
//! accent colour, contrast and reduced motion from the portal's
//! `org.freedesktop.appearance`. On X11, GDK waits for them from an XSETTINGS
//! manager, which COSMIC does not run: a GTK application under XWayland opens
//! with the light `Adwaita` theme, `Adwaita` icons and a `menu:` button. So
//! when the display is X11, the same values, from the same places, go into
//! `GtkSettings`, and follow their changes. That happens once GDK opens the
//! display, before the first window is drawn, so none changes theme as it
//! opens.

use std::ffi::{c_char, c_double, c_int, c_uint, c_ulong, c_void, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use crate::log;
use crate::platform::ffi::{resolve, GBoolean, GType, Library};
use crate::platform::gtk::Gtk;
use crate::toolkit::Generation;

const ENV_DESKTOP: &str = "XDG_CURRENT_DESKTOP";
const COSMIC_DESKTOP: &str = "COSMIC";
/// On `GtkWindow`'s type: one owner per process, even with two copies of this
/// library loaded (system and Flatpak).
const OWNER_KEY: &CStr = c"libcosmic-gtk-xsettings";
const CHANGED_SIGNAL: &CStr = c"changed";
const DISPLAY_OPENED_SIGNAL: &CStr = c"display-opened";
/// `G_PRIORITY_HIGH`: ahead of GTK's drawing.
const PRIORITY_HIGH: c_int = -100;
const PORTAL_BUS_NAME: &CStr = c"org.freedesktop.portal.Desktop";
const PORTAL_PATH: &CStr = c"/org/freedesktop/portal/desktop";
const SETTINGS_INTERFACE: &CStr = c"org.freedesktop.portal.Settings";
const READ_ALL_METHOD: &CStr = c"ReadAll";
const SETTING_CHANGED_SIGNAL: &CStr = c"SettingChanged";
const APPEARANCE: &CStr = c"org.freedesktop.appearance";
/// `G_BUS_TYPE_SESSION`.
const SESSION_BUS: c_int = 2;
/// `G_PARAM_WRITABLE`.
const PARAM_WRITABLE: c_uint = 1 << 1;
/// Fundamental types (`gtype.h`).
const TYPE_BOOLEAN: GType = 5 << 2;
const TYPE_INT: GType = 6 << 2;
const TYPE_ENUM: GType = 12 << 2;
const TYPE_STRING: GType = 16 << 2;

#[derive(Clone, Copy)]
enum Kind {
    Text,
    Number,
    Flag,
}

/// A GSettings key and the `GtkSettings` property GDK gives it on Wayland.
struct Entry {
    schema: &'static CStr,
    key: &'static CStr,
    property: &'static CStr,
    kind: Kind,
}

const fn entry(
    schema: &'static CStr,
    key: &'static CStr,
    property: &'static CStr,
    kind: Kind,
) -> Entry {
    Entry {
        schema,
        key,
        property,
        kind,
    }
}

const INTERFACE: &CStr = c"org.gnome.desktop.interface";
const MOUSE: &CStr = c"org.gnome.desktop.peripherals.mouse";
const SOUND: &CStr = c"org.gnome.desktop.sound";
const PRIVACY: &CStr = c"org.gnome.desktop.privacy";
const WINDOW_MANAGER: &CStr = c"org.gnome.desktop.wm.preferences";
const A11Y: &CStr = c"org.gnome.desktop.a11y";
const A11Y_INTERFACE: &CStr = c"org.gnome.desktop.a11y.interface";

/// GDK's own table on Wayland, minus what belongs to the backend (the input
/// method module, the Xft rendering settings, which X11 has its own source
/// for, and the fontconfig serial). A property the running GTK lacks is
/// skipped.
const ENTRIES: [Entry; 25] = [
    entry(INTERFACE, c"gtk-theme", c"gtk-theme-name", Kind::Text),
    entry(
        INTERFACE,
        c"gtk-key-theme",
        c"gtk-key-theme-name",
        Kind::Text,
    ),
    entry(INTERFACE, c"icon-theme", c"gtk-icon-theme-name", Kind::Text),
    entry(
        INTERFACE,
        c"cursor-theme",
        c"gtk-cursor-theme-name",
        Kind::Text,
    ),
    entry(
        INTERFACE,
        c"cursor-size",
        c"gtk-cursor-theme-size",
        Kind::Number,
    ),
    entry(INTERFACE, c"font-name", c"gtk-font-name", Kind::Text),
    entry(INTERFACE, c"cursor-blink", c"gtk-cursor-blink", Kind::Flag),
    entry(
        INTERFACE,
        c"cursor-blink-time",
        c"gtk-cursor-blink-time",
        Kind::Number,
    ),
    entry(
        INTERFACE,
        c"cursor-blink-timeout",
        c"gtk-cursor-blink-timeout",
        Kind::Number,
    ),
    entry(
        INTERFACE,
        c"enable-animations",
        c"gtk-enable-animations",
        Kind::Flag,
    ),
    entry(
        INTERFACE,
        c"gtk-enable-primary-paste",
        c"gtk-enable-primary-paste",
        Kind::Flag,
    ),
    entry(
        INTERFACE,
        c"overlay-scrolling",
        c"gtk-overlay-scrolling",
        Kind::Flag,
    ),
    entry(
        MOUSE,
        c"double-click",
        c"gtk-double-click-time",
        Kind::Number,
    ),
    entry(
        MOUSE,
        c"drag-threshold",
        c"gtk-dnd-drag-threshold",
        Kind::Number,
    ),
    entry(SOUND, c"theme-name", c"gtk-sound-theme-name", Kind::Text),
    entry(
        SOUND,
        c"event-sounds",
        c"gtk-enable-event-sounds",
        Kind::Flag,
    ),
    entry(
        SOUND,
        c"input-feedback-sounds",
        c"gtk-enable-input-feedback-sounds",
        Kind::Flag,
    ),
    entry(
        PRIVACY,
        c"recent-files-max-age",
        c"gtk-recent-files-max-age",
        Kind::Number,
    ),
    entry(
        PRIVACY,
        c"remember-recent-files",
        c"gtk-recent-files-enabled",
        Kind::Flag,
    ),
    entry(
        WINDOW_MANAGER,
        c"button-layout",
        c"gtk-decoration-layout",
        Kind::Text,
    ),
    entry(
        WINDOW_MANAGER,
        c"action-double-click-titlebar",
        c"gtk-titlebar-double-click",
        Kind::Text,
    ),
    entry(
        WINDOW_MANAGER,
        c"action-middle-click-titlebar",
        c"gtk-titlebar-middle-click",
        Kind::Text,
    ),
    entry(
        WINDOW_MANAGER,
        c"action-right-click-titlebar",
        c"gtk-titlebar-right-click",
        Kind::Text,
    ),
    entry(
        A11Y,
        c"always-show-text-caret",
        c"gtk-keynav-use-caret",
        Kind::Flag,
    ),
    entry(
        A11Y_INTERFACE,
        c"show-status-shapes",
        c"gtk-show-status-shapes",
        Kind::Flag,
    ),
];

/// What GDK's Wayland backend answers itself, in both versions: dialogs put
/// their buttons in a header bar, and the shell shows no desktop icons
/// (COSMIC offers no `gtk_shell1`).
const BACKEND_FLAGS: [(&CStr, bool); 2] = [
    (c"gtk-dialogs-use-header", true),
    (c"gtk-shell-shows-desktop", false),
];

/// `GParamSpec`'s public head.
#[repr(C)]
struct ParamSpec {
    instance: *mut c_void,
    name: *const c_char,
    flags: c_uint,
    value_type: GType,
    owner_type: GType,
}

/// GTK 4's `GdkRGBA`.
#[repr(C)]
struct Rgba {
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
}

type IdleAddFull = extern "C" fn(
    c_int,
    extern "C" fn(*mut c_void) -> GBoolean,
    *mut c_void,
    Option<extern "C" fn(*mut c_void)>,
) -> c_uint;
type ObjectSet = unsafe extern "C" fn(*mut c_void, *const c_char, ...);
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

struct Symbols {
    settings: *mut c_void,
    object_set: ObjectSet,
    find_property: extern "C" fn(*mut c_void, *const c_char) -> *mut ParamSpec,
    type_is_a: extern "C" fn(GType, GType) -> GBoolean,
    rgba_type: Option<GType>,
    signal_connect_data: extern "C" fn(
        *mut c_void,
        *const c_char,
        *const c_void,
        *mut c_void,
        *const c_void,
        c_uint,
    ) -> c_ulong,
    schema_source_get_default: extern "C" fn() -> *mut c_void,
    schema_source_lookup: extern "C" fn(*mut c_void, *const c_char, GBoolean) -> *mut c_void,
    schema_has_key: extern "C" fn(*mut c_void, *const c_char) -> GBoolean,
    schema_unref: extern "C" fn(*mut c_void),
    settings_new_full: extern "C" fn(*mut c_void, *mut c_void, *const c_char) -> *mut c_void,
    settings_get_value: extern "C" fn(*mut c_void, *const c_char) -> *mut c_void,
    variant_type_string: extern "C" fn(*mut c_void) -> *const c_char,
    variant_get_string: extern "C" fn(*mut c_void, *mut usize) -> *const c_char,
    variant_get_int32: extern "C" fn(*mut c_void) -> i32,
    variant_get_uint32: extern "C" fn(*mut c_void) -> u32,
    variant_get_boolean: extern "C" fn(*mut c_void) -> GBoolean,
    variant_get_double: extern "C" fn(*mut c_void) -> c_double,
    variant_get_variant: extern "C" fn(*mut c_void) -> *mut c_void,
    variant_get_child: extern "C" fn(*mut c_void, usize) -> *mut c_void,
    variant_n_children: extern "C" fn(*mut c_void) -> usize,
    variant_lookup_value: extern "C" fn(*mut c_void, *const c_char, *const c_char) -> *mut c_void,
    variant_new: unsafe extern "C" fn(*const c_char, ...) -> *mut c_void,
    variant_unref: extern "C" fn(*mut c_void),
    bus_get_sync: extern "C" fn(c_int, *mut c_void, *mut c_void) -> *mut c_void,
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
        *const c_void,
    ) -> c_uint,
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
        ReplyCallback,
        *mut c_void,
    ),
    call_finish: extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void,
}

// The pointers are GTK's settings object, used on the main thread only.
unsafe impl Send for Symbols {}
unsafe impl Sync for Symbols {}

impl Symbols {
    unsafe fn load(
        library: &Library,
        settings: *mut c_void,
        generation: Generation,
    ) -> Option<Self> {
        let rgba_get_type: Option<extern "C" fn() -> GType> = match generation {
            Generation::Gtk4 => library.symbol(c"gdk_rgba_get_type"),
            Generation::Gtk3 => None,
        };
        Some(Self {
            settings,
            object_set: resolve!(library, c"g_object_set"),
            find_property: resolve!(library, c"g_object_class_find_property"),
            type_is_a: resolve!(library, c"g_type_is_a"),
            rgba_type: rgba_get_type.map(|get_type| get_type()),
            signal_connect_data: resolve!(library, c"g_signal_connect_data"),
            schema_source_get_default: resolve!(library, c"g_settings_schema_source_get_default"),
            schema_source_lookup: resolve!(library, c"g_settings_schema_source_lookup"),
            schema_has_key: resolve!(library, c"g_settings_schema_has_key"),
            schema_unref: resolve!(library, c"g_settings_schema_unref"),
            settings_new_full: resolve!(library, c"g_settings_new_full"),
            settings_get_value: resolve!(library, c"g_settings_get_value"),
            variant_type_string: resolve!(library, c"g_variant_get_type_string"),
            variant_get_string: resolve!(library, c"g_variant_get_string"),
            variant_get_int32: resolve!(library, c"g_variant_get_int32"),
            variant_get_uint32: resolve!(library, c"g_variant_get_uint32"),
            variant_get_boolean: resolve!(library, c"g_variant_get_boolean"),
            variant_get_double: resolve!(library, c"g_variant_get_double"),
            variant_get_variant: resolve!(library, c"g_variant_get_variant"),
            variant_get_child: resolve!(library, c"g_variant_get_child_value"),
            variant_n_children: resolve!(library, c"g_variant_n_children"),
            variant_lookup_value: resolve!(library, c"g_variant_lookup_value"),
            variant_new: resolve!(library, c"g_variant_new"),
            variant_unref: resolve!(library, c"g_variant_unref"),
            bus_get_sync: resolve!(library, c"g_bus_get_sync"),
            signal_subscribe: resolve!(library, c"g_dbus_connection_signal_subscribe"),
            call: resolve!(library, c"g_dbus_connection_call"),
            call_finish: resolve!(library, c"g_dbus_connection_call_finish"),
        })
    }

    /// The writable `GtkSettings` property's type, if this GTK has it.
    unsafe fn property_type(&self, property: &CStr) -> Option<GType> {
        let class = *self.settings.cast::<*mut c_void>();
        let spec = (self.find_property)(class, property.as_ptr());
        let spec = spec.as_ref()?;
        (spec.flags & PARAM_WRITABLE != 0).then_some(spec.value_type)
    }

    unsafe fn set_text(&self, property: &CStr, text: *const c_char) {
        if self.property_type(property) == Some(TYPE_STRING) {
            (self.object_set)(
                self.settings,
                property.as_ptr(),
                text,
                ptr::null::<c_char>(),
            );
        }
    }

    unsafe fn set_number(&self, property: &CStr, number: c_int) {
        if self.property_type(property) == Some(TYPE_INT) {
            (self.object_set)(
                self.settings,
                property.as_ptr(),
                number,
                ptr::null::<c_char>(),
            );
        }
    }

    unsafe fn set_flag(&self, property: &CStr, flag: bool) {
        if self.property_type(property) == Some(TYPE_BOOLEAN) {
            (self.object_set)(
                self.settings,
                property.as_ptr(),
                GBoolean::from(flag),
                ptr::null::<c_char>(),
            );
        }
    }

    unsafe fn set_enum(&self, property: &CStr, value: c_int) {
        let Some(kind) = self.property_type(property) else {
            return;
        };
        if (self.type_is_a)(kind, TYPE_ENUM) != 0 {
            (self.object_set)(
                self.settings,
                property.as_ptr(),
                value,
                ptr::null::<c_char>(),
            );
        }
    }

    /// One GSettings key into its property, as GDK converts it.
    unsafe fn apply(&self, gsettings: *mut c_void, entry: &Entry) {
        let value = (self.settings_get_value)(gsettings, entry.key.as_ptr());
        if value.is_null() {
            return;
        }
        let type_string = CStr::from_ptr((self.variant_type_string)(value)).to_bytes();
        match (entry.kind, type_string) {
            (Kind::Text, b"s") => {
                self.set_text(
                    entry.property,
                    (self.variant_get_string)(value, ptr::null_mut()),
                );
            }
            (Kind::Number, b"i") => {
                self.set_number(entry.property, (self.variant_get_int32)(value))
            }
            (Kind::Number, b"u") => {
                let number =
                    c_int::try_from((self.variant_get_uint32)(value)).unwrap_or(c_int::MAX);
                self.set_number(entry.property, number);
            }
            (Kind::Flag, b"b") => {
                self.set_flag(entry.property, (self.variant_get_boolean)(value) != 0)
            }
            _ => {}
        }
        (self.variant_unref)(value);
    }

    /// Each schema this system has, read and watched. Returns how many keys
    /// were found.
    unsafe fn follow_gsettings(&self) -> usize {
        let source = (self.schema_source_get_default)();
        if source.is_null() {
            return 0;
        }
        let mut found = 0;
        let mut done: Vec<&CStr> = Vec::new();
        for entry in &ENTRIES {
            if done.contains(&entry.schema) {
                continue;
            }
            done.push(entry.schema);
            let schema = (self.schema_source_lookup)(source, entry.schema.as_ptr(), 1);
            if schema.is_null() {
                continue;
            }
            let keys: Vec<&Entry> = ENTRIES
                .iter()
                .filter(|other| other.schema == entry.schema)
                .filter(|other| (self.schema_has_key)(schema, other.key.as_ptr()) != 0)
                .collect();
            if !keys.is_empty() {
                // Kept for the life of the process, to hear its changes.
                let gsettings = (self.settings_new_full)(schema, ptr::null_mut(), ptr::null());
                if !gsettings.is_null() {
                    for key in &keys {
                        self.apply(gsettings, key);
                    }
                    found += keys.len();
                    (self.signal_connect_data)(
                        gsettings,
                        CHANGED_SIGNAL.as_ptr(),
                        on_gsettings_changed as *const c_void,
                        entry.schema.as_ptr().cast_mut().cast(),
                        ptr::null(),
                        0,
                    );
                }
            }
            (self.schema_unref)(schema);
        }
        found
    }

    /// One `org.freedesktop.appearance` key, as GTK 4 converts it.
    unsafe fn apply_appearance(&self, key: &[u8], value: *mut c_void) {
        let type_string = CStr::from_ptr((self.variant_type_string)(value)).to_bytes();
        let raw = || (self.variant_get_uint32)(value);
        match (key, type_string) {
            (b"color-scheme", b"u") => {
                let code = raw();
                if code <= 2 {
                    self.set_enum(c"gtk-interface-color-scheme", (code as c_int) + 1);
                }
            }
            (b"contrast", b"u") => {
                let code = raw();
                if code <= 1 {
                    self.set_enum(c"gtk-interface-contrast", (code as c_int) + 1);
                }
            }
            (b"reduced-motion", b"u") => {
                let code = raw();
                if code <= 1 {
                    self.set_enum(c"gtk-interface-reduced-motion", code as c_int);
                }
            }
            (b"accent-color", b"(ddd)") => self.set_accent(value),
            _ => {}
        }
    }

    unsafe fn set_accent(&self, value: *mut c_void) {
        let (Some(rgba_type), Some(kind)) =
            (self.rgba_type, self.property_type(c"gtk-accent-color"))
        else {
            return;
        };
        if kind != rgba_type || (self.variant_n_children)(value) != 3 {
            return;
        }
        let channel = |index| {
            let child = (self.variant_get_child)(value, index);
            let channel = (self.variant_get_double)(child);
            (self.variant_unref)(child);
            channel as f32
        };
        let accent = Rgba {
            red: channel(0),
            green: channel(1),
            blue: channel(2),
            alpha: 1.0,
        };
        (self.object_set)(
            self.settings,
            c"gtk-accent-color".as_ptr(),
            &raw const accent,
            ptr::null::<c_char>(),
        );
    }

    /// GTK 4: the portal's appearance, read once and then followed.
    unsafe fn follow_portal(&self) {
        let connection = (self.bus_get_sync)(SESSION_BUS, ptr::null_mut(), ptr::null_mut());
        if connection.is_null() {
            return;
        }
        (self.signal_subscribe)(
            connection,
            PORTAL_BUS_NAME.as_ptr(),
            SETTINGS_INTERFACE.as_ptr(),
            SETTING_CHANGED_SIGNAL.as_ptr(),
            PORTAL_PATH.as_ptr(),
            APPEARANCE.as_ptr(),
            0,
            on_setting_changed,
            ptr::null_mut(),
            ptr::null(),
        );
        let namespaces = [APPEARANCE.as_ptr(), ptr::null()];
        let parameters = (self.variant_new)(c"(^as)".as_ptr(), namespaces.as_ptr());
        (self.call)(
            connection,
            PORTAL_BUS_NAME.as_ptr(),
            PORTAL_PATH.as_ptr(),
            SETTINGS_INTERFACE.as_ptr(),
            READ_ALL_METHOD.as_ptr(),
            parameters,
            c"(a{sa{sv}})".as_ptr(),
            0,
            -1,
            ptr::null_mut(),
            on_read_all,
            ptr::null_mut(),
        );
    }
}

static FOLLOWING: OnceLock<Symbols> = OnceLock::new();
static WATCHING_DISPLAYS: AtomicBool = AtomicBool::new(false);
static SCHEDULED: AtomicBool = AtomicBool::new(false);

fn on_cosmic(desktop: &str) -> bool {
    desktop
        .split(':')
        .any(|name| name.eq_ignore_ascii_case(COSMIC_DESKTOP))
}

/// Whether the settings are wanted: on the COSMIC desktop.
pub(crate) fn wanted() -> bool {
    on_cosmic(&std::env::var(ENV_DESKTOP).unwrap_or_default())
}

/// Before any window: once the default display is open, or as soon as GDK
/// opens it (`display-opened`), the settings are applied on the main loop's
/// next turn, at high priority, so before the first window is drawn. Not at
/// once: GTK can load this module while it builds its own `GtkSettings`, and
/// asking for them then would build them again inside. The session start
/// calls this again, which changes nothing once the settings are followed.
pub(crate) unsafe fn install(library: &Library, gtk: &Gtk, _generation: Generation) {
    if FOLLOWING.get().is_some() || !wanted() {
        return;
    }
    if !WATCHING_DISPLAYS.load(Ordering::Acquire) {
        let quark = (gtk.quark_from_static_string)(OWNER_KEY.as_ptr());
        if !(gtk.type_get_qdata)(gtk.window_type, quark).is_null() {
            return;
        }
        if !WATCHING_DISPLAYS.swap(true, Ordering::AcqRel) {
            (gtk.type_set_qdata)(gtk.window_type, quark, OWNER_KEY.as_ptr().cast_mut().cast());
            if let Some(manager_get) =
                library.symbol::<extern "C" fn() -> *mut c_void>(c"gdk_display_manager_get")
            {
                let manager = manager_get();
                if !manager.is_null() {
                    (gtk.signal_connect_data)(
                        manager,
                        DISPLAY_OPENED_SIGNAL.as_ptr(),
                        on_display_opened as *const c_void,
                        ptr::null_mut(),
                        ptr::null(),
                        0,
                    );
                }
            }
        }
    }
    let display_get_default =
        library.symbol::<extern "C" fn() -> *mut c_void>(c"gdk_display_get_default");
    if display_get_default.is_some_and(|get| !get().is_null()) {
        schedule(library);
    }
}

/// The settings applied on the main loop's next turn, once at a time.
unsafe fn schedule(library: &Library) {
    if FOLLOWING.get().is_some() || SCHEDULED.swap(true, Ordering::AcqRel) {
        return;
    }
    let Some(idle_add_full) = library.symbol::<IdleAddFull>(c"g_idle_add_full") else {
        SCHEDULED.store(false, Ordering::Release);
        return;
    };
    idle_add_full(PRIORITY_HIGH, apply_soon, ptr::null_mut(), None);
}

extern "C" fn apply_soon(_data: *mut c_void) -> GBoolean {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        SCHEDULED.store(false, Ordering::Release);
        let Some((library, generation)) = crate::toolkit_in_process() else {
            return;
        };
        let Some(gtk) = Gtk::load(&library) else {
            return;
        };
        let Some(display_get_default) =
            library.symbol::<extern "C" fn() -> *mut c_void>(c"gdk_display_get_default")
        else {
            return;
        };
        follow(&library, &gtk, generation, display_get_default());
    }));
    0
}

/// Once per process, when the display is X11.
unsafe fn follow(library: &Library, gtk: &Gtk, generation: Generation, display: *mut c_void) {
    if FOLLOWING.get().is_some() || display.is_null() {
        return;
    }
    let Some(x11_display_type) =
        library.symbol::<extern "C" fn() -> GType>(c"gdk_x11_display_get_type")
    else {
        return;
    };
    if !gtk.is_a(display, x11_display_type()) {
        return;
    }
    let settings = match generation {
        Generation::Gtk3 => {
            let (Some(default_screen), Some(for_screen)) = (
                library.symbol::<extern "C" fn(*mut c_void) -> *mut c_void>(
                    c"gdk_display_get_default_screen",
                ),
                library.symbol::<extern "C" fn(*mut c_void) -> *mut c_void>(
                    c"gtk_settings_get_for_screen",
                ),
            ) else {
                return;
            };
            let screen = default_screen(display);
            if screen.is_null() {
                return;
            }
            for_screen(screen)
        }
        Generation::Gtk4 => {
            let Some(for_display) = library.symbol::<extern "C" fn(*mut c_void) -> *mut c_void>(
                c"gtk_settings_get_for_display",
            ) else {
                return;
            };
            for_display(display)
        }
    };
    if settings.is_null() {
        return;
    }
    let Some(symbols) = Symbols::load(library, settings, generation) else {
        log!("GSettings symbols missing, XWayland keeps GTK's own settings");
        return;
    };
    if FOLLOWING.set(symbols).is_err() {
        return;
    }
    let Some(symbols) = FOLLOWING.get() else {
        return;
    };
    for (property, flag) in BACKEND_FLAGS {
        symbols.set_flag(property, flag);
    }
    let found = symbols.follow_gsettings();
    if generation == Generation::Gtk4 {
        symbols.follow_portal();
    }
    log!("XWayland: {found} desktop settings follow GSettings, as on Wayland");
}

extern "C" fn on_display_opened(_manager: *mut c_void, _display: *mut c_void, _data: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        if let Some((library, _)) = crate::toolkit_in_process() {
            schedule(&library);
        }
    }));
}

extern "C" fn on_gsettings_changed(
    gsettings: *mut c_void,
    key: *const c_char,
    schema: *mut c_void,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        let Some(symbols) = FOLLOWING.get() else {
            return;
        };
        if key.is_null() || schema.is_null() {
            return;
        }
        let schema = CStr::from_ptr(schema.cast_const().cast());
        let key = CStr::from_ptr(key);
        for entry in ENTRIES
            .iter()
            .filter(|entry| entry.schema == schema && entry.key == key)
        {
            symbols.apply(gsettings, entry);
        }
    }));
}

extern "C" fn on_read_all(connection: *mut c_void, result: *mut c_void, _data: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        let Some(symbols) = FOLLOWING.get() else {
            return;
        };
        let reply = (symbols.call_finish)(connection, result, ptr::null_mut());
        if reply.is_null() {
            return;
        }
        let namespaces = (symbols.variant_get_child)(reply, 0);
        let appearance =
            (symbols.variant_lookup_value)(namespaces, APPEARANCE.as_ptr(), c"a{sv}".as_ptr());
        if !appearance.is_null() {
            for index in 0..(symbols.variant_n_children)(appearance) {
                let pair = (symbols.variant_get_child)(appearance, index);
                let key = (symbols.variant_get_child)(pair, 0);
                let boxed = (symbols.variant_get_child)(pair, 1);
                let value = (symbols.variant_get_variant)(boxed);
                let name = CStr::from_ptr((symbols.variant_get_string)(key, ptr::null_mut()));
                symbols.apply_appearance(name.to_bytes(), value);
                for variant in [value, boxed, key, pair] {
                    (symbols.variant_unref)(variant);
                }
            }
            (symbols.variant_unref)(appearance);
        }
        (symbols.variant_unref)(namespaces);
        (symbols.variant_unref)(reply);
    }));
}

extern "C" fn on_setting_changed(
    _connection: *mut c_void,
    _sender: *const c_char,
    _path: *const c_char,
    _interface: *const c_char,
    _signal: *const c_char,
    parameters: *mut c_void,
    _data: *mut c_void,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        let Some(symbols) = FOLLOWING.get() else {
            return;
        };
        if (symbols.variant_n_children)(parameters) != 3 {
            return;
        }
        let namespace = (symbols.variant_get_child)(parameters, 0);
        let key = (symbols.variant_get_child)(parameters, 1);
        let boxed = (symbols.variant_get_child)(parameters, 2);
        let value = (symbols.variant_get_variant)(boxed);
        let ns_type = CStr::from_ptr((symbols.variant_type_string)(namespace)).to_bytes();
        let key_type = CStr::from_ptr((symbols.variant_type_string)(key)).to_bytes();
        if ns_type == b"s" && key_type == b"s" {
            let namespace_name =
                CStr::from_ptr((symbols.variant_get_string)(namespace, ptr::null_mut()));
            if namespace_name == APPEARANCE {
                let name = CStr::from_ptr((symbols.variant_get_string)(key, ptr::null_mut()));
                symbols.apply_appearance(name.to_bytes(), value);
            }
        }
        for variant in [value, boxed, key, namespace] {
            (symbols.variant_unref)(variant);
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::{on_cosmic, ENTRIES};

    #[test]
    fn xwayland_settings_follow_the_desktop_only_on_cosmic() {
        assert!(on_cosmic("COSMIC"));
        assert!(on_cosmic("pop:COSMIC"));
        assert!(!on_cosmic("GNOME"));
        assert!(!on_cosmic(""));
    }

    #[test]
    fn each_gsettings_key_feeds_one_property() {
        for (at, entry) in ENTRIES.iter().enumerate() {
            assert!(
                !ENTRIES[at + 1..]
                    .iter()
                    .any(|other| other.schema == entry.schema && other.key == entry.key),
                "{:?} {:?} listed twice",
                entry.schema,
                entry.key
            );
            assert!(entry.property.to_bytes().starts_with(b"gtk-"));
        }
    }
}
