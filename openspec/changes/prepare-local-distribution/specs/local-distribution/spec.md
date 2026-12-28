## ADDED Requirements

### Requirement: Versioned local artifacts
The build SHALL produce a version-and-target archive of the locked executable, install instructions and applicable license notices with a separate SHA-256 checksum.

#### Scenario: Local candidate
- **WHEN** a maintainer prepares a candidate on a supported build host
- **THEN** the executable reports the manifest version, extracted files match the declared list and the checksum verifies without relying on the checkout

#### Scenario: Damaged transfer
- **WHEN** an archive byte is changed before installation
- **THEN** verification fails before the installed executable is replaced

### Requirement: Offline installation
An operator SHALL be able to install, replace and roll back the local executable without a toolchain or an administrator account at runtime.

#### Scenario: Independent project
- **WHEN** the installed executable initializes a disposable project and queues work offline
- **THEN** the same task and recipient remain visible after a same-schema binary replacement and rollback, without any worker launch
