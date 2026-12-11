# OpenWeb Editor — Plugin Platform Architecture

## Current boundary

The native Rust + Slint host loads declarative JSON manifests and allowlisted editor actions. It does not load native libraries, execute plugin binaries, run install scripts or grant arbitrary host API access.

## Package layout

~~~text
my-extension/
├── plugin.json
├── README.md
├── LICENSE
├── assets/
├── presets/
└── wasm/   # reserved for a future sandboxed runtime
    └── plugin.wasm
~~~

## Planned runtime layers

1. Package manager: install, remove, update, rollback and verify archives.
2. Registry client: search official/community catalogs and cache artifacts.
3. Trust layer: publisher identity, signatures, checksums, provenance and revocation.
4. Permission broker: per-plugin capabilities, consent and audit trail.
5. WASM host: sandboxed execution, resource limits and versioned host functions.
6. Extension points: components, inspectors, commands, panels, exporters, validators, themes and code tools.
7. Developer SDK: Rust API, examples, schema, local test host and packaging CLI.
8. Compatibility service: API versions, deprecation and migration tooling.

## Security invariants

- No plugin code executes during discovery.
- Unknown action kinds are rejected.
- IDs cannot contain path separators or traversal sequences.
- Manifest and action payload sizes are bounded.
- Declared permissions do not imply granted permissions.
- Network and filesystem access must be mediated by host capabilities.
- Marketplace packages must be signed and hash-verified before trust labels appear.
- Updates must be atomic and support rollback.
- Safe mode must start with third-party extensions disabled.

## Release gates for executable extensions

Do not ship WASM execution until the project has a reviewed capability model, memory/fuel/time limits, no default filesystem/process/network imports, a permission prompt, signature verification, crash isolation, safe mode and tests for malicious manifests and malformed modules.
