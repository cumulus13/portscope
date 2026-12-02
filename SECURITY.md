# Security policy

## Supported versions

Only the latest released version receives fixes.

## Reporting a vulnerability

Please do not open a public issue. Use GitHub's private vulnerability reporting on the repository
(Security tab, "Report a vulnerability") or email cumulus13@gmail.com with:

* a description and impact,
* steps to reproduce,
* affected version and platform.

You can expect an acknowledgement within a few days.

## Scope notes

* `portscope` is read-only except for `--kill`, which terminates processes after confirmation.
* It never opens network connections and never sends data anywhere.
* Command lines and paths it prints can contain secrets (tokens passed as arguments). Treat JSON/CSV
  exports and pasted output accordingly.
