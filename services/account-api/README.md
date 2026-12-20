# AdigunElectPlan account API foundation

This product-owned API implements registration plus email OTP, separate password sign-in plus a fresh OTP, password recovery, local logout and a signed four-minute guest lease. Product password proofs, challenge encryption, membership RPCs and opaque product tickets are scoped to AdigunElectPlan. It uses established Web Crypto and the managed provider; it does not invent a local identity or pretend a typed name is signed in.

## Current integration status

This source is not routed or deployed, and the native Studio does not call it yet. The current native Project server account UI remains its actual independent server protocol. No new account button, false authenticated state, hosted cloud save or user-data transfer is introduced by this foundation.

The native integration must add the product registration/code/sign-in/profile flow and stable owner scoping, cancel stale work, preserve explicit guest continuity and native save formats, then pass the complete native workspace and both Clippy targets plus real browser roundtrips. The API foundation alone is not a completed account rollout.

## Native integration checkpoint

Product-owned Rust transport and managed-account protocol modules are prepared in `openecraft-ui::io::managed_account` and `openecraft-remote::managed_account`. They use a fixed product endpoint, explicit redirect-denying transports, opaque tickets, a browser-capable monotonic clock, verified-owner and stale-operation fences, separate registration/sign-in, explicit-login provenance and truthful pending revocation. Remembered tickets require server revalidation without sending mail or starting another trial.

These modules are not mounted into App's account UI or its native autosave/recovery storage yet. The native account work must finish those ownership boundaries before activation. Native tests and both Clippy invocations run in a separate read-only workflow; earlier unchanged-native baseline success does not certify later source changes. The current native managed-account candidate requires its own exact-head hosted checks and real provider/native account acceptance.

## Root-controlled deployment prerequisites

Root centrally applied the exact reviewed SQL as `20261220124156_adigunelectplan_product_accounts` and `20261220124210_adigunelectplan_ticket_identity` on20December2026. All six product tables retain RLS and no direct anonymous/member table privileges; the owner lookup RPC is present. The versioned migration files preserve the exact applied bytes; do not replay them. Their historical draft headers remain unchanged for hash integrity. Root must still provision a new independent proof hash in the private worker-key table and configure the product-owned Supabase Edge function. Required server bindings are SUPABASE_URL, SUPABASE_ANON_KEY, ADIGUNELECTPLAN_ACCOUNT_SECRET and ADIGUNELECTPLAN_ACCOUNT_RPC_PROOF. The independent account secret and RPC proof must be provisioned through the managed deployment environment; do not copy another product's secret or check in example credentials.

Missing bindings return account-unavailable. There is intentionally no automatic production publisher or guessed limiter ID. Activate the product-specific `/functions/v1/adigunelectplan-accounts` endpoint only after native isolation and backend prerequisites are reviewed. Browser responses carry sealed product tickets and verified stable identity, never raw provider access or refresh tokens. Session revocation and the immutable four-minute guest lease use this product's namespaced database RPCs; the server rate limiter does not trust a caller-supplied IP. Keep upstream /api/v1 project-server compatibility separate; do not silently forward project or part writes to upstream services.

## Validation

Run `npm ci --prefix services/account-api --ignore-scripts --no-audit --no-fund` then `npm test --prefix services/account-api`. Edge transport and provider-adapter tests intercept provider calls; they send no email. The SQL test executes the complete versioned migrations in isolated PostgreSQL/PGlite with the real pgcrypto extension and controlled auth-claim fixtures, covering membership, OTP gates, session issuance, password recovery and raw-table denial. These are not hosted two-account certification. SQL/provider and native integration remain separately gated. The new validation workflow never publishes or applies SQL and leaves all native checks intact. No payment, new managed project or runtime dependency on EplanAI, hallo or the corporate website is required.

## Source provenance

The Edge transport, provider adapter, account core, browser client and baseline validation were copied locally from the organisation-owned AdigunDrawSheet account implementation at commit `3fd4b388e4548784bdcd09db1bf07bb80c22e06c`, then adapted to the independent `adigunelectplan` namespace, origin, function, credentials and RPC names. The SQL predicates were additionally strengthened and tested here for confirmed provider users, matching provider session ownership and expiry. This is a source reference only: ElectPlan does not load modules, accounts, credentials or runtime assets from DrawSheet, hallo or Global.
