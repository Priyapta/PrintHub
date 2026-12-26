# PrintHub — Implementation Roadmap

This roadmap defines an incremental, testable path from an empty Rust repository to a direct-network-printing MVP. Treat each phase as a gate: finish and verify it before starting the next. Do not generate a full application in one AI request.

Architecture: docs/ARCHITECTURE.md  
Mandatory coding rules: repository-root AGENTS.md

## Phase 0 — Foundation and scope

Objective: establish a buildable empty workspace, not an application.

- [x] Use Linux as the initial platform and PrintHub as project/binary name (`printhub`).
- [ ] Confirm the intended license with the maintainer (Apache-2.0 remains a proposal).
- [x] Place architecture and roadmap in docs/ and AGENTS.md in repository root.
- [x] Initialize Git and Cargo workspace containing printer-core, printer-engine and printer-cli.
- [x] Use current installed stable Rust with a compatible edition; document toolchain requirements.
- [x] Define minimal dependencies; document candidate licenses and get approval before adding them.
- [x] Add README, .gitignore and a provider-independent CI check script (`ci/check.sh`).
- [ ] Connect the check script to a hosting CI provider when selected.
- [ ] Create a license file only after the license decision is approved.

Deliverable: compiling workspace with CLI help or a minimal command.

Gate:
- cargo fmt --all -- --check
- cargo check --workspace
- cargo clippy --workspace --all-targets -- -D warnings
- cargo test --workspace

Commit suggestion: `chore: initialize Rust printer workspace`

## Phase 1 — Domain model and contracts

Objective: establish a protocol-independent core.

- [x] Implement basic device identifiers, validated endpoint types, printer and capability models.
- [x] Define status, typed errors, print options and job identity.
- [x] Define minimal DiscoveryProvider and PrinterBackend traits required by upcoming phases.
- [x] Implement a small independently written fake backend in tests.
- [x] Test missing/unknown capabilities, invalid endpoints and errors.
- [x] Do not implement vendor logic, networking or GUI yet.

Gate: domain tests pass without hardware or networking; core has no dependency on engine/CLI.

Commit: `feat: add printer domain models and ports`

## Phase 2 — Network discovery

Objective: list compatible advertised network printers.

- [x] Review public mDNS/DNS-SD specifications and approved crate API docs.
- [x] Implement a bounded browse of _ipp._tcp.local. and _ipps._tcp.local.
- [x] Resolve appropriate records, host, port and resource path.
- [x] Handle duplicate events, disappearance, multiple addresses, malformed metadata and timeouts.
- [x] Add manual printer URI input path for non-discoverable devices.
- [x] Implement CLI discover command, with a sensible timeout.
- [x] Write synthetic event tests, no copied fixtures.

Example intended command: `printhub discover --timeout 5`

Gate: a synthetic service is detected reproducibly; no devices returns a normal empty result; manually test local network when permitted. Missing device is documented rather than reported as proof of incompatibility. This step does not send print jobs.

Commit: `feat: discover IPP printers via DNS-SD`

Validation record: `sh ci/check.sh` passes (15 tests total). Synthetic discovery
events cover resolution, duplicates, updates, disappearance, malformed metadata,
and bounded result count. A short live browse completed with no printers found
from the test environment; device compatibility is still unverified. See
`docs/PHASE_2_VALIDATION.md`.

## Phase 3 — Printer communication and capabilities

Additional maintainer-requested task completed after Phase 2: `printhub wifi list`
lists nearby Wi-Fi access points through installed nmcli without changing
connections. This does not implement IPP communication or dual Wi-Fi.
Validation: `sh ci/check.sh` passes (16 tests), including a synthetic nmcli
integration test. Dependency and command behavior are recorded in
`docs/dependencies.md` and `docs/ARCHITECTURE.md`.

Objective: read the actual printer's features using IPP.

- [x] Review RFC 8010/8011 and approved HTTP/TLS transport public API documentation; independently implement the selected IPP encoding subset.
- [x] Implement IPP adapter with bounded timeouts, validation and secure IPPS policy.
- [x] Implement Get-Printer-Attributes.
- [x] Map advertised printer name, make/model, document formats, media, copies, sides, color and status where available.
- [x] Preserve unknown or absent attributes; handle non-OK responses and malformed replies.
- [x] Add info and capabilities CLI commands.
- [x] Write independent simulated response fixtures and error tests.

Example intended commands:
- `printhub info --uri ipp://printer.local/ipp/print`
- `printhub capabilities --uri ipp://printer.local/ipp/print`

The URI above is illustrative only; use the actual advertised or user-provided endpoint.

Gate: normalized attributes match an independent simulator response; conduct read-only tests on at least one real compatible device when available.

Commit: `feat: retrieve and normalize IPP printer capabilities`

Implementation validation: all four workspace checks pass with 30 tests,
including independent loopback IPP fixtures. A separate local self-signed TLS
probe confirmed certificate rejection before HTTP/IPP and no downgrade/retry.
Read-only real-printer testing and live mDNS hostname resolution remain pending;
the hardware gate is not yet fulfilled. See `docs/PHASE_3_VALIDATION.md`.

## Phase 4 — Minimal direct printing

Objective: submit one valid document to a compatible device.

- [x] Implement document input validation and bounded streaming or reads.
- [x] Detect/verify media type; select only a device-supported format.
- [x] Validate requested copies, media, color and duplex against capabilities.
- [x] Implement Print-Job with explicit selected endpoint.
- [x] Return printer job ID/URI where supplied; distinguish accepted and completed.
- [x] Return actionable errors for unsupported formats or unavailable devices.
- [x] Do not implement automatic conversion yet.
- [x] Avoid retrying ambiguous submissions that could produce duplicate prints.
- [x] Require user opt-in for actual physical test pages.

