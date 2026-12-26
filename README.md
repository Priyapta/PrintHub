# PrintHub

PrintHub is a local-first printer application written in Rust. It lets you find
network printers, check what they support, send a PDF or JPEG, and manage print
jobs from your Linux terminal.

The goal is to provide one workflow across printer brands using IPP, the Internet
Printing Protocol. PrintHub checks the capabilities reported by each printer
instead of assuming support based on its manufacturer. It communicates with the
selected printer or IPP queue without a PrintHub account or cloud service.

**Status:** early development. The CLI is implemented through Phase 5, including
job status and cancellation. Automated simulator tests pass; physical printing
and compatibility across brands still need validation. A desktop app is planned.

## Features

| Feature | What you can do |
| --- | --- |
| Network discovery | Find printers advertising IPP or IPPS through mDNS/DNS-SD. |
| Manual printer address | Use a known printer URI when discovery is unavailable. |
| Printer information | Read the printer name, model, and current status. |
| Capability checks | See supported document formats, paper sizes, copies, duplex, and color options. |
| Direct printing | Submit one PDF or JPEG, up to 32 MiB, when the printer reports support for that format. |
| Print options | Choose copies, media, sides, and color mode from the printer's reported capabilities. |
| Job management | Read job status and request cancellation using the printer URI and job ID. |
| Wi-Fi helpers | List nearby networks, connect to a printer network, and restore the previous connection through NetworkManager. |
| IPPS | Use certificate-verified TLS without silently falling back to plain IPP. |

## Get started

You need Linux and a Rust stable toolchain with Cargo. Development checks also
require rustfmt and Clippy. The project has been tested with Rust/Cargo 1.100.1;
a minimum supported Rust version has not been established.

The Wi-Fi helper commands additionally require an existing NetworkManager
installation and `nmcli`. You can use the printer commands without those helpers
when your computer is already connected to the right network.

```bash
git clone https://github.com/Priyapta/PrintHub.git
cd PrintHub
cargo run -- --help
cargo run -- discover --timeout 5
```

Keep your computer and printer on the same local network. Discovery depends on
multicast being available; a firewall or Wi-Fi isolation may prevent it from
finding a printer. A discovery result identifies an advertised service, but does
not prove that the printer is ready to print.

### Check a printer

Replace the example URI with the actual address returned by discovery or supplied
by your printer's configuration. Use the same printer URI throughout the workflow.

```bash
cargo run -- info --uri ipp://printer.local/ipp/print
cargo run -- capabilities --uri ipp://printer.local/ipp/print
```

These commands read printer attributes without submitting a document. An
`unknown` capability means the printer did not provide usable information; it is
not treated as supported. To validate the syntax of a manual URI without opening
a network connection, use `cargo run -- discover --uri <URI>`.

### Print a document

**Running `print` requests a physical print.** Check the destination and paper
before running it.

```bash
cargo run -- print document.pdf --uri ipp://printer.local/ipp/print
cargo run -- print photo.jpg --uri ipp://printer.local/ipp/print --copies 2
```

Optional settings are `--copies`, `--media`, `--sides`, `--color-mode`, and
`--timeout`. Use values reported by `capabilities`; unsupported explicit options
are rejected. Settings you omit use the printer's defaults.

PrintHub checks the document format and capabilities before submission. It detects
PDF/JPEG signatures and end markers rather than trusting the filename extension;
this is not a complete document parser. Documents are held temporarily in memory,
with no application spool file. Document bytes and filenames are not logged.

### Check or cancel a job

A successful submission returns a job ID. **Accepted does not mean printing has
finished.** Replace `17` with the ID returned by your printer:

```bash
cargo run -- job status --uri ipp://printer.local/ipp/print --id 17
cargo run -- job cancel --uri ipp://printer.local/ipp/print --id 17
```

Status is a single snapshot, with states such as pending, processing, completed,
canceled, aborted, or unknown. There is no automatic polling. A cancellation
request can be accepted while the job is still stopping; check its status again.
The printer may refuse cancellation because of permissions or the job's state.

