# The station of unifi-evo-usher as an RPM: the files the Debian package
# of the same program has, in the same places. scripts/package.sh builds
# it with rpmbuild and says what is not written here:
#
#   usher_version   the version the workspace carries
#   usher_summary   one line on what the program is
#   usher_tree      the tree to pack, laid out from the root of a file
#                   system
#   usher_config    the list of what the tree has of configuration
#
# Nothing is compiled, stripped or compressed again here: the program is
# the one that was built and proven, to the byte.

%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none

Name:        evo-usher-station
Version:     %{usher_version}
Release:     1
Summary:     %{usher_summary}
License:     MIT AND OFL-1.1
URL:         https://github.com/foonerd/unifi-evo-usher
Packager:    Just a nerd <157698061+foonerd@users.noreply.github.com>

# A static program: it asks nothing of the machine but the system
# manager, which runs it as a satellite and makes the screen's account.
# What a satellite's screen needs beside it, a compositor and a browser,
# is installed where a machine is made one.
AutoReqProv:      no
Requires:         systemd
Requires(post):   systemd
Requires(preun):  systemd
Requires(postun): systemd
Suggests:         cage
Suggests:         chromium
Suggests:         wlr-randr

%description
One static program, installed as /opt/evo/bin/evo-usher-station: it
knows the label printers, and makes a machine a satellite of the usher,
with the satellite as a service (evo-usher-satellite.service) and its
screen (evo-usher-screen.service), told by /etc/evo-usher/station.env.
Neither service is started by the package.

%install
cp -a %{usher_tree}/. %{buildroot}/

%post
# After the files are in place: the account a satellite's screen runs
# as, and the two services known to the machine. Neither is started
# here: a machine is made a satellite by its settings, and by whoever
# starts the services then.
set -e
systemd-sysusers evo-usher-station.conf
if [ -d /run/systemd/system ]; then
  systemctl daemon-reload
fi

%preun
# Before the files go: where the package is removed and not replaced by
# a newer one, the satellite and its screen are stopped and no longer
# started with the machine.
if [ "$1" -eq 0 ] && [ -d /run/systemd/system ]; then
  systemctl disable --now evo-usher-screen.service evo-usher-satellite.service || :
fi

%postun
# After the files are gone. Where a newer package took their place, what
# runs is the old program, and is started again as the new one. What the
# satellite and its screen kept is the operator's and stays, as do
# settings that were changed, which rpm keeps beside their old place as
# .rpmsave. The account stays too, as the owner of what was kept.
if [ -d /run/systemd/system ]; then
  systemctl daemon-reload || :
  if [ "$1" -ge 1 ]; then
    systemctl try-restart evo-usher-satellite.service evo-usher-screen.service || :
  fi
fi

%files -f %{usher_config}
%defattr(-,root,root,-)
%dir /usr/share/licenses/%{name}
%license /usr/share/licenses/%{name}/*
%dir /opt/evo
%dir /opt/evo/bin
/opt/evo/bin/%{name}
/usr/lib/systemd/system/evo-usher-screen.service
/usr/lib/systemd/system/evo-usher-satellite.service
/usr/lib/sysusers.d/evo-usher-station.conf
