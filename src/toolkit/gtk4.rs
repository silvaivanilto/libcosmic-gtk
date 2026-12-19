// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo Gomes
// Copyright (C) 2026 Ivanilton Santos

use std::ffi::{c_char, c_uint, c_void};

use crate::platform::ffi::{resolve, GBoolean, GType, Library};

const BLUR_PROTOCOL_MINOR: c_uint = 24;
/// GTK 4.16 parses `:root` and CSS custom properties.
const CSS_VARIABLES_MINOR: c_uint = 16;
const BLUR_PROTOCOL_PRERELEASE: (c_uint, c_uint) = (23, 3);

pub(crate) struct Symbols {
    pub(super) gtk_owns_blur: bool,
    pub(super) css_variables: bool,
    /// Deprecated since GTK 4.10: optional, so that a GTK without them still
    /// gets the rest of the library.
    pub(super) widget_get_style_context: Option<extern "C" fn(*mut c_void) -> *mut c_void>,
    pub(super) style_context_lookup_color:
        Option<extern "C" fn(*mut c_void, *const c_char, *mut [f32; 4]) -> GBoolean>,
    pub(super) native_get_surface: extern "C" fn(*mut c_void) -> *mut c_void,
    pub(super) surface_get_display: extern "C" fn(*mut c_void) -> *mut c_void,
    pub(super) css_provider_load_from_string: extern "C" fn(*mut c_void, *const c_char),
    pub(super) add_provider_for_display: extern "C" fn(*mut c_void, *mut c_void, c_uint),
    pub(super) popover_type: GType,
    pub(super) popover_set_has_arrow: extern "C" fn(*mut c_void, GBoolean),
    pub(super) window_is_maximized: extern "C" fn(*mut c_void) -> GBoolean,
    pub(super) window_is_fullscreen: extern "C" fn(*mut c_void) -> GBoolean,
}

impl Symbols {
    pub(super) unsafe fn load(library: &Library) -> Option<Self> {
        let minor_version: extern "C" fn() -> c_uint = resolve!(library, c"gtk_get_minor_version");
        let micro_version: extern "C" fn() -> c_uint = resolve!(library, c"gtk_get_micro_version");
        let (minor, micro) = (minor_version(), micro_version());
        let popover_get_type: extern "C" fn() -> GType = resolve!(library, c"gtk_popover_get_type");
        Some(Self {
            gtk_owns_blur: (minor >= BLUR_PROTOCOL_MINOR
                || (minor, micro) >= BLUR_PROTOCOL_PRERELEASE)
                && !crate::claimed_blur(),
            css_variables: minor >= CSS_VARIABLES_MINOR,
            widget_get_style_context: library.symbol(c"gtk_widget_get_style_context"),
            style_context_lookup_color: library.symbol(c"gtk_style_context_lookup_color"),
            native_get_surface: resolve!(library, c"gtk_native_get_surface"),
            surface_get_display: resolve!(library, c"gdk_surface_get_display"),
            css_provider_load_from_string: resolve!(library, c"gtk_css_provider_load_from_string"),
            add_provider_for_display: resolve!(
                library,
                c"gtk_style_context_add_provider_for_display"
            ),
            popover_type: popover_get_type(),
            popover_set_has_arrow: resolve!(library, c"gtk_popover_set_has_arrow"),
            window_is_maximized: resolve!(library, c"gtk_window_is_maximized"),
            window_is_fullscreen: resolve!(library, c"gtk_window_is_fullscreen"),
        })
    }
}
