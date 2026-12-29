## ADDED Requirements

### Requirement: Repository company with staged participation
The Noxlet checkout SHALL resolve thirteen named members offline, with `ceo` as the default recipient and a seven-member starting group. The company SHALL use ordinary project configuration and keep model selection local.

#### Scenario: Inspect and route without starting workers
- **WHEN** an operator validates the checkout with no personal configuration and inspects the team
- **THEN** the roster contains `ceo`, `cpo`, `cto`, `coo`, `developer-1`, `tester`, `reviewer`, `architect`, `developer-2`, `researcher`, `ux`, `onboarding` and `release`
- **AND** an unaddressed task selects `ceo`, explicit assignments select their named recipients and obsolete `nox` and `developer` recipients are rejected

#### Scenario: Activate only the necessary members
- **WHEN** the starting group handles a bounded engineering exercise with no need for specialist escalation
- **THEN** only the four leads, `developer-1`, `tester` and `reviewer` are eligible under the exercise brief, and no other launches appear in the report
- **AND** a later assignment can select another configured specialist without changing the product's starter team

### Requirement: Federated decisions with accountable ownership
The company SHALL assign one owner per decision. `cpo` owns product priorities, `cto` technical delivery, `coo` operational improvement and `ceo` strategic direction and unresolved cross-team conflicts. Shared decisions SHALL use advice from affected parties; a local reversible choice need not involve the CEO.

#### Scenario: Advice differs from the final decision
- **WHEN** CPO and CTO disagree about an initiative but its owner can decide within delegated scope
- **THEN** the record identifies the owner, consultation, rejected alternative, rationale and conditions for reconsideration
- **AND** the team can proceed without unanimous consent or a relay through CEO

#### Scenario: Required expertise is missing
- **WHEN** a significant decision lacks required advice or crosses unresolved ownership boundaries
- **THEN** the lead identifies the missing input or escalates the conflict to CEO without assuming consent

### Requirement: Risk does not confer authority
The company SHALL classify work as R0 local, R1 standard, R2 significant or R3 Founder-reserved. Independent review SHALL be able to raise risk. The operator SHALL apply existing grants to the actual operation and revision regardless of company decisions.

#### Scenario: Review discovers an incompatible state change
- **WHEN** review finds an incompatible schema change in an ordinary fix
- **THEN** R2 review replaces R1 acceptance and requires affected leads, an architecture assessment and upgrade and restoration evidence before adoption

#### Scenario: Reserved action has no grant
- **WHEN** a lead records a choice to expand its own access, increase the subscription budget or change the mission
- **THEN** the reserved action stays pending for the Founder, the decision record grants no authorization and unrelated authorized work can continue
