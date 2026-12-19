# libcosmic-gtk

Brings the **libcosmic** visual language — frosted glass, live COSMIC palette,
typography, corner radii, spacing, and widget styling — to GTK 3, GTK 4, and
libadwaita applications.

![GTK widgets styled with libcosmic-gtk following COSMIC's dark theme and frosted glass](docs/showcase.png)

## What it does

`libcosmic-gtk` is a lightweight, zero-dependency GIO module (`liblibcosmic_gtk.so`)
that loads into GTK 3 and GTK 4 processes on Wayland. It reads your live COSMIC
settings (`~/.config/cosmic/`) and translates them into GTK stylesheets and
compositor blur requests:

- **Frosted glass**: requests `ext_background_effect_manager_v1` blur from
  `cosmic-comp` and applies the configured window, sidebar, and secondary-pane
  opacities (turning maximized/fullscreen windows solid when
  `frosted_maximized_apps` is off).
- **Full widget styling**: styles buttons, entries, search fields, dropdowns,
  combo boxes, switches, sliders, spin buttons, checks/radios, tabs, lists,
  tables (`GtkTreeView` and `GtkColumnView`), menus, popovers (without tails),
  dialogs, toasts, scrollbars, header bars, and sidebars according to
  libcosmic's rules and spacing scale.
- **COSMIC's file chooser**: a `GtkFileChooserDialog` opens COSMIC's file
  chooser (`xdg-desktop-portal-cosmic`) instead of GTK's own window, and the
  dialog then hands the choice to the application as if it had been clicked.
- **Desktop settings under XWayland**: COSMIC runs no XSETTINGS manager, so a
  GTK application on X11 would open with the light `Adwaita` theme and
  `Adwaita` icons. The module gives it the theme, icons, font, cursor, window
  buttons and the rest from GSettings (and, in GTK 4, the colour scheme and
  accent from the portal), as GDK reads them on Wayland, and follows changes.
- **Live reload**: watches COSMIC and GTK config directories via `inotify` so
  theme, accent, density, high-contrast, and frosted-glass changes apply to
  already-open windows immediately.
- **Icon aliases**: maps symbolic icons that GTK requests but COSMIC's icon
  theme lacks (such as spin-button, sidebar-toggle, and password-peek icons) to
  the corresponding COSMIC icons, with Papirus fallback when installed.

Everything follows your COSMIC configuration rather than hardcoding a look. When
frosted glass is disabled — or on X11 / compositors without blur — windows stay
solid and keep working normally.

## Installing

Prebuilt `.deb`, `.rpm`, and Arch Linux (`.pkg.tar.zst`) packages are published
on the [Releases](https://github.com/silvaivanilto/libcosmic-gtk/releases) tab.
They install the system GIO module and
`/usr/lib/environment.d/95-libcosmic-gtk.conf` (the `GDK_WAYLAND_DISABLE`
setting described below, active from the next login). They do not set up the
per-user parts: for the icon aliases and for Flatpak apps, run
`just icons-enable install-user flatpak-enable` from a source checkout.

The `environment.d` file applies to every session of every user, not only to
COSMIC: in another Wayland desktop, GTK 4.23.3+ applications then leave their
own blur to this module, which only blurs with a COSMIC configuration. To turn
it off, mask it with an empty file of the same name, for everyone in
`/etc/environment.d/` or for one user in `~/.config/environment.d/` (where
`just setup` writes its own copy under that name).

To build from source on a COSMIC Wayland session, you need `git`, `just`, and
Rust 1.82 or newer. On Pop!_OS, Ubuntu, or Debian:

```sh
sudo apt install git just cargo
```

Build and install:

```sh
git clone https://github.com/silvaivanilto/libcosmic-gtk
cd libcosmic-gtk
just setup
```

`just setup` installs:
1. the system GIO module for native applications (`/usr/lib/…/gio/modules/liblibcosmic_gtk.so` or `/usr/lib64/gio/modules/liblibcosmic_gtk.so`);
2. a user copy for Flatpak sandboxes (`~/.local/lib/libcosmic-gtk/liblibcosmic_gtk.so`);
3. global Flatpak overrides (`tools/flatpak.sh enable`) so Flatpak apps pick it up automatically;
4. icon aliases (`~/.local/share/icons/Cosmic`);
5. `~/.config/environment.d/95-libcosmic-gtk.conf` setting `GDK_WAYLAND_DISABLE` so GTK 4.23.3+ does not claim the blur protocol with a misaligned shadow margin.

For a user-only installation without `sudo`:

```sh
just setup-user
```

To remove everything cleanly:

```sh
just uninstall
```

### Recipes

| recipe | does |
| --- | --- |
| `just setup` | full system + Flatpak + session install |
| `just setup-user` | user-only install without root |
| `just uninstall` | removes every installed file, link, and override |
| `just install` | installs the system GIO module |
| `just install-user` | installs the Flatpak-accessible copy |
| `just flatpak-enable` / `flatpak-disable` | manages global Flatpak overrides |
| `just session-enable` | writes `environment.d` and reloads the systemd user manager |
| `just icons-enable` | links missing symbolic icons to COSMIC equivalents (`just uninstall` removes them) |
| `just status` | prints installed paths, blur ownership, and config status |
| `just check` | runs `cargo fmt --check`, `clippy -D warnings`, and all tests |
| `just test-install` | verifies install/repeat/uninstall against a temporary prefix |
| `just deb` | builds a `.deb` package |

## Environment Variables

| variable | effect |
| --- | --- |
| `LIBCOSMIC_GTK_DEBUG=1` | log diagnostics to `stderr` |
| `LIBCOSMIC_GTK_ALPHA=0.78` | force frosted glass at a specific opacity (`0.05`–`1.0`) |
| `LIBCOSMIC_GTK_CSS_EXTRA=file.css` | append custom CSS rules after the generated stylesheet |
| `LIBCOSMIC_GTK_CSS=file.css` | replace the component rules (COSMIC's generated palette is still prepended) |
| `LIBCOSMIC_GTK_NO_CSS=1` | attach Wayland blur only, without loading stylesheets |
| `LIBCOSMIC_GTK_DISABLE=1` | disable the module completely for that process |
| `LIBCOSMIC_GTK_SSD=1` | keep COSMIC's server-side title bars on GTK 3 windows |
| `LIBCOSMIC_GTK_NATIVE_CHOOSER=0` | keep GTK's own file chooser window |

Helpers for testing locally without installing:

- `./tools/try.sh <app>` runs an application with `LIBCOSMIC_GTK_DEBUG=1` against `target/release/liblibcosmic_gtk.so`.
- `./tools/try.sh --content <app>` also loads `examples/content-gtk*.css` to let blur show through text views.
- `flatpak run --env=LIBCOSMIC_GTK_DEBUG=1 <app-id>` enables logging inside Flatpaks.
- `tests/support/sample.py <3|4|adw>` opens a small sample window for GTK 3, GTK 4, or libadwaita.

## Architecture

- `src/lib.rs`: GIO module entry point, single-process claim, session lifecycle, and stylesheet composition.
- `src/cosmic.rs`: RON reader for COSMIC theme/toolkit config (`CosmicTheme.Mode`, `Dark`/`Light`, `CosmicTk`) and palette extraction.
- `src/platform/`: low-level FFI (`ffi.rs`), GLib/GTK symbols (`gtk.rs`), Wayland `ext_background_effect_manager_v1` protocol (`wayland.rs`), and per-window blur lifecycle (`blur.rs`).
- `src/toolkit/`: runtime `dlopen(RTLD_NOLOAD)`/`dlsym` bindings for GTK 3 (`gtk3.rs`), GTK 4 (`gtk4.rs`), popover arrow removal, toolbar icon sizing, sidebar titlebar detection, GTK 3 client-side title bars (`titlebar.rs`), COSMIC's file chooser for file chooser dialogs (`chooser/`), desktop settings under XWayland (`xsettings.rs`), and the early install for when GTK 3 loads after the module (`early.rs`).
- `src/watch.rs`: `inotify` directory watcher integrated into the GLib main loop.
- `src/style/`: stylesheet assembler (`mod.rs`), computed theme variables (`values.rs`), and 150+ structural and visual tests (`tests.rs`).
- `docs/CHANGELOG.md`: the change history (in Portuguese); `AGENTS.md` is the libcosmic visual reference the stylesheets follow.
- `css/`: modular CSS files split into `css/common/`, `css/gtk3/`, and `css/gtk4/`, using `${name}` placeholders resolved from `src/style/values.rs`.

## Limits

- **Self-painting engines**: Gecko (`libxul.so` — Firefox, Thunderbird) and Chromium/Electron paint their own backgrounds; `libxul.so` processes are intentionally left untouched.
- **Separate surfaces**: popovers, menus, tooltips, and `picture` widgets stay opaque by design.
- **XWayland / X11**: XWayland windows in a Wayland session receive colours and widget styling, without blur; pure X11 sessions are left untouched.
- **Toolbar icons (GTK 3)**: every `GtkToolbar` is switched to 16px icons when it is shown, like libcosmic's icon buttons, overriding a size the application set before that.
- **Maximized windows**: with *frosted maximized apps* off in COSMIC, a maximized or fullscreen window turns solid and its blur request is dropped until it is restored.
- **GTK 3 title bars**: on COSMIC, a GTK 3 window without a header bar of its own gets the title bar GTK builds for client-side decorations, as under GNOME, instead of COSMIC's server-side one, which `cosmic-comp` keeps translucent on a maximized window even with *frosted maximized apps* off. `LIBCOSMIC_GTK_SSD=1` keeps COSMIC's. XWayland windows get it too, unless `GTK_CSD` is set.
- **File chooser dialogs**: a `GtkFileChooserDialog` keeps GTK's window when COSMIC's chooser cannot carry its content: an extra or preview widget, a button with a response of its own, *create folder* mode, or, in GTK 3, several folders at once. Choices added with `gtk_file_chooser_add_choice` to a GTK 4 dialog are not shown. If the portal refuses the request, GTK's window opens instead. `LIBCOSMIC_GTK_NATIVE_CHOOSER=0` keeps GTK's window everywhere.
- **Flatpak apps without `just flatpak-enable`**: Flatpak passes `GDK_WAYLAND_DISABLE` from the session into the sandbox, but not `GIO_EXTRA_MODULES`. Without the Flatpak override, a sandboxed GTK 4.23.3+ application neither blurs by itself nor loads this module, so it stays solid.
- **One display per process**: blur is bound to the first display a process opens on Wayland. Windows on a second display of the same process get the stylesheet without glass.
- **GTK 4 fallback palette**: without a COSMIC-generated `gtk.css`, the module asks the GTK theme once, before its own stylesheet goes in, whether it names `window_bg_color`. A GTK theme changed while the application runs is not asked again.
- **User `gtk.css`**: only `gtk.css` files containing `/* GENERATED BY COSMIC */` are followed for palette definitions.

## Acknowledgments

`libcosmic-gtk` began as a fork of
**[libcosmic-gtk-appearance](https://github.com/marcelogomes90/libcosmic-gtk-appearance)**
by **Marcelo Gomes (`marcelogomes90`)**. Huge thanks to the original project for
the foundational GIO module architecture, zero-dependency `dlopen`/`dlsym` FFI
approach, Wayland blur integration (`ext_background_effect_manager_v1`), and
initial COSMIC theme reader that made this project possible.

## License

`LGPL-3.0-or-later`. See [LICENSE](LICENSE).
