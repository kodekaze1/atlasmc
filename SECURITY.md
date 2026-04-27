# Security policy

## Reporting a vulnerability

Please report security vulnerabilities **privately**. Do not open a
public GitHub issue.

Preferred channel:

> Open a [Security Advisory](https://github.com/kodekaze1/atlasmc/security/advisories/new)
> on the Atlasmc repository. This gives us a private discussion thread,
> assigns a CVE if appropriate, and keeps a clean audit trail.

Backup channel:

> Email the maintainer at **kodekaze1@gmail.com** with subject prefix
> `[atlasmc-security]`. PGP keys can be exchanged after first contact
> if you prefer encrypted follow-up.

## What to include

- A clear description of the vulnerability and what it allows an
  attacker to do.
- A minimal reproduction (bbox, settings, target world path, etc.) if
  applicable.
- Atlasmc version (`cargo run -- --version` or the GUI footer).
- Operating system and version.
- Any logs that demonstrate the issue, with sensitive data redacted.

## Response targets

- **Acknowledgement**: within 7 days. If you don't hear back in that
  window, please bump the advisory or send a follow-up email — the
  maintainer is solo and reports may occasionally land at a busy time.
- **Initial assessment**: within 14 days.
- **Fix or formal mitigation guidance**: depends on severity, but we
  aim for ≤ 90 days from acknowledgement for confirmed high-severity
  issues.

## Scope

In-scope:

- The Atlasmc desktop application source code (`src/**` in this repo).
- The release pipeline (`.github/workflows/**`) — supply-chain or
  artifact-tampering issues.
- The bundled datapack and behavior pack (`assets/minecraft/**`).
- The marketing website at https://github.com/kodekaze1/atlasmc-web (a
  separate repo with its own SECURITY.md).

Out of scope:

- Vulnerabilities in upstream dependencies — please report those to the
  respective maintainers (or to the
  [RustSec Advisory Database](https://github.com/RustSec/advisory-db)).
  We track via `cargo audit` and pull fixes as upstream patches land.
- Vulnerabilities in upstream Arnis (`louis-e/arnis`) that don't affect
  Atlasmc-modified code paths — please report those to upstream.
- Issues that require an attacker to already have full local access
  (e.g., reading a config file the user wrote) without an Atlasmc-
  specific privilege escalation step.
- Self-XSS or reports requiring social-engineering of the user into
  opening attacker-supplied content as their own world directory.
- Theoretical issues without a demonstrated impact.

## Hall of fame

We will publicly credit reporters who find and responsibly disclose
vulnerabilities, with their permission. Anonymous credit is also fine.

## Telemetry note

For transparency: Atlasmc has no telemetry endpoint configured by
default. The fork removed upstream Arnis's telemetry endpoint entirely.
The consent flag in the GUI remains and defaults to off; turning it on
in this fork has no effect because the URL is empty. If you observe
network traffic from Atlasmc to a telemetry-style endpoint, that's a
report-worthy issue.
