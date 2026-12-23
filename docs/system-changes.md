# What Arke changes on your system

Arke is a portable application: it stores settings and cache under a `data` folder next to
`arke.exe` and does not install shell handlers, shortcuts, or a background Windows service unless
you explicitly enable features that still need them.

## Files

- Settings, the search index, logs, and downloaded updates live in `data` next to the executable.
- Passwords for network locations use Windows Credential Manager only when you choose to remember
  them.

## Search service

Settings › Search › Live updates can enable the optional index service. Portable builds do not
register a machine-wide Windows service; use in-process indexing where available.

## Open folders in Arke

Shell integration (replacing File Explorer, Win+E hooks, and related registry writes) is not
available in this build.

