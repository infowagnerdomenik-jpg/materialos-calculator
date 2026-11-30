# MaterialOS Rechner (Qt) – Fedora-Paket. Quellpaket: tools/source-tarball.sh, Bau: tools/build-rpm.sh
Name:           materialos-rechner
Version:        %%VERSION%%
Release:        1%{?dist}
Summary:        Material 3 Expressive calculator
Summary(de):    Rechner im Stil von Material 3 Expressive
License:        MIT AND OFL-1.1 AND Apache-2.0
URL:            https://materialos.de
Source0:        %{name}-%{version}.tar.gz

BuildRequires:  cmake ninja-build gcc-c++ cargo rust
BuildRequires:  qt6-qtbase-devel qt6-qtbase-private-devel qt6-qtdeclarative-devel qt6-qtsvg-devel
BuildRequires:  desktop-file-utils libappstream-glib
Requires:       qt6-qtdeclarative qt6-qtsvg qt6-qtwayland

%description
A calculator in Material 3 Expressive with history, memory, scientific functions and endlessly
scrollable results. No internet, no permissions. The calculator key of the keyboard opens it (KDE).

%description -l de
Ein Rechner in Material 3 Expressive mit Verlauf, Zahlenspeicher, wissenschaftlichen Funktionen und
endlos scrollbaren Ergebnissen. Ohne Internet, ohne Berechtigungen. Die Rechner-Taste der Tastatur
öffnet ihn (KDE).

%global debug_package %{nil}
# eigene Kennung (Desktop-Datei, Icon, AppStream), damit das Flatpak (de.materialos.qt.Calculator) daneben passt
%global desktop_id de.materialos.qt.Calculator.rpm

%prep
%autosetup -n %{name}-%{version}

%build
cmake -S m3e-qt -B build -G Ninja -DCMAKE_BUILD_TYPE=Release -DRECHNER_TEST_HOOKS=OFF \
      -DM3E_ROOT="$PWD/m3e" -DRECHNER_DESKTOP_ID=%{desktop_id}
cmake --build build

%install
install -Dm755 build/apps/rechner/rechner %{buildroot}%{_bindir}/materialos-rechner
install -Dm644 m3e-qt/apps/rechner/icon/rechner-rund.svg \
        %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/%{desktop_id}.svg
mkdir -p %{buildroot}%{_datadir}/applications %{buildroot}%{_metainfodir}
sh m3e-qt/tools/desktop-entry.sh materialos-rechner %{desktop_id} "$PWD/m3e" | sed 's/^StartupWMClass=.*/StartupWMClass=%{desktop_id}/' \
        > %{buildroot}%{_datadir}/applications/%{desktop_id}.desktop
sed -e 's/@VERSION@/%{version}/' -e "s/@DATE@/$(date +%%F)/" -e 's/de\.materialos\.qt\.Calculator/%{desktop_id}/g' \
        m3e-qt/packaging/linux/de.materialos.qt.Calculator.metainfo.xml \
        > %{buildroot}%{_metainfodir}/%{desktop_id}.metainfo.xml

%check
desktop-file-validate %{buildroot}%{_datadir}/applications/%{desktop_id}.desktop

%files
%license m3e-qt/LICENSE m3e-qt/LICENSES m3e-qt/THIRD_PARTY.md
%{_bindir}/materialos-rechner
%{_datadir}/applications/%{desktop_id}.desktop
%{_datadir}/icons/hicolor/scalable/apps/%{desktop_id}.svg
%{_metainfodir}/%{desktop_id}.metainfo.xml

%changelog
* %%CHANGELOG_DATE%% MaterialOS - %%VERSION%%-1
- Version %%VERSION%%
