## Context

Status already counts task and message jobs separately. Thread detail exposes the recorded recipient for each delivery. Send receipts cannot establish current state. CEO r1 selected the [proposal](proposal.md) after CPO t2 measured the best known checklist and CTO/COO assessed feasibility (m3/m4, m7/m8).

## Goals / Non-Goals

**Goal:** Replace two reads and a manual join with one exact inventory before start.

**Non-goals:** Read conversations, predict dispatch, authorize work, change the machine or member interface, or persist an inventory.

## Decisions

- Gate the extra read at operator status dispatch on verbose human output. Ordinary human status already requests details; that flag alone is too broad. JSON takes precedence.
- In the same read transaction as counts, select only `id`, `thread`, `delivery`, `member` from `jobs` with `delivery IS NOT NULL AND state='queued'`, ordered by numeric job ID. Use the existing x/th/m identifiers. One query avoids per-thread lookups and inconsistent snapshots. No new access or recovery path: interrupted reads can be repeated without dispatch or writes.
- Render every row together with its recipient in the operator UI. A cap or grouping could hide a second recipient or another discussion. The checklist remains cheap for one known discussion but needs both here. Waiting while stopped supplies no evidence; starting changes the queue.

## Risks / Trade-offs

- Large queues cost memory and terminal space → opt in, keep rows short, no content or per-row queries. Revisit if large inventories impair use.
- Metadata can reveal assignments → confine to existing operator access; preserve member and machine boundaries.
- Membership can change after the snapshot → document that queued is neither eligibility nor permission. A fresh read replaces stale evidence.
- Operators may still need both discussions → CPO replay measures lookup burden only. Fall back to the checklist if the guards fail. Removing the display needs no data migration or restore.
