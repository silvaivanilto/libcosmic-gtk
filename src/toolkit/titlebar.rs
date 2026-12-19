// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo Gomes
// Copyright (C) 2026 Ivanilton Santos

//! GTK 3 client-side title bars in place of COSMIC's server-side ones.
//!
//! COSMIC offers server-side decorations, and GTK 3 takes them for every
//! window without a header bar of its own. `cosmic-comp` then draws the title
//! bar itself, out of reach of the stylesheet: a maximized window keeps a
//! translucent title bar even with `frosted_maximized_apps` off, while the
//! window below it turns solid. GTK 3 on Wayland asks only the compositor
//! (`gdk_wayland_display_prefers_ssd`) and has no switch for it; under
//! XWayland it draws its own only with `GTK_CSD=1`. So a window about to be
//! realized gets the title bar GTK itself builds for client-side decorations
//! (`create_titlebar` in `gtkwindow.c`), as under GNOME, which offers no
//! server-side ones.

use std::ffi::{c_char, c_int, c_uint, c_void, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::OnceLock;

use crate::log;
use crate::platform::ffi::{resolve, GBoolean, GType, Library};
use crate::platform::gtk::Gtk;

/// Keeps COSMIC's server-side title bars.
const ENV_KEEP_SSD: &str = "LIBCOSMIC_GTK_SSD";
const ENV_NO_CSS: &str = "LIBCOSMIC_GTK_NO_CSS";
const ENV_DESKTOP: &str = "XDG_CURRENT_DESKTOP";
/// GTK 3's own switch on X11: when set, GTK decides there by itself.
const ENV_GTK_CSD: &str = "GTK_CSD";
const COSMIC_DESKTOP: &str = "COSMIC";
const TOPLEVEL_WINDOW: c_int = 0;
/// `G_BINDING_SYNC_CREATE`.
const BINDING_SYNC_CREATE: c_uint = 1 << 1;
const TITLE_PROPERTY: &CStr = c"title";
const REALIZE_SIGNAL: &CStr = c"realize";
const REALIZE_OVERRIDE_KEY: &CStr = c"libcosmic-gtk-realize";
const SPACING_PROPERTY: &CStr = c"spacing";
/// The classes GTK gives the title bar it builds itself.
const TITLEBAR_CLASSES: [&CStr; 2] = [c"titlebar", c"default-decoration"];

type ObjectSet = unsafe extern "C" fn(*mut c_void, *const c_char, ...);
type ChainUp = unsafe extern "C" fn(*mut c_void, ...);
type OverrideClassHandler = extern "C" fn(*const c_char, GType, *const c_void);

struct Symbols {
    is_a: extern "C" fn(*mut c_void, GType) -> GBoolean,
    window_type: GType,
    offscreen_window_type: GType,
    wayland_display_type: GType,
    /// Absent from a GTK built without X11.
    x11_display_type: Option<GType>,
    widget_get_realized: extern "C" fn(*mut c_void) -> GBoolean,
    widget_get_display: extern "C" fn(*mut c_void) -> *mut c_void,
    widget_get_style_context: extern "C" fn(*mut c_void) -> *mut c_void,
    widget_show: extern "C" fn(*mut c_void),
    style_context_add_class: extern "C" fn(*mut c_void, *const c_char),
    window_get_window_type: extern "C" fn(*mut c_void) -> c_int,
    window_get_decorated: extern "C" fn(*mut c_void) -> GBoolean,
    window_get_titlebar: extern "C" fn(*mut c_void) -> *mut c_void,
    window_get_title: extern "C" fn(*mut c_void) -> *const c_char,
    window_set_titlebar: extern "C" fn(*mut c_void, *mut c_void),
    prefers_ssd: extern "C" fn(*mut c_void) -> GBoolean,
    header_bar_new: extern "C" fn() -> *mut c_void,
    header_bar_set_title: extern "C" fn(*mut c_void, *const c_char),
    header_bar_set_show_close_button: extern "C" fn(*mut c_void, GBoolean),
    header_bar_set_has_subtitle: extern "C" fn(*mut c_void, GBoolean),
    object_set: ObjectSet,
    chain_from_overridden: ChainUp,
    object_bind_property: extern "C" fn(
        *mut c_void,
        *const c_char,
        *mut c_void,
        *const c_char,
        c_uint,
    ) -> *mut c_void,
    get_application_name: extern "C" fn() -> *const c_char,
}

impl Symbols {
    unsafe fn load(library: &Library, gtk: &Gtk) -> Option<Self> {
        let offscreen_window_get_type: extern "C" fn() -> GType =
            resolve!(library, c"gtk_offscreen_window_get_type");
        let wayland_display_get_type: extern "C" fn() -> GType =
            resolve!(library, c"gdk_wayland_display_get_type");
        let x11_display_get_type: Option<extern "C" fn() -> GType> =
            library.symbol(c"gdk_x11_display_get_type");
        Some(Self {
            is_a: gtk.type_check_instance_is_a,
            window_type: gtk.window_type,
            offscreen_window_type: offscreen_window_get_type(),
            wayland_display_type: wayland_display_get_type(),
            x11_display_type: x11_display_get_type.map(|get_type| get_type()),
            widget_get_realized: resolve!(library, c"gtk_widget_get_realized"),
            widget_get_display: resolve!(library, c"gtk_widget_get_display"),
            widget_get_style_context: resolve!(library, c"gtk_widget_get_style_context"),
            widget_show: resolve!(library, c"gtk_widget_show"),
            style_context_add_class: resolve!(library, c"gtk_style_context_add_class"),
            window_get_window_type: resolve!(library, c"gtk_window_get_window_type"),
            window_get_decorated: resolve!(library, c"gtk_window_get_decorated"),
            window_get_titlebar: resolve!(library, c"gtk_window_get_titlebar"),
            window_get_title: resolve!(library, c"gtk_window_get_title"),
            window_set_titlebar: resolve!(library, c"gtk_window_set_titlebar"),
            prefers_ssd: resolve!(library, c"gdk_wayland_display_prefers_ssd"),
            header_bar_new: resolve!(library, c"gtk_header_bar_new"),
            header_bar_set_title: resolve!(library, c"gtk_header_bar_set_title"),
            header_bar_set_show_close_button: resolve!(
                library,
                c"gtk_header_bar_set_show_close_button"
            ),
            header_bar_set_has_subtitle: resolve!(library, c"gtk_header_bar_set_has_subtitle"),
            object_set: resolve!(library, c"g_object_set"),
            chain_from_overridden: resolve!(library, c"g_signal_chain_from_overridden_handler"),
            object_bind_property: resolve!(library, c"g_object_bind_property"),
            get_application_name: resolve!(library, c"g_get_application_name"),
        })
    }

    unsafe fn is_a(&self, instance: *mut c_void, kind: GType) -> bool {
        !instance.is_null() && (self.is_a)(instance, kind) != 0
    }

    /// A toplevel GTK is about to realize with COSMIC's server-side title bar,
    /// on Wayland or under XWayland.
    unsafe fn takes_server_title_bar(&self, window: *mut c_void) -> bool {
        if !self.is_a(window, self.window_type)
            || self.is_a(window, self.offscreen_window_type)
            || (self.window_get_window_type)(window) != TOPLEVEL_WINDOW
            || (self.widget_get_realized)(window) != 0
            || (self.window_get_decorated)(window) == 0
            || !(self.window_get_titlebar)(window).is_null()
        {
            return false;
        }
        let display = (self.widget_get_display)(window);
        if self.is_a(display, self.wayland_display_type) {
            return (self.prefers_ssd)(display) != 0;
        }
        // XWayland: COSMIC's window manager draws the title bar unless
        // `GTK_CSD` says otherwise, and then GTK follows it.
        self.x11_display_type
            .is_some_and(|x11| self.is_a(display, x11))
            && std::env::var_os(ENV_GTK_CSD).is_none()
    }

    /// GTK's own `create_titlebar`: a header bar with the window's title, no
    /// subtitle row and the window buttons, spacing 0.
    unsafe fn give_title_bar(&self, window: *mut c_void) {
        let header = (self.header_bar_new)();
        if header.is_null() {
            return;
        }
        (self.object_set)(
            header,
            SPACING_PROPERTY.as_ptr(),
            0 as c_int,
            ptr::null::<c_char>(),
        );
        (self.header_bar_set_has_subtitle)(header, 0);
        (self.header_bar_set_show_close_button)(header, 1);
        (self.object_bind_property)(
            window,
            TITLE_PROPERTY.as_ptr(),
            header,
            TITLE_PROPERTY.as_ptr(),
            BINDING_SYNC_CREATE,
        );
        if (self.window_get_title)(window).is_null() {
            (self.header_bar_set_title)(header, (self.get_application_name)());
        }
        let context = (self.widget_get_style_context)(header);
        if !context.is_null() {
            for class in TITLEBAR_CLASSES {
                (self.style_context_add_class)(context, class.as_ptr());
            }
        }
        (self.widget_show)(header);
        (self.window_set_titlebar)(window, header);
        log!("window {window:p} draws its own title bar instead of COSMIC's");
    }
}

static TITLE_BARS: OnceLock<Symbols> = OnceLock::new();

/// Whether this process should trade COSMIC's server-side title bars for
/// GTK's: on the COSMIC desktop, with this library's stylesheet, unless
/// `LIBCOSMIC_GTK_SSD` keeps them.
pub(crate) fn wanted() -> bool {
    let desktop = std::env::var(ENV_DESKTOP).unwrap_or_default();
    wanted_with(
        &desktop,
        std::env::var_os(ENV_KEEP_SSD).is_some(),
        std::env::var_os(ENV_NO_CSS).is_some(),
    )
}

fn wanted_with(desktop: &str, keep_ssd: bool, no_css: bool) -> bool {
    !keep_ssd
        && !no_css
        && desktop
            .split(':')
            .any(|name| name.eq_ignore_ascii_case(COSMIC_DESKTOP))
}

/// Takes over `GtkWindow`'s `realize` class handler, once per process, so
/// that a window gets its title bar just before GTK decides, while realizing
/// it, whether to draw one. A `show` emission hook would come too late:
/// GObject calls hooks after the class handler, and `GtkWindow`'s `show`
/// realizes the window. GTK 3 only: GTK 4 draws its own title bars whatever
/// the compositor offers.
pub(crate) unsafe fn install(library: &Library, gtk: &Gtk) {
    if TITLE_BARS.get().is_some() {
        return;
    }
    // Another copy of this library (system and Flatpak) may be loaded too:
    // GObject allows one override per type and signal.
    let quark = (gtk.quark_from_static_string)(REALIZE_OVERRIDE_KEY.as_ptr());
    if !(gtk.type_get_qdata)(gtk.window_type, quark).is_null() {
        return;
    }
    let (Some(symbols), Some(override_handler)) = (
        Symbols::load(library, gtk),
        library.symbol::<OverrideClassHandler>(c"g_signal_override_class_handler"),
    ) else {
        log!("GTK 3 title bar symbols missing, COSMIC keeps drawing them");
        return;
    };
    if TITLE_BARS.set(symbols).is_err() {
        return;
    }
    (gtk.type_set_qdata)(
        gtk.window_type,
        quark,
        REALIZE_OVERRIDE_KEY.as_ptr().cast_mut().cast(),
    );
    override_handler(
        REALIZE_SIGNAL.as_ptr(),
        gtk.window_type,
        realize_window as *const c_void,
    );
    log!("GTK 3 windows draw their own title bars");
}

/// `GtkWindow`'s `realize`, ours: the title bar first, then GTK's own
/// handler, always.
extern "C" fn realize_window(window: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        if let Some(symbols) = TITLE_BARS.get() {
            if symbols.takes_server_title_bar(window) {
                symbols.give_title_bar(window);
            }
        }
    }));
    // GTK's own handler runs whatever happened above: the override is only
    // in place once the symbols are.
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        if let Some(symbols) = TITLE_BARS.get() {
            (symbols.chain_from_overridden)(window);
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::wanted_with;

    #[test]
    fn client_title_bars_only_on_cosmic_with_the_stylesheet() {
        assert!(wanted_with("COSMIC", false, false));
        assert!(wanted_with("pop:COSMIC", false, false));
        assert!(!wanted_with("KDE", false, false));
        assert!(!wanted_with("GNOME", false, false));
        assert!(!wanted_with("", false, false));
        assert!(!wanted_with("COSMIC", true, false));
        assert!(!wanted_with("COSMIC", false, true));
    }
}
