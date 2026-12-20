# AdigunElectPlan provisioning

The hosted worker uses product-specific keys generated inside Supabase Vault by `initialize-vault.sql`. This was a **one-time** setup on the existing product schema. Do not replay it. The database holds only the proof digest in the private worker table. The Edge worker uses the platform database connection for one fixed read of this product binding at startup. The client never connects to Vault. See [acceptance](../../../development/account-provisioning.md).

## Historical CLI setup for environment-bound deployments

Do not use the CLI setup alongside the installed Vault deployment. The following notes apply only to the older environment-bound entry point.

Use a trusted Linux or WSL machine with Python 3.10 or later and the official Supabase CLI supporting [remote database queries](https://supabase.com/docs/reference/cli/supabase-db-query), [secret inventory](https://supabase.com/docs/reference/cli/supabase-secrets-list) and [secret files](https://supabase.com/docs/reference/cli/supabase-secrets-set). Authenticate locally with `supabase login`. Do not send login material to a collaborator.

Run in this directory with only one operator managing the project secrets. The CLI has no atomic create-only operation across its secret store and PostgreSQL. Pause concurrent setup and rotation during installation.

1. Run `python3 -B -m unittest -v` for the offline tests.
2. Run `python3 -I provision.py` for the read-only preflight. It requires a recognized project secret inventory and empty ElectPlan worker and membership tables. It stops on unsupported CLI output.
3. Run `python3 -I provision.py --install` once. The helper supplies two independent random values through a Linux memory file, verifies both remote SHA-256 digests and inserts only a proof hash in the private worker table. It cannot replace an existing database row.
4. Keep the public switch off. The Edge deployment, independent native checks and real two-account acceptance are separate release steps.

If interrupted, inspect the **names and digests only** in the project secret inventory. Check whether the singleton exists. Existing secrets or a singleton prevent repeat setup. If both names were installed but the database write was interrupted, have the operator compare the RPC proof digest with the intended worker registration and complete that registration separately. Never copy a raw credential into SQL, source or messages.

The automated tests use a controlled runner. Actual CLI output, hosted installation and email delivery require an operator machine with project access.
