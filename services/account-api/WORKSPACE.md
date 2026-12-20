# ElectPlan private workspace candidate

The managed Edge service keeps the workspace route disabled unless the product deployment sets `ADIGUNELECTPLAN_PRIVATE_WORKSPACE_ENABLED=true`. No client parameter enables it. The original account endpoint retains its small request limit. No deployment, native cloud controls or real two-account acceptance is implied by these tests.

The separate `/workspace` endpoint accepts a POST with an operation and one opaque product session ticket. Every call uses the product’s existing server rate limiter. The worker opens the ticket on the server and calls a single product RPC with its own proof. The RPC derives the member from the active ticket and provider session, rechecks ownership after locking that account, and rejects anonymous provider users. It returns the same missing-project result for a different owner and for an unknown project. No direct table grants are required.

| Action | Required operation fields besides action | Result |
| --- | --- | --- |
| list | None | Own project summaries without contents |
| create | name, packed | New server-assigned id and revision |
| open | id | Name, packed data, id and revision |
| save | id, revision, packed | Updated revision |
| rename | id, revision, name | Updated revision |
| delete | id, revision | Deleted id |
| profile | None | Display name and revision, initially empty and zero |
| set-profile | name, revision | Saved display name and revision |
| picture | None | Own 64 × 64 RGB thumbnail or null |
| set-picture | pixels | Stored RGB bytes as hex |
| remove-picture | None | Null pixels |

A revision conflict must keep the current local editor unchanged. Use create for an intentional separate copy. Downloads and imports remain independent. Project content uses the editor’s existing `oec-deflate-base64:` packed project format. The database checks the envelope, never inflates private data and returns the original string. Native code must use the existing bounded archive reader and validate the resulting project before replacing any work. The proposed initial limits are 2 MiB of packed text per project, 100 projects and 20 MiB per owner. The database records no provider token or portable file path in separate metadata.

The isolated test uses the repository’s real format-7 fixture and two simulated provider identities. It checks revision handling, role grants, separate lists, same-name copies, owner-only profile reads, project round-trip, recovery and logout. It does not prove browser rendering, live provider behavior or durable off-device recovery. The installed schema is separate from activating the worker. Keep activation off until native and real-account checks pass.
