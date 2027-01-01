# Security Policy

## Supported versions

Only the latest release and the `main` branch receive security fixes.

## Reporting a vulnerability

Please do not open a public issue for security problems.

Report privately through GitHub: <https://github.com/Sedi98/MusiQ/security/advisories/new>

Include what you found, how to reproduce it, and the affected version and OS. You can expect an
acknowledgement within a few days. Once a fix is available we will publish an advisory and credit
you unless you prefer otherwise.

## Scope

MusiQ is an offline music player. It reads files you did not necessarily create, and it can change
some of them. Relevant issues include:

- crashes or memory problems triggered by crafted audio, tag, cover art or `.lrc` files
- tag editing or "move to trash" touching files it should not
- unsafe handling of the library, playlist and settings files
- another local user or process abusing the single-instance channel
- the updater installing a file other than the one published in the release (downloads are
  checked against the release's `SHA256SUMS.txt`; releases are not code-signed)
- vulnerabilities in dependencies
