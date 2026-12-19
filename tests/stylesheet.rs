// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo Gomes
// Copyright (C) 2026 Ivanilton Santos

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use libcosmic_gtk::cosmic::{self, Decorations, Glass, Radii};
use libcosmic_gtk::style;

const SKIPPED: i32 = 77;

/// Set in CI, where GTK 3, GTK 4 and libadwaita are installed: a toolkit that
/// cannot be checked there is a failure, not a skip. The COSMIC palette only
/// exists on a COSMIC desktop, so its absence still only skips.
const REQUIRE_TOOLKITS: &str = "LIBCOSMIC_GTK_REQUIRE_TOOLKITS";

fn themes() -> Vec<(&'static str, Option<Decorations>)> {
    let mut high_contrast = Decorations::default_dark();
    high_contrast.is_high_contrast = true;
    let mut square = Decorations::default_dark();
    square.radii = Radii {
        xs: 2.0,
        s: 2.0,
        m: 2.0,
        l: 2.0,
        xl: 2.0,
    };
    vec![
        ("no-theme", None),
        ("cosmic-dark", Some(Decorations::default_dark())),
        ("cosmic-light", Some(Decorations::default_light())),
        ("cosmic-hc", Some(high_contrast)),
        ("cosmic-square", Some(square)),
    ]
}

fn glasses() -> Vec<(&'static str, Glass)> {
    let mut found = Vec::new();
    for (name, window, sidebar, secondary) in
        [("tinted", 0.76, 1.0, 1.0), ("translucent", 0.6, 0.7, 0.85)]
    {
        for opaque_when_maximized in [false, true] {
            found.push((
                if opaque_when_maximized {
                    name
                } else {
                    "always-frosted"
                },
                Glass {
                    window_opacity: window,
                    sidebar_opacity: sidebar,
                    secondary_opacity: secondary,
                    opaque_when_maximized,
                },
            ));
        }
    }
    found
}

/// One generated stylesheet, and the GTK versions it is handed to: the first
/// line tells `validate.py`, which skips it under any other GTK.
struct Generated {
    name: String,
    requires: &'static str,
    body: String,
}

fn sheets(toolkit: &str) -> Vec<Generated> {
    let mut built = Vec::new();
    let mut glass_settings: Vec<(String, Option<Glass>)> = vec![("no-glass".into(), None)];
    for (at, (name, glass)) in glasses().into_iter().enumerate() {
        glass_settings.push((format!("{name}-{at}"), Some(glass)));
    }
    for (glass_name, glass) in &glass_settings {
        for (theme_name, theme) in themes() {
            let overrides = theme
                .as_ref()
                .map(style::palette_overrides)
                .unwrap_or_default();
            let name = format!("{toolkit}-{glass_name}-{theme_name}");
            if toolkit == "gtk3" {
                let lo = theme
                    .as_ref()
                    .map(style::libreoffice_toolbar)
                    .unwrap_or_default();
                built.push(Generated {
                    name: format!("{name}.css"),
                    requires: "",
                    body: format!(
                        "{overrides}{}{lo}",
                        style::gtk3(glass.as_ref(), theme.as_ref())
                    ),
                });
                continue;
            }
            for (suffix, requires, sheet) in [
                (
                    "before-4.16",
                    "gtk<4.16",
                    style::gtk4_before_4_16(glass.as_ref(), theme.as_ref()),
                ),
                (
                    "4.16",
                    "gtk>=4.16",
                    style::gtk4(glass.as_ref(), theme.as_ref(), false),
                ),
                (
                    "gtk-blur",
                    "gtk>=4.23.3",
                    style::gtk4(glass.as_ref(), theme.as_ref(), true),
                ),
            ] {
                built.push(Generated {
                    name: format!("{name}-{suffix}.css"),
                    requires,
                    body: format!("{overrides}{sheet}"),
                });
            }
        }
    }
    built
}

fn config_dir_of(toolkit: &str) -> &'static str {
    if toolkit == "gtk3" {
        "gtk-3.0"
    } else {
        "gtk-4.0"
    }
}

