## ADDED Requirements

### Requirement: Locate current failed deliveries in verbose status

Human operator `status --verbose` SHALL show the exact thread (`thN`) and source message (`mN`) once on each currently failed delivery row alongside its delivery ID, recipient, state and error, using the same snapshot as the counts. It SHALL preserve issue order and add no bodies, titles or action advice.

#### Scenario: Same recipient and error across discussions
- **WHEN** two deliveries to one member remain failed and a third has succeeded after failure
- **THEN** one verbose status read identifies both failed sources accurately without a history join and excludes the recovered delivery from failed rows

#### Scenario: Requeue while stopped
- **WHEN** one of those two failures is requeued without restarting
- **THEN** only the remaining failure has a failed source row and the requeued delivery retains its separate queued pointer

### Requirement: Preserve inspection boundaries

The addition SHALL leave plain status, both status JSON forms, member responses, tasks, other delivery states and empty views unchanged. Inspection SHALL neither write state nor launch work.

#### Scenario: Other issues only
- **WHEN** there are interrupted deliveries or failed tasks but no failed deliveries
- **THEN** no failed source pointers appear and existing diagnostics remain intact

#### Scenario: Repeated inspection
- **WHEN** the operator repeats verbose status on a stopped project
- **THEN** job states, attempt history, discussion snapshots and events remain unchanged and no worker starts
