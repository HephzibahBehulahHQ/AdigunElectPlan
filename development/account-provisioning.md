# Managed account candidate: provisioning and remaining integration

The review build includes managed accounts and native project storage. The production Studio remains unchanged. Hosted delivery and two-account acceptance are pending.

## Applied, do not replay

Root centrally applied these exact files on 20 December 2026:

- `supabase/migrations/20261220124156_adigunelectplan_product_accounts.sql`: SHA256 `5c638f440b31bf199127a13876d2f604faac8b09ce333fef635150c9598b8eed`.
- `supabase/migrations/20261220124210_adigunelectplan_ticket_identity.sql`: SHA256 `82adecdcac2836e82a33dc86b83b3dfdb3484396573a10354ec59392021683ff`.
- `supabase/migrations/20261220161500_electplan_private_workspace.sql` adds named projects and profiles.
- `supabase/migrations/20261220220000_electplan_profile_picture.sql` adds private profile thumbnails.

All product tables have RLS; anonymous/member roles have no direct table privileges. The product ticket-owner lookup is present. SQL bytes retain their original historical draft comments for hash integrity. Never rerun them as setup.

## Installed worker

The product-specific Edge function uses the four migrations above and one internal Vault binding. The worker starts with a fixed server-side query. It does not expose a configuration RPC. The production endpoint responded to the preflight and guest status checks, and rejected an unsigned private project list. See the [operator notes](../services/account-api/operations/README.md). Never repeat first installation or rotate keys during a release.

The owner authorized publishing the optional account entry ahead of the live inbox checks below. Keep the existing browser-only Studio available at `/#studio`. Use `/?account#studio` for account testing. The sign-in flow does not adopt files from the browser-only editor. Explicitly save a local file and open it in the account editor to move work.

## Acceptance checklist

Use only test data. Record the source commit, browser, language and pass or failure for each step. Keep inbox addresses, codes, project data and browser storage out of reports.

1. Open a guest drawing and download a copy. Verify it reopens as an editable .oec. Switch to registration and confirm the email code. Check that the drawing stays private and registration leads to sign-in.
2. Enter the password and a fresh sign-in code. Change the display name and picture. Refresh and verify both. Check that password recovery requires a separate sign-in afterwards.
3. Draw on two sheets and connect two components. Save named copies in This browser and Private cloud. Rename, reopen and compare sheet count, labels and connections. Try cancelling an overwrite. Verify stale writes leave the newer revision intact.
4. Save a Device file, open it in a clean session and compare the same content. Where a browser only offers download, check the downloaded file explicitly. Files placed in a shared computer folder are visible to other users of that folder.
5. Open two tabs. Sign out and confirm both tabs hide the editor and clear the account UI. Refresh, then sign in as the second test user. Check the canvas, recent items, recovery, both project lists, display name and picture. Save a different drawing with the same name. Return as the first user and check the original work.
6. Repeat the account controls in English, German, Yorùbá and Pidgin with both themes. Verify the canvas, menu positions and return to the product page.

Run the account API and operator tests, full native workspace tests, desktop and WebAssembly Clippy, and the isolated Studio preview on the reviewed source. Record actual hosted results before marking account acceptance complete. Retain the release checks and create fresh review receipts for the tested source. The previous Studio approval covers only that older version.