/// The palette the library always falls back on when COSMIC has generated
/// none: the GTK 3 one. GTK 4's depends on the theme it runs with, so
/// `validate.py` asks the theme, as the library does (`FALLBACK_PALETTE`).
fn fallback_of(toolkit: &str) -> &'static str {
    if toolkit == "gtk3" {
        style::GTK3_FALLBACK_PALETTE
    } else {
        ""
    }
}

/// Where `validate.py` finds the GTK 4 fallback palette.
const FALLBACK_PALETTE: &str = "LIBCOSMIC_GTK_FALLBACK_PALETTE";

fn matrix_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("target/stylesheet-matrix")
}

/// Writes every stylesheet of `toolkit`, after COSMIC's palette when one is
/// given and after the library's fallback palette otherwise.
fn write_group(group: &str, toolkit: &str, palette: Option<&str>) -> PathBuf {
    let directory = matrix_root().join(group).join(toolkit);
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).expect("a directory for the generated stylesheets");
    for sheet in sheets(toolkit) {
        let prelude = palette.unwrap_or_else(|| fallback_of(toolkit));
        let header = if sheet.requires.is_empty() {
            String::new()
        } else {
            format!("/* requires: {} */\n", sheet.requires)
        };
        fs::write(
            directory.join(sheet.name),
            format!("{header}{prelude}{}", sheet.body),
        )
        .expect("a stylesheet");
    }
    directory
}

fn validate(
    toolkit: &str,
    directory: &Path,
    empty_config: Option<&Path>,
) -> Result<String, String> {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/validate.py");
    let mut command = Command::new("python3");
    command.arg(&script).arg(toolkit).arg(directory);
    if let Some(config) = empty_config {
        command.env("XDG_CONFIG_HOME", config);
        let fallback = Path::new(env!("CARGO_MANIFEST_DIR")).join("css/gtk4/fallback-palette.css");
        command.env(FALLBACK_PALETTE, fallback);
    }
    let output = match command.output() {
        Ok(output) => output,
        Err(error) => return Err(format!("python3 could not run: {error}")),
    };
    let report = String::from_utf8_lossy(&output.stdout).trim().to_string();
    match output.status.code() {
        Some(0) => Ok(report),
        Some(code) if code == SKIPPED => Err(report),
        Some(2) | None => Err(format!("the validator could not run: {report}")),
        Some(_) => panic!("{toolkit}: {report}"),
    }
}

fn empty_config() -> PathBuf {
    let directory = matrix_root().join("empty-config");
    fs::create_dir_all(&directory).expect("an empty config home");
    directory
}

#[test]
fn every_stylesheet_parses_and_names_only_colours_the_toolkit_defines() {
    let empty = empty_config();
    let required = std::env::var_os(REQUIRE_TOOLKITS).is_some();
    let mut checked = 0;
    let mut skipped = Vec::new();
    let mut missing = Vec::new();

    for (toolkit, source) in [("gtk3", "gtk3"), ("gtk4", "gtk4"), ("adw", "gtk4")] {
        let reserve = write_group("no-palette", toolkit, None);
        match validate(toolkit, &reserve, Some(&empty)) {
            Ok(report) => {
                checked += 1;
                println!("no palette, {report}");
            }
            Err(reason) => missing.push(format!("{toolkit} without a palette: {reason}")),
        }

        let Some(palette) = cosmic::palette(config_dir_of(source)) else {
            skipped.push(format!(
                "{toolkit} with a palette: COSMIC has not generated {}/gtk.css",
                config_dir_of(source)
            ));
            continue;
        };
        let followed = write_group("with-palette", toolkit, Some(&palette));
        match validate(toolkit, &followed, None) {
            Ok(report) => {
                checked += 1;
                println!("COSMIC palette, {report}");
            }
            Err(reason) => skipped.push(format!("{toolkit} with a palette: {reason}")),
        }
    }

    assert!(
        !required || missing.is_empty(),
        "{REQUIRE_TOOLKITS} is set, but these could not be checked:\n{}",
        missing.join("\n")
    );
    for reason in missing.iter().chain(&skipped) {
        println!("skipped: {reason}");
    }
    if checked == 0 {
        println!("no toolkit could be checked, nothing was verified");
    }
}
