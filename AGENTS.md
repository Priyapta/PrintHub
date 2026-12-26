# AGENTS.md — PrintHub

These instructions govern AI-assisted contributions to this repository. The project is an original open-source, local-first, cross-vendor printer application written primarily in Rust. Follow this file before planning or editing any code.

## 1. Project documents

- Read docs/ARCHITECTURE.md and docs/IMPLEMENTATION_ROADMAP.md before working.
- Work only on the milestone or issue requested by the maintainer.
- Initial focus: Linux, CLI, network discovery and direct IPP printing.
- Do not assume support for every printer or every feature.

## 2. Mandatory original-code policy

The maintainer explicitly requires original implementation code. The following restrictions are stricter than many open-source licenses and apply even when a third-party license might permit copying.

### Prohibited

- Do not copy, paste, port, transliterate, translate, adapt or closely paraphrase implementation code from existing printer applications, drivers, SDKs, libraries, GitHub/GitLab repositories, gists, tutorials, forums, Stack Overflow or other external source trees.
- Do not use existing applications such as HP Smart, CUPS, printer drivers or scanner projects as source-code templates.
- Do not clone, download, inspect or reverse-engineer existing application implementation code to reproduce it without explicit prior written approval. Approval to inspect is not approval to copy.
- Do not reproduce proprietary UI, branding, assets, firmware, configurations, tests, fixtures, documentation wording or distinctive code structure.
- Do not evade these rules by renaming variables, rearranging functions, changing languages, changing comments or asking another AI to rewrite existing code.
- Do not paste snippets from dependency documentation or sample implementations; independently write code using documented API signatures and specifications.
- Do not remove copyright notices, license headers, attribution or required notices.
- Do not bypass protocol authentication, device protections or proprietary access restrictions.
- Do not claim code is clean-room, license-compliant or free of third-party material when provenance cannot be established.

### Permitted

- Read public protocol specifications (RFCs, PWG standards), public API signatures/behavior, package metadata and official platform documentation.
- Learn from general programming principles, standard architecture patterns and protocol requirements, not external implementation details.
- Use approved third-party crates as declared Cargo dependencies through their public interfaces. This is dependency use, not permission to copy their source.
- Reuse and refactor code already authored for this project, respecting its provenance and license.
- Independently author algorithms, adapters, example commands, mock servers, tests and synthetic fixtures based on requirements/specifications.
- Use standard names and constants required for protocol interoperability, with a reference when non-obvious.

### Independent implementation workflow

1. Describe the feature and acceptance criteria from the architecture/roadmap.
2. Identify public specifications and API documentation needed.
3. Summarize relevant behavior without copying external code or substantial wording.
4. Design interfaces, data structures, validation and edge cases independently.
5. Implement the smallest adequate solution from that design.
6. Write independent tests with synthetic data.
7. Record consulted references and any dependencies in the task report.

If a generated solution resembles known external code or has unclear origin, stop using that material, disclose the issue, and request a maintainer decision. Independently reimplement from documented behavior where appropriate. Do not promise that AI-generated code is legally risk-free; these controls reduce risk but do not themselves establish ownership or legal compliance.

## 3. Dependency and licensing policy

Proposed project license: Apache-2.0. It is not finalized until the maintainer approves it. Never change it automatically.

Before introducing any direct dependency, build dependency, test dependency, native library, binary, asset, vendored component or new feature flag that materially changes licensing:

