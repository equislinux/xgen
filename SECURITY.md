# Security policy

## Contact

Report security issues privately to:

**X** <x@xscriptor.com>

Do not open a public issue for a suspected vulnerability.

## Supported versions

The current `0.1.x` line (including the `dev` branch) is supported for security
fixes. There is no long-term-support branch yet.

## Scope

Security-relevant areas include:

- generation id validation and path construction;
- restore path handling and package file lists;
- bundle extraction, path traversal and symlink targets;
- `BUNDLE.sha256`, detached signatures and encrypted bundles;
- GPG invocation, passphrase handling and keyring trust;
- state corruption, unsafe permissions or race conditions;
- privileged operations performed by `system.toml` apply;
- boot entry generation and kernel copies on the ESP;
- privilege escalation or arbitrary file write/delete.

## Reporting

Please include:

- affected version or commit;
- the exact command, state layout or bundle that triggers the issue;
- expected and actual behavior;
- whether root or a signed bundle is required;
- a minimal reproduction or proof of concept when possible.

## Response

We will acknowledge the report, reproduce it, assess severity and coordinate a
fix and disclosure timeline with the reporter. Please allow time for a fix
before publishing details. No bug bounty is offered.
