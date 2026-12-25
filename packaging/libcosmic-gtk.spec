%global debug_package %{nil}

%{!?pkg_version:%define pkg_version 0.3.0}

Name:           libcosmic-gtk
Version:        %{pkg_version}
Release:        1%{?dist}
Summary:        Make GTK windows follow the COSMIC appearance settings

License:        LGPL-3.0-or-later
URL:            https://github.com/silvaivanilto/libcosmic-gtk

Requires:       glibc
Requires:       libwayland-client

%description
A GIO module that brings the libcosmic look to GTK 3, GTK 4 and libadwaita
applications: frosted glass when enabled, the live COSMIC palette,
typography, corner radii, spacing and widget styling. The package also
installs an environment.d file that leaves the blur protocol to the module
in GTK 4.23.3 and newer; it takes effect at the next login.

%prep
# Built from the checked-out workspace in CI or local source tree.

%build
cd %{_sourcedir}
cargo build --release --locked

%install
cd %{_sourcedir}
install -D -m 0644 target/release/liblibcosmic_gtk.so %{buildroot}%{_libdir}/gio/modules/liblibcosmic_gtk.so
install -D -m 0644 packaging/95-libcosmic-gtk.conf %{buildroot}%{_prefix}/lib/environment.d/95-libcosmic-gtk.conf
install -D -m 0644 README.md %{buildroot}%{_docdir}/%{name}/README.md
install -D -m 0644 LICENSE %{buildroot}%{_docdir}/%{name}/LICENSE
install -d -m 0755 %{buildroot}%{_datadir}/%{name}/examples
for sheet in examples/*.css; do
    install -D -m 0644 "$sheet" "%{buildroot}%{_datadir}/%{name}/examples/$(basename "$sheet")"
done

%files
%{_libdir}/gio/modules/liblibcosmic_gtk.so
%{_prefix}/lib/environment.d/95-libcosmic-gtk.conf
%{_docdir}/%{name}/README.md
%{_docdir}/%{name}/LICENSE
%{_datadir}/%{name}/examples/*.css

%changelog
* Fri Dec 25 2026 Ivanilton Santos <silvaivanilto@outlook.com> - 0.3.0-1
- Rename package to libcosmic-gtk, add XWayland/file chooser/titlebar support, and fix GTK styling and FFI bugs

* Sun Dec 13 2026 Ivanilton Santos <silvaivanilto@outlook.com> - 0.2.0-1
- Initial libcosmic-gtk RPM package
