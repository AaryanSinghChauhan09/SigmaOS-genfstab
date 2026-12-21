# Changelog

## Unreleased

### Added

- Add mounts(5) scanning to generate fstab entries from live mounts (2026-12-06, `8098980`)
- Add CONTRIBUTING.md (2026-12-02, `62182d6`)
- Add SECURITY.md (2026-12-02, `5d22c39`)
- Add docs directory (2026-12-02, `339e6d6`)
- Add CHANGELOG.md (2026-12-02, `1093326`)
- Add CI workflow and normalize formatting (2026-11-30, `0efe8c9`)
- Add missing component files (2026-11-30, `a47ca2c`)
- add genfstab component (2026-11-30, `4709eba`)

### Changed

- Persist fstab entries across CLI invocations; reject invalid fs types (2026-12-02, `aaa16a1`)
- Write state atomically with owner-only permissions (2026-12-02, `edbd1e4`)
- Remove build artifacts from tracking and ignore target/ (2026-11-30, `a4702b0`)
