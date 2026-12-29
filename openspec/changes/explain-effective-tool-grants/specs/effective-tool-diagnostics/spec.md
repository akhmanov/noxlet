## ADDED Requirements

### Requirement: Offline grant diagnosis
The CLI SHALL report project tool permission only when both execution trust and the effective profile permit it, and SHALL distinguish shell overrides from missing saved grants without changing either.

#### Scenario: Profile alone
- **WHEN** a caller sets a trusted tool profile without a valid execution grant
- **THEN** the offline check reports no project tool permission and startup still refuses the untrusted project

#### Scenario: Saved permissions masked
- **WHEN** an explicit execution path or no-tools profile masks a previously saved project tool grant
- **THEN** diagnostics name the overriding setting rather than recommending the same persistent grant, and removing the override reveals the original grant
