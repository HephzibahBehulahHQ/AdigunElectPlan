# AdigunElectPlan account API

This product-owned API implements registration plus email OTP, separate password sign-in plus a fresh OTP, password recovery, local logout and a signed four-minute guest lease. Product password proofs, challenge encryption, membership RPCs and opaque product tickets are scoped to AdigunElectPlan. It uses established Web Crypto and the managed provider; it does not invent a local identity or pretend a typed name is signed in.

## Review build

The private review build mounts the account dialog in the existing editor. Open the private workspace through the Studio account icon or /?account#studio. The review flow includes a separate registration confirmation and password sign-in code, a four-minute guest editor, display name and thumbnail, and named native projects. Browser copies are scoped to a verified owner. Device files are portable. Private cloud operations require the hosted worker.

See [workspace operations](WORKSPACE.md) and [provisioning and acceptance](../../development/account-provisioning.md). The four SQL migrations are installed. The worker is deployed. Hosted email and two-account verification are pending. Keep all service credentials in the managed environment.

Missing bindings return account-unavailable. There is intentionally no automatic production publisher or guessed limiter ID. Activate the product-specific `/functions/v1/adigunelectplan-accounts` endpoint only after native isolation and backend prerequisites are reviewed. Browser responses carry sealed product tickets and verified stable identity, never raw provider access or refresh tokens. Session revocation and the immutable four-minute guest lease use this product's namespaced database RPCs; the server rate limiter does not trust a caller-supplied IP. Keep upstream /api/v1 project-server compatibility separate; do not silently forward project or part writes to upstream services.

## Validation

Run `npm ci --prefix services/account-api --ignore-scripts --no-audit --no-fund` then `npm test --prefix services/account-api`. Edge transport and provider-adapter tests intercept provider calls; they send no email. The SQL test executes the complete versioned migrations in isolated PostgreSQL/PGlite with the real pgcrypto extension and controlled auth-claim fixtures, covering membership, OTP gates, session issuance, password recovery and raw-table denial. These are not hosted two-account certification. SQL/provider and native integration remain separately gated. The new validation workflow never publishes or applies SQL and leaves all native checks intact. No payment, new managed project or runtime dependency on EplanAI, hallo or the corporate website is required.

## Source provenance

The Edge transport, provider adapter, account core, browser client and baseline validation were copied locally from the organisation-owned AdigunDrawSheet account implementation at commit `3fd4b388e4548784bdcd09db1bf07bb80c22e06c`, then adapted to the independent `adigunelectplan` namespace, origin, function, credentials and RPC names. The SQL predicates were additionally strengthened and tested here for confirmed provider users, matching provider session ownership and expiry. This is a source reference only: ElectPlan does not load modules, accounts, credentials or runtime assets from DrawSheet, hallo or Global.