- Explain why it is required and whether the Rust standard library or existing dependency suffices.
- Identify the exact package, proposed version/source and intended features.
- Verify license from authoritative package/repository metadata or license text; include transitive dependency and native-linking obligations.
- Record SPDX license expression where available; do not infer license from the project being public.
- Identify obligations including attribution, notices, source distribution or linking constraints where applicable.
- Obtain maintainer approval before adding/changing it when licensing is unclear, restricted, or incompatible; for a new dependency, obtain approval even if apparently permissive.
- Do not introduce copyleft, source-available, non-commercial, custom, proprietary or unknown-license components without separate explicit approval and review of the proposed use. This is project policy, not a blanket assertion that those licenses are legally incompatible.
- Prefer minimal, maintained dependencies whose terms the maintainer approves. Do not disable required notices or alter another component's license.
- Track dependencies in docs/dependencies.md (package/version/source, purpose, direct/transitive status, license, obligations, approval).
- Commit/update Cargo.lock for reproducible application builds; review changes to dependencies/features.
- When approved and available, run a dependency/license checker such as cargo-deny and a vulnerability audit. Automated results do not substitute for reviewing license obligations.
- Include required third-party notices in the distributed product and preserve original license text as necessary.

Do not select a license or give a legal assurance on behalf of the maintainer. Escalate ambiguity before release.

## 4. Architecture constraints

- Use Cargo workspace with printer-core, printer-engine and printer-cli.
- Keep core domain models and traits independent from transport-specific libraries, UI and filesystem side effects.
- Put network and protocol implementation in engine adapters.
- Use capability-driven behavior, not hardcoded manufacturer assumptions.
- Put CLI parsing, output and adapter wiring in printer-cli.
- Reuse core and engine in future desktop/mobile interfaces.
- Do not add HTTP services, cloud APIs, databases, message brokers, Docker or GUI infrastructure without an explicit milestone need.
- Do not split every small feature into a crate or introduce abstractions without actual consumers.
- Prefer synchronous Rust initially; document justification for async runtime or background workers.
- Keep public types and error handling explicit. Do not use unsafe code unless necessary, reviewed and explicitly approved.

## 5. Rust implementation standards

- Keep functions focused; use meaningful names and typed errors.
- Use Result/Option to represent failure or absence.
- Avoid unwrap/expect and panics on untrusted input in production paths.
- Validate device URI, response sizes, media type and print settings.
- Use bounded timeouts and cancellation where applicable.
- Never treat a job being accepted as proof of completed printing.
- Avoid blind retries of non-idempotent printing requests.
- Do not disable TLS verification or silently downgrade IPPS.
- Never log document bytes, secrets, credentials or unnecessarily identifying device details.
- Prefer explicit safe defaults and document unsupported features.
- Keep generated and test artifacts out of unrelated source changes.

## 6. Testing and hardware safety

- Tests must be independently written from project requirements and standards.
- Keep CI hardware-independent using original synthetic fixtures and mock backends.
- Do not contact real devices, perform disruptive discovery or submit physical print jobs unless the user has authorized the scope; physical printing requires explicit opt-in.
- Never change real printer settings, firmware, ink/maintenance counters or network configuration without authorization.
- Do not fabricate test output, printer compatibility or benchmark results.
- Document unavailable hardware and unexecuted tests precisely.

Before claiming a change is complete, run applicable checks:
```sh
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

If a check cannot run, report why and do not present it as passed. Do not weaken tests, silence lints globally or remove validation to obtain a passing build.

## 7. Change control

Before implementation:
- Inspect only relevant local project files.
- State selected milestone, planned files, acceptance criteria, risks and dependency requests.
- Ask before expanding scope or performing actions requiring approval.

During implementation:
- Make small, reviewable changes.
- Preserve user changes; do not overwrite unrelated files.
- Do not auto-commit, push, publish releases or deploy unless requested.
- Use project-owned fixtures and original documentation.

After implementation, provide:
1. Summary of implemented behavior.
2. Files added/modified.
3. Commands run and actual results.
4. Limitations or pending hardware tests.
5. Dependency and provenance notes (sources consulted, packages added/changed, license approval status).
6. Suggested next task, without starting it automatically.

## 8. Response rules

Explain Rust and protocol concepts concisely. Be specific about what is implemented versus planned. Do not write the entire codebase if asked for an idea, phase plan or architecture only. Never claim universal compatibility, perfect security, guaranteed license compliance or original provenance beyond the evidence available.

When requirements conflict or the license implications are uncertain, stop the affected work and ask the maintainer for a decision.
