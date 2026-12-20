# Managed account candidate: provisioning and remaining integration

This is an unpublished account candidate. It does not activate the native Studio account UI, claim native owner isolation, or enable cloud saving.

## Applied, do not replay

Root centrally applied these exact files on20December2026:

- `supabase/migrations/20261220124156_adigunelectplan_product_accounts.sql`: SHA256 `5c638f440b31bf199127a13876d2f604faac8b09ce333fef635150c9598b8eed`.
- `supabase/migrations/20261220124210_adigunelectplan_ticket_identity.sql`: SHA256 `82adecdcac2836e82a33dc86b83b3dfdb3484396573a10354ec59392021683ff`.

All six product tables have RLS; anonymous/member roles have no direct table privileges. The product ticket-owner lookup is present. SQL bytes retain their original historical draft comments for hash integrity. Never rerun them as setup.

## Root-managed external provisioning still needed

Use the existing owner-selected fqcb Supabase project and only the independent `adigunelectplan` namespace/function. Do not copy another product's secret, ticket, provider session or runtime configuration.

The Edge function entry is `supabase/functions/adigunelectplan-accounts/index.ts`. Its server environment requires the platform-provided `SUPABASE_URL` and `SUPABASE_ANON_KEY`, plus newly generated independent72-hex-character secrets named `ADIGUNELECTPLAN_ACCOUNT_SECRET` and `ADIGUNELECTPLAN_ACCOUNT_RPC_PROOF`.

Keep raw secrets only in the managed secret environment. The private singleton worker-key table must receive only the SHA256 hash of the RPC proof. Do not embed the raw proof in migration history, source, logs, chat or a browser bundle. Inspect an existing singleton before provisioning; do not overwrite or rotate a configured account service without reviewing session/ticket revocation.

Deploy the product-specific function with the existing reviewed `verify_jwt=false` function setting; its own protocol validates origin, opaque tickets and worker-authorized product RPCs. Missing configuration must remain an explicit unavailable service. No publisher currently provisions this function or its secrets, and this note does not authorise an uncontrolled provider mutation.

## Native integration still required

The managed host is compiled for desktop and WebAssembly. In an isolated account build it defers native App creation until the service confirms a product owner. The normal public build still uses the original Studio. Do not enable managed startup until guest trials, retained session restoration, cross-tab identity lifecycle and real hosted tests pass.

Namespace all private persisted keys by default. This includes native archives, custom parts, project database, file/tracked/server-project pointers, project-server user, vault name/user, plugin folders, assistant settings, macros/templates and both Recent keys. Only exact nonprivate display preferences may remain shared. eframe's own startup/layout memory is part of this boundary. Async autosave must capture immutable source-owner destinations; an identity switch must never rebind an old write to a new owner. Unknown legacy data must remain quarantined, with no silent preview/adoption/cloud upload.

Retain the complete native document model, file formats, explicit computer-file saving and optional self-hosted `/api/v1` Project server protocol. Cloud saving remains unavailable until product-owned CRUD/upload permissions and real two-account authorisation exist.

## Validation and release

Seventeen Edge/provider/client/isolated PostgreSQL tests pass. The original unchanged-native baseline passed full workspace tests and both Clippy invocations. New native source requires its own exact-head focused transport/client tests, full workspace tests, native and WASM Clippy, real native account/save/reopen journeys and managed-provider acceptance. Fixtures do not certify real email delivery or two-account privacy.

Do not change release guards to accommodate this candidate. Imported source changes require explicit reviewed provenance entries; the actual native artifact must be built and verified from frozen source through the existing review workflow. Exact native/source receipts and canonical account/privacy gates remain separate facts. The old native Studio milestone approval must not be presented as approving account activation.

## Integrated native account source

The account branch now includes the published Studio through dfc1c0ac. Its temporary workspace still suppresses disk recovery. The native account panel uses the product Rust client and the active editor locale. The separate project server does not establish a managed identity. Registration and reset lead back to sign-in. Credentials and codes are cleared on submission or close and are not serialized. The managed browser build retains only the opaque verification challenge, action and original receipt time in tab session storage. Reload restores the code screen for up to ten minutes. Server expiry still applies. Storage failures leave the active flow in memory. Desktop challenges remain in memory.

The new host scopes the original recovery, remote and assistant stores during native editor calls. On expiry, the managed host keeps the original editor in process memory for its verified owner. A different verified owner gets a separate editor. Explicit sign-out drops only that owner’s editor. A reload or process exit can lose unsaved changes. This is separate from durable recovery and cloud saving. Native file and shared project arguments are forwarded only at initial launch. Keep managed startup off until the product-specific Edge configuration, owner storage, transitions, pending challenge restoration and live checks are in place. The existing pre-account recovery selector is not a privacy boundary for signed-in accounts.
