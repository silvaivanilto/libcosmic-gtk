#!/usr/bin/env python3
"""Hand a generated stylesheet to a real GTK parser and check every colour it names."""
import os
import re
import sys
import warnings

warnings.simplefilter("ignore")

TOOLKITS = {
    "gtk3": ("Gtk", "3.0", False),
    "gtk4": ("Gtk", "4.0", False),
    "adw": ("Gtk", "4.0", True),
}
TOKEN = re.compile(r"@([A-Za-z0-9_]+)")
DEFINED = re.compile(r"@define-color\s+([A-Za-z0-9_]+)")
REQUIRES = re.compile(r"/\* requires: gtk(>=|<)([0-9.]+) \*/")


SKIP = 77


def open_toolkit(toolkit):
    namespace, version, adwaita = TOOLKITS[toolkit]
    import gi

    gi.require_version(namespace, version)
    if adwaita:
        gi.require_version("Adw", "1")
    from gi.repository import Gtk

    if adwaita:
        from gi.repository import Adw

        Adw.init()
    else:
        Gtk.init_check()
    from gi.repository import Gdk

    if Gdk.Display.get_default() is None:
        raise RuntimeError(f"{toolkit} could not open a display")
    return Gtk, version


def running_version(Gtk):
    return (Gtk.get_major_version(), Gtk.get_minor_version(), Gtk.get_micro_version())


def applies(text, running):
    """A stylesheet whose first line names a GTK range is only checked there."""
    match = REQUIRES.match(text)
    if not match:
        return True
    bound = tuple(int(part) for part in match.group(2).split("."))
    bound += (0,) * (3 - len(bound))
    return running >= bound if match.group(1) == ">=" else running < bound


THEME_WINDOW_COLOUR = "window_bg_color"


def theme_fallback(Gtk, version):
    """The GTK 4 fallback palette, when the theme does not name the colours.

    The library asks the theme the same question before its stylesheet goes in
    (`Toolkit::fallback_palette`); the GTK 3 one is always in the sheet."""
    path = os.environ.get("LIBCOSMIC_GTK_FALLBACK_PALETTE")
    if version != "4.0" or not path:
        return ""
    if Gtk.Window().get_style_context().lookup_color(THEME_WINDOW_COLOUR)[0]:
        return ""
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def describe(section):
    try:
        return section.to_string()
    except AttributeError:
        return "the stylesheet"


def load(Gtk, version, text):
    problems = []
    provider = Gtk.CssProvider()
    provider.connect(
        "parsing-error",
        lambda _provider, section, error: problems.append(
            f"parse error at {describe(section)}: {error.message}"
        ),
    )
    try:
        if version == "4.0":
            provider.load_from_string(text)
        else:
            provider.load_from_data(text.encode())
    except Exception as error:  # GTK3 raises instead of only signalling
        problems.append(f"parse error: {error}")

    window = Gtk.Window()
    if version == "4.0":
        target = window.get_display()
        Gtk.StyleContext.add_provider_for_display(target, provider, 801)
    else:
        target = window.get_screen()
        Gtk.StyleContext.add_provider_for_screen(target, provider, 801)

    try:
        context = Gtk.Window().get_style_context()
        asked = set(TOKEN.findall(text)) - {"define"} - set(DEFINED.findall(text))
        for name in sorted(asked):
            if not context.lookup_color(name)[0]:
                problems.append(f"undefined colour: @{name}")
    finally:
        if version == "4.0":
            Gtk.StyleContext.remove_provider_for_display(target, provider)
        else:
            Gtk.StyleContext.remove_provider_for_screen(target, provider)
    return problems


def main():
    if len(sys.argv) != 3:
        print("usage: validate.py <gtk3|gtk4|adw> <directory>", file=sys.stderr)
        return 2
    toolkit, directory = sys.argv[1], sys.argv[2]
    sheets = sorted(f for f in os.listdir(directory) if f.endswith(".css"))
    if not sheets:
        print(f"no stylesheets in {directory}", file=sys.stderr)
        return 2
    try:
        Gtk, version = open_toolkit(toolkit)
    except Exception as error:
        print(f"skipping {toolkit}: {error}")
        return SKIP
    running = running_version(Gtk)
    fallback = theme_fallback(Gtk, version)
    failures = 0
    checked = 0
    for sheet in sheets:
        with open(os.path.join(directory, sheet), encoding="utf-8") as handle:
            text = handle.read()
        if not applies(text, running):
            continue
        text = fallback + text
        checked += 1
        for problem in load(Gtk, version, text):
            print(f"{sheet}: {problem}")
            failures += 1
    gtk = ".".join(str(part) for part in running)
    print(
        f"checked {checked} of {len(sheets)} stylesheets under {toolkit} "
        f"(GTK {gtk}{', with the fallback palette' if fallback else ''}), "
        f"{failures} problem(s)"
    )
    if checked == 0:
        print(f"no stylesheet applies to GTK {gtk}", file=sys.stderr)
        return 2
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