If a submission or cancellation result is uncertain, inspect the job or printer
before trying again. PrintHub does not automatically retry these requests, which
helps avoid duplicate prints. A job missing from the printer's history is not
assumed to be completed or canceled.

Network timeouts accept 1–60 seconds. The default is 5 seconds for discovery,
inspection, and job commands, and 30 seconds for printing. The print timeout
starts after the local document has been read.

### Connect to a printer's Wi-Fi network

If your printer offers its own Wi-Fi network, choose its actual SSID and your
Wi-Fi interface. The names below are examples:

```bash
cargo run -- wifi list
cargo run -- wifi connect "PRINTER_NETWORK" --interface wlo1
# Discover, inspect, or print while connected to the printer network.
cargo run -- wifi disconnect --interface wlo1
```

Connecting changes the active network and may temporarily interrupt internet
access. `nmcli` asks for credentials interactively when needed. PrintHub records
the previous connection so `disconnect` can restore it; no password is stored in
that session record. A saved, active connection must exist before connecting.

This switches networks on one adapter. Closing PrintHub does not automatically
restore the connection: run `wifi disconnect` when finished. If restoration fails,
the record is retained so you can retry when the original network is available.
Records live in `$XDG_STATE_HOME/printhub/` or `~/.local/state/printhub/`.

## Current limitations

- Linux CLI only. Desktop, mobile, scanning, and direct USB support are planned.
  CLI messages are currently in Indonesian.
- PDF and JPEG only, with no automatic rendering or format conversion. A printer
  that only accepts another format cannot receive these files directly.
- Printer authentication, additional private certificate authorities, and scoped
  IPv6 link-local addresses are not supported yet. IPPS uses bundled public CA
  roots and rejects untrusted certificates.
- Hardware coverage is limited. Read-only checks against an existing local IPP
  queue succeeded, while direct Wi-Fi IPP troubleshooting remains unresolved.
  Physical printing and hardware job cancellation are still unverified.
- An already configured local IPP queue can be selected manually, including a
  system queue backed by USB. This requires the existing system setup; PrintHub
  does not install drivers, discover USB devices, or configure that queue.

See the [hardware diagnostic record](docs/HP_WIFI_DIRECT_DIAGNOSTIC.md) for the
observed results. PrintHub does not claim universal printer compatibility.

## Development

The Cargo workspace separates reusable domain models from transport and CLI code:

| Directory | Responsibility |
| --- | --- |
| `crates/printer-core` | Domain models, validation, errors, and backend contracts; no I/O. |
| `crates/printer-engine` | Discovery, IPP/IPPS, and NetworkManager adapters. |
| `crates/printer-cli` | Command parsing, output, and adapter wiring. |
| `tests/fixtures` | Project-owned synthetic test documents. |
| `docs` | Architecture, roadmap, dependency records, and validation reports. |

Run the workspace checks with:

```bash
sh ci/check.sh
```

The script runs formatting, compilation checks, Clippy, and tests. Tests use
synthetic fixtures, loopback IPP servers, and fake `nmcli` commands without
contacting real printers or changing Wi-Fi connections. Phase 5 validation
records **49 passing tests**. Hosted CI has not been configured yet.

Read [AGENTS.md](AGENTS.md) before contributing. It defines the original-code,
dependency approval, architecture, and hardware testing requirements.

## Roadmap and documentation

The next milestone is preparing the CLI MVP: installation checks, dependency and
license review, hardware validation, and CI. Later phases cover format conversion,
an original desktop app, and additional device interfaces.

- [Implementation roadmap](docs/IMPLEMENTATION_ROADMAP.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Phase 5 validation](docs/PHASE_5_VALIDATION.md)
- [Dependency and license records](docs/dependencies.md)
- [Third-party notices](THIRD_PARTY_NOTICES.md)

## License

The project license has not been finalized. Apache-2.0 is a proposal awaiting
maintainer approval; no project LICENSE file has been added. Third-party
dependencies retain their own terms, recorded in the notices and dependency
records linked above.