Example intended command:
`printhub print sample.pdf --uri ipp://printer.local/ipp/print`

Gate: fake IPP server receives one expected request; unsupported format produces no submission; with permission, print a test document on a compatible device. If hardware is unavailable, mark physical testing pending.

Commit: `feat: submit capability-validated IPP print jobs`

Implementation validation: independent loopback tests cover one Print-Job,
unchanged document bytes, capability rejection without submission, job identity,
explicit IPP rejection, and ambiguous replies without retry. Physical printing
has not been performed; hardware validation remains pending explicit opt-in.
The maintainer requested continuing Phase 4 on Wi-Fi; earlier hardware coverage
is not represented as passed. See `docs/PHASE_4_VALIDATION.md`.

## Phase 5 — Job management and hardening

Objective: support the complete basic printing lifecycle.

- [x] Implement Get-Job-Attributes and Cancel-Job when printer supports them.
- [x] Expose job status, job ID/URI and cancellation in CLI.
- [x] Handle pending, processing, completed, canceled, aborted and unknown states.
- [x] Add errors for authentication requirements, access refusal, timeout and invalid input.
- [x] Ensure a printer accepting a job is not reported as a completed print.
- [x] Use bounded polling if needed; no infinite loops (one bounded snapshot per command, no polling).
- [x] Improve logs and verify no private print content is recorded (fixed error messages; response bodies are not logged).

Example intended commands:
- `printhub job status --uri <printer-uri> --id <job-id>`
- `printhub job cancel --uri <printer-uri> --id <job-id>`

Gate: tests cover state transitions, cancellation refusal and uncertain submissions. Actual device permissions may limit cancellation.

Commit: `feat: manage IPP job lifecycle`

Implementation validation: all four workspace checks pass with 49 tests. New
synthetic loopback cases cover accepted→pending→processing→completed, delayed
cancellation, other/unknown states, refusals, authentication, missing history,
invalid input/responses, deadlines, and uncertain cancellation without retry.
Continued at the maintainer's request; earlier physical-printing gates remain
pending. No real device was contacted for Phase 5. See `docs/PHASE_5_VALIDATION.md`.

## Phase 6 — Public MVP release

Objective: release a trustworthy CLI, not claim all printers are supported.

- [ ] Test Linux installation and clean builds.
- [ ] Complete CI formatting, lint and tests.
- [ ] Review dependencies including transitive licenses, native libraries and compliance obligations.
- [ ] Check vulnerability advisories with approved tools and document unresolved findings.
- [ ] Validate on more than one vendor when hardware is available.
- [ ] Document installation, examples, network prerequisites and known limitations.
- [ ] Record tested and untested devices in compatibility matrix.
- [ ] Review original-code provenance and required notices.
- [ ] Get maintainer approval before publishing or tagging an external release.

MVP acceptance:
- Discovery or manual URI can identify a printer.
- Capabilities are derived from the printer, not assumed by brand.
- Supported documents print via direct IPP.
- Remote job status can be queried.
- Cancellation is supported where device and permissions allow.
- No vendor apps needed for tested direct-IPP workflows.
- Build, CI, dependency review and documentation are complete.
- No claim of universal compatibility without validation.

Commit: `docs: prepare CLI MVP release`

## Phase 7 — Format interoperability

After MVP:
- [ ] Evaluate safe document rendering/conversion dependencies.
- [ ] Add conversion to supported generic formats (e.g. PWG Raster) only after license review.
- [ ] Test print quality, orientation, media selection, format rejection and large file handling.

Gate: output format is validated against advertised capabilities; do not claim all document formats.

## Phase 8 — Original desktop application

- [ ] Add Tauri desktop app and original UI design.
- [ ] Reuse engine API rather than reimplementing printer logic in frontend.
- [ ] Implement printer list, add manually, status, print options, job status and error display.
- [ ] Provide accessible controls, progress indicators and explicit print confirmation.
- [ ] Verify least-privilege filesystem/network access.
- [ ] Package and test Linux first, then Windows/macOS separately.

Gate: desktop and CLI exhibit equivalent core behavior.

## Phase 9 — Broader device support

Introduce individually, behind appropriate adapters:
- IPP-over-USB support.
- Platform print APIs or CUPS fallback.
- eSCL/WSD scanning.
- Additional ink/toner monitoring.
- Mobile application support.
- Vendor-specific extensions only with documented authorized interfaces and approved licensing.

Each addition needs an ADR, dependency review, feature-specific tests and documented limitations.

## Working cadence for AI-assisted implementation

1. Human selects a single phase/task.
2. AI reads AGENTS.md, architecture, roadmap and relevant existing local code.
3. AI summarizes scope, proposed files, test cases, dependency requirements and uncertainties.
4. AI requests approval if it needs a new dependency, a license change, external source inspection or scope expansion.
5. AI implements a small original change and independently authored tests.
6. AI runs local checks without unauthorized network/device operations.
7. AI reports changed files, commands/results, deferred issues and license/provenance notes.
8. Human reviews the diff and decides whether to commit or advance.

When a test fails, fix the root cause instead of skipping validation or expanding scope.

## Test and compatibility record template

| Manufacturer/model | Firmware | Transport | Discovery | Attributes | Print formats tested | Job status/cancel | Result/notes |
|---|---|---|---|---|---|---|---|
| Simulator (independent fixture) | N/A | IPP | Pending | Pending | Pending | Pending | Not tested yet |
| Real device (fill when tested) | Unknown | Unknown | Pending | Pending | Pending | Pending | Not tested yet |

Mark each feature Pass / Fail / Unsupported / Untested with evidence. Do not store device serial numbers or private document material in the repository.
