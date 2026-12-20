"""One-time ElectPlan setup on a trusted Linux/WSL operator machine."""
import argparse
import hashlib
import json
import os
import secrets
import subprocess
import sys
import tempfile

TARGET = "--remote=fqcbfnktdvqojyezxeis"
KEY = "ADIGUNELECTPLAN_ACCOUNT_SECRET"
PROOF = "ADIGUNELECTPLAN_ACCOUNT_RPC_PROOF"
TABLE = "adigunelectplan_private.account_worker_key"
CHECK = f"""select 'electplan-empty-v1' as readiness
where not exists (select 1 from {TABLE})
and not exists (select 1 from adigunelectplan_private.product_accounts)"""


def cli(*args, material=None):
    """No secret arguments, repository .env, files on disk or raw CLI logs."""
    fd = None
    try:
        if material is not None:
            fd = os.memfd_create("electplan", os.MFD_CLOEXEC)
            os.fchmod(fd, 0o600)
            if os.write(fd, material) != len(material):
                raise RuntimeError("Incomplete memory write")
            os.lseek(fd, 0, os.SEEK_SET)
            args = (*args, "--env-file", f"/proc/self/fd/{fd}")
        with tempfile.TemporaryDirectory() as isolated:
            result = subprocess.run(
                ["supabase", *args, TARGET], cwd=isolated, timeout=60,
                stdin=subprocess.DEVNULL, capture_output=True, check=True,
                pass_fds=() if fd is None else (fd,))
        return result.stdout
    finally:
        if fd is not None:
            os.close(fd)


def rows(data):
    parsed = json.loads(data)
    if isinstance(parsed, dict):
        parsed = parsed.get("rows")
    if not isinstance(parsed, list) or not all(isinstance(r, dict) for r in parsed):
        raise ValueError("Unexpected CLI output")
    return parsed


def inventory(run):
    records = rows(run("secrets", "list", "-o", "json"))
    if not records or not all(isinstance(r.get("name"), str) and r["name"] for r in records):
        raise ValueError("Missing or unreadable project inventory")
    return {r["name"]: r.get("digest") for r in records}


def digest(raw):
    return hashlib.sha256(raw.encode("ascii")).hexdigest()


def setup(apply=False, run=cli):
    current = inventory(run)
    if KEY in current or PROOF in current:
        raise RuntimeError("Existing configuration")
    if rows(run("db", "query", CHECK, "--read-only", "-o", "json")) != [
            {"readiness": "electplan-empty-v1"}]:
        raise RuntimeError("Database is already configured")
    if not apply:
        return "Preflight passed. No changes made."
    values = {KEY: secrets.token_hex(36), PROOF: secrets.token_hex(36)}
    if values[KEY] == values[PROOF]:
        raise RuntimeError("Repeated random value")
    payload = "".join(f"{name}={value}\n" for name, value in values.items()).encode("ascii")
    run("secrets", "set", material=payload)
    saved = inventory(run)
    if any(saved.get(name) != digest(value) for name, value in values.items()):
        raise RuntimeError("Secret confirmation failed")
    proof_hash = digest(values[PROOF])
    sql = f"""insert into {TABLE} (singleton,proof_hash)
select true,pg_catalog.decode('{proof_hash}','hex')
where not exists (select 1 from adigunelectplan_private.product_accounts)
on conflict (singleton) do nothing returning 'electplan-installed-v1' as result"""
    if rows(run("db", "query", sql, "--yes", "-o", "json")) != [
            {"result": "electplan-installed-v1"}]:
        raise RuntimeError("Database write not confirmed")
    return "ElectPlan secrets and proof registered. No function or Studio deployed."


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--install", action="store_true", help="Perform first-time setup")
    args = parser.parse_args()
    if not hasattr(os, "memfd_create") or not os.path.isdir("/proc/self/fd"):
        sys.exit("Use Linux or WSL with memory file support.")
    try:
        print(setup(args.install))
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError, KeyboardInterrupt):
        sys.exit("Setup stopped. Check CLI login, project access and existing ElectPlan configuration. "
                 "After an interrupted installation, review both secret digests and the database "
                 "before retrying. Do not remove or rotate existing secrets.")
