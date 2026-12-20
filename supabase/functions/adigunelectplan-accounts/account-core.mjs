const providerOrigin = 'https://fqcbfnktdvqojyezxeis.supabase.co';
const productOrigin = 'https://adigunelectplan.hephzibahbehulah.com';
const cookieName = "__Host-adigunelectplan-account";
const guestCookieName = "__Host-adigunelectplan-trial";
const sessionCookieName = "__Host-adigunelectplan-session";
const sessionAge = 8 * 60 * 60;
const guestDuration = 240_000;
const guestCookieAge = 365 * 24 * 60 * 60;
const challengeTime = 10 * 60_000;
const textEncoder = new TextEncoder();
const uuid=/^[a-f0-9]{8}-[a-f0-9]{4}-[1-8][a-f0-9]{3}-[89ab][a-f0-9]{3}-[a-f0-9]{12}$/i;
async function ticketOwner(session,env){const id=typeof env.PRODUCT_SESSIONS.owner==='function'?await env.PRODUCT_SESSIONS.owner(session.id):session.userId;return typeof id==='string'&&uuid.test(id)&&(!session.userId||session.userId===id)?id.toLowerCase():null}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname !== "/api/account")
      return reply(404, { error: "not-found" });
    const origin = request.headers.get("Origin");
    if (origin !== productOrigin || url.origin !== productOrigin) return reply(403, { error: "origin-required" });
    if (request.method !== "POST")
      return reply(405, { error: "method-not-allowed" });
    return handleRequest(request, env, origin);
  },
};

async function handleRequest(request, env, origin) {
  if (
    env.SUPABASE_URL !== providerOrigin ||
    !env.SUPABASE_PUBLISHABLE_KEY ||
    !env.ACCOUNT_SECRET ||
    !env.ACCOUNT_RPC_PROOF ||
    !env.ACCOUNT_LIMITER
  ) {
    return reply(503, { error: "account-unavailable" });
  }
  try {
    const ip = request.headers.get("CF-Connecting-IP") || "unknown";
    if (request.headers.get("Content-Type")?.split(";")[0].trim().toLowerCase() !== "application/json")
      return reply(415, { error: "json-required" });
    const body = await request.json().catch(() => null);
    if (body?.step === "workspace") return await workspace(body.operation, request, env);
    const bucket = body?.step === "guest" ? "guest:" : "ip:";
    if (!(await env.ACCOUNT_LIMITER.limit({ key: bucket + ip })).success)
      return reply(429, { error: "wait-and-retry" });
    if (body?.step === "guest") return await guestTrial(body, request, env);
    if (body?.step === "sign-out") return await signOut(request, env);
    if (body?.step === "begin") {
      return await begin(body, env, origin);
    }
    if (body?.step === "verify")
      return await verify(body, request, env, origin);
    return reply(400, { error: "invalid-request" });
  } catch {
    return reply(503, { error: "account-unavailable" });
  }
}

const workspaceFields = new Map([
  ['picture',[]], ['set-picture',['pixels']], ['remove-picture',[]],
  ['list',[]], ['profile',[]], ['open',['id']], ['set-profile',['name','revision']],
  ['create',['name','packed']], ['save',['id','revision','packed']],
  ['delete',['id','revision']], ['rename',['id','revision','name']],
]);

async function workspace(operation, request, env) {
  if (env.PRIVATE_WORKSPACE_ENABLED !== true || typeof env.workspace !== 'function')
    return reply(503,{error:'workspace-unavailable'});
  const session = await readProductSession(request,env);
  if (!session || !uuid.test(session.userId ?? '')) return reply(401,{error:'sign-in-required'});
  const fields = workspaceFields.get(operation?.action);
  if (!fields || Object.keys(operation).length !== fields.length+1 ||
      fields.some(key=>!Object.hasOwn(operation,key))) return reply(400,{error:'invalid-request'});
  if (!(await env.ACCOUNT_LIMITER.limit({key:'ip:edge-global'})).success)
    return reply(429,{error:'wait-and-retry'});
  // SQL rechecks the current ticket, provider and product membership at execution.
  // Never accept a client-selected workspace owner or use an application-wide session.
  const result = await env.workspace(session.id, operation);
  if (!result || typeof result!=='object' || Array.isArray(result)) return reply(503,{error:'workspace-unavailable'});
  if (Object.hasOwn(result,'error')) {
    const status = new Map([['sign-in-required',401],['not-found',404],['revision-conflict',409],
      ['storage-limit',413],['invalid-request',400]]).get(result.error);
    return status ? reply(status,{error:result.error}) : reply(503,{error:'workspace-unavailable'});
  }
  return reply(200,{step:'workspace',result});
}

function readCookie(request, name) {
  return request.headers
    .get("Cookie")
    ?.split(";")
    .map((value) => value.trim())
    .find((value) => value.startsWith(name + "="))
    ?.slice(name.length + 1);
}

async function readProductSession(request, env) {
  const session = await open(env, readCookie(request, sessionCookieName));
  if (session?.kind !== "session" ||
      typeof session.id !== "string" || !/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/.test(session.id) ||
      !Number.isSafeInteger(session.expiresAt) || session.expiresAt <= Date.now()) return null;
  return session;
}

async function signOut(request, env) {
  const session = await readProductSession(request, env);
  if (session && await env.PRODUCT_SESSIONS.revoke(session.id) !== true)
    return reply(503, { error: "account-unavailable" });
  return reply(200, { step: "signed-out" }, cookie("", 0, sessionCookieName));
}

async function guestTrial(body, request, env) {
  const session = await readProductSession(request, env);
  const now = Date.now();
  if (session) {
    const active = await env.PRODUCT_SESSIONS.active(session.id);
    if (typeof active !== "boolean") return reply(503, { error: "account-unavailable" });
    const serverNow = Date.now();
    if (active && session.expiresAt > serverNow){const userId=await ticketOwner(session,env);if(userId||typeof env.PRODUCT_SESSIONS.owner!=='function')return reply(200, { step: "signed-in", expiresAt: session.expiresAt, serverNow, remainingMs: session.expiresAt - serverNow,privateIdentityReady:!!userId,...(userId?{userId}:{}) });}
  }
  const saved = readCookie(request, guestCookieName);
  const trial = saved ? await open(env, saved) : null;
  if (!env.GUEST_TRIALS) return reply(503, { error: "account-unavailable" });
  if (trial?.kind === "guest" && /^[a-f0-9]{64}$/.test(trial.installationKey ?? "")) {
    const lease = await env.GUEST_TRIALS.read(trial.installationKey);
    if (!validLease(lease) || lease.expiresAt !== trial.expiresAt)
      return reply(503, { error: "account-unavailable" });
    return reply(200, { step: "guest", startedAt: lease.startedAt, expiresAt: lease.expiresAt,
      leaseId: trial.installationKey, serverNow: lease.serverNow, remainingMs: Math.max(0, lease.expiresAt - lease.serverNow), trialAvailable: false });
  }
  if (saved || body.allowStart !== true)
    return reply(200, { step: "guest", serverNow: now, remainingMs: 0, trialAvailable: !saved });
  if (typeof body.installationId !== "string" || !/^[a-f0-9]{8}-[a-f0-9]{4}-4[a-f0-9]{3}-[89ab][a-f0-9]{3}-[a-f0-9]{12}$/i.test(body.installationId))
    return reply(400, { error: "installation-id-required" });
  const installationKey = await mac(env, "guest-installation", body.installationId.toLowerCase());
  const lease = await env.GUEST_TRIALS.claim(installationKey);
  if (!validLease(lease)) return reply(503, { error: "account-unavailable" });
  const value = await seal(env, {kind: "guest", installationKey, expiresAt: lease.expiresAt});
  return reply(200, {step: "guest", leaseId: installationKey, startedAt: lease.startedAt, expiresAt: lease.expiresAt, serverNow: lease.serverNow,
    remainingMs: Math.max(0, lease.expiresAt - lease.serverNow), trialAvailable: false}, cookie(value, guestCookieAge, guestCookieName));
}
function validLease(value) {
  return value && [value.startedAt, value.expiresAt, value.serverNow].every(Number.isSafeInteger)
    && value.startedAt > 0 && value.expiresAt - value.startedAt === guestDuration && value.serverNow >= value.startedAt;
}

async function begin(body, env, origin) {
  const email =
    typeof body.email === "string" ? body.email.trim().toLowerCase() : "";
  const { mode, password } = body;
  if (
    !["register", "sign-in", "reset-password"].includes(mode) ||
    email.length > 254 ||
    !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email) ||
    typeof password !== "string" ||
    password.length < 12 ||
    password.length > 256
  ) {
    return reply(400, { error: "invalid-email-or-password" });
  }

  if (
    !(
      await env.ACCOUNT_LIMITER.limit({
        key: "email:" + (await mac(env, "limit", email)),
      })
    ).success
  ) {
    return reply(429, { error: "wait-and-retry" });
  }

  const passwordProof = await mac(
    env,
    "product-password",
    JSON.stringify([email, password]),
  );
  if (mode === "sign-in") {
    const accepted = await rpc(env, "adigunelectplan_check_product_password", {
      email_address: email,
      password_proof: passwordProof,
    });
    if (!accepted) return reply(401, { error: "invalid-product-credentials" });
  }
  const otpPath = new URL("/auth/v1/otp", env.SUPABASE_URL);
  otpPath.searchParams.set("redirect_to", origin);
  const sent = await provider(env, otpPath.pathname + otpPath.search, {
    email,
    create_user: mode === "register",
  });
  if (sent.status === 429) return rateLimited(sent);
  if (!sent.ok) {
    const detail = await sent.json().catch(() => null);
    const code = detail?.error_code ?? detail?.code;
    if (
      mode !== "reset-password" ||
      !["otp_disabled", "user_not_found"].includes(code)
    ) {
      return reply(503, { error: "email-code-unavailable" });
    }
  }

  const challenge = await seal(env, {
    mode,
    email,
    passwordProof,
    origin,
    expiresAt: Date.now() + challengeTime,
  });
  return reply(
    200,
    { step: "verify" },
    cookie(challenge, challengeTime / 1000),
  );
}

async function verify(body, request, env, origin) {
  const saved = readCookie(request, cookieName);
  const challenge = await open(env, saved);
  if (
    !challenge ||
    challenge.origin !== origin ||
    challenge.expiresAt <= Date.now()
  )
    return reply(400, { error: "email-code-request-required" });
  if (typeof body.code !== "string" || !/^\d{6,10}$/.test(body.code))
    return reply(400, { error: "invalid-email-code" });
  const requestedAt = Date.now();
  const checked = await provider(env, "/auth/v1/verify", {
    email: challenge.email,
    token: body.code,
    type: "email",
  });
  if (checked.status === 429) return rateLimited(checked);
  if (checked.status >= 500)
    return reply(503, { error: "account-unavailable" });
  if (!checked.ok)
    return reply(401, { error: "invalid-or-expired-email-code" });
  const session = await checked.json();
  if (
    !session?.access_token ||
    !session.refresh_token ||
    !session.user?.email_confirmed_at ||
    typeof session.user.id!=="string"||!uuid.test(session.user.id)||
    session.user.is_anonymous ||
    session.user.email?.toLowerCase() !== challenge.email
  ) {
    return reply(503, { error: "account-unavailable" });
  }

  const registration = challenge.mode === "register";
  const recovery = challenge.mode === "reset-password";
  // GoTrue can supply either an absolute expiry or a lifetime in seconds.
  // Never start the relative timer after waiting for the provider or the RPC.
  const deadlines = [requestedAt + sessionAge * 1000];
  if (!registration && !recovery) {
    for (const [seconds, base] of [[session.expires_at, 0], [session.expires_in, requestedAt]]) {
      if (seconds === undefined) continue;
      const deadline = base + seconds * 1000;
      if (!Number.isSafeInteger(seconds) || seconds <= 0 || !Number.isSafeInteger(deadline))
        return reply(503, { error: "account-unavailable" }, cookie("", 0));
      deadlines.push(deadline);
    }
    if (deadlines.length === 1 || Math.min(...deadlines) <= Date.now())
      return reply(503, { error: "account-unavailable" }, cookie("", 0));
  }
  const operation = registration
    ? "adigunelectplan_activate_product_account"
    : recovery
      ? "adigunelectplan_reset_product_password"
      : "adigunelectplan_verify_product_session";
  const accepted = await rpc(
    env,
    operation,
    {
      email_address: challenge.email,
      password_proof: challenge.passwordProof,
    },
    session.access_token,
  );
  const cleared = cookie("", 0);
  if (!accepted)
    return reply(
      registration ? 409 : 401,
      { error: "product-account-not-authorized" },
      cleared,
    );
  if (recovery) return reply(200, { step: "password-reset" }, cleared);
  if (registration) return reply(200,{step:"registered"},cleared);
  const serverNow = Date.now();
  const expiresAt = Math.min(...deadlines);
  const remainingMs = expiresAt - serverNow;
  if (remainingMs < 1000) return reply(503, { error: "account-unavailable" }, cleared);
  const id = crypto.randomUUID();
  if (await env.PRODUCT_SESSIONS.issue(id, expiresAt, session.access_token) !== true)
    return reply(503, { error: "account-unavailable" });
  const sessionValue = await seal(env, {kind: "session", id, expiresAt,userId:session.user.id.toLowerCase()});
  return reply(200, {step: "signed-in", expiresAt, serverNow, remainingMs,privateIdentityReady:true,userId:session.user.id.toLowerCase()}, [
    cleared,
    cookie(sessionValue, Math.floor(remainingMs / 1000), sessionCookieName),
  ]);
}

function rateLimited(response) {
  const hint = response.headers.get("retry-after")?.trim() ?? "";
  let seconds;
  if (/^[0-9]{1,5}$/.test(hint)) seconds = Number(hint);
  else if (/^[A-Z][a-z]{2}, \d{2} [A-Z][a-z]{2} \d{4} \d{2}:\d{2}:\d{2} GMT$/.test(hint)) {
    const time = Date.parse(hint);
    if (Number.isFinite(time) && new Date(time).toUTCString() === hint)
      seconds = Math.ceil((time - Date.now()) / 1000);
  }
  const payload = {error: "wait-and-retry"};
  if (seconds > 0 && seconds <= 86400) payload.retryAfterSeconds = seconds;
  return reply(429, payload);
}

function provider(env, path, data, token, schema) {
  const headers = {
    apikey: env.SUPABASE_PUBLISHABLE_KEY,
    "Content-Type": "application/json",
  };
  if (token) headers.Authorization = "Bearer " + token;
  if (schema) headers["Content-Profile"] = schema;
  return fetch(new URL(path, env.SUPABASE_URL), {
    method: "POST",
    headers,
    body: JSON.stringify(data),
    redirect: "error",
    signal: AbortSignal.timeout(10_000),
  });
}

async function rpc(env, name, data, token) {
  const prefix = env.PRODUCT_ACCOUNT_PREFIX ?? "adigunelectplan";
  if (prefix !== "adigunelectplan")
    throw new Error("Invalid account namespace");
  const response = await provider(
    env,
    "/rest/v1/rpc/" + name.replace(/^adigunelectplan/, prefix),
    { ...data, worker_proof: env.ACCOUNT_RPC_PROOF },
    token,
    "public",
  );
  if (!response.ok) throw new Error("Account authorization unavailable");
  const allowed = await response.json();
  if (typeof allowed !== "boolean")
    throw new Error("Invalid account authorization result");
  return allowed;
}

function reply(status, payload, setCookie) {
  const headers = new Headers({
    "Cache-Control": "no-store",
    "X-Content-Type-Options": "nosniff",
  });
  for (const value of [setCookie].flat().filter(Boolean))
    headers.append("Set-Cookie", value);
  return Response.json(payload, { status, headers });
}

function cookie(value, expires, name = cookieName) {
  return `${name}=${value}; Path=/; Max-Age=${expires}; Secure; HttpOnly; SameSite=Lax`;
}

function hex(bytes) {
  return Array.from(new Uint8Array(bytes), (byte) =>
    byte.toString(16).padStart(2, "0"),
  ).join("");
}

function unhex(string) {
  return Uint8Array.from(string.match(/../g), (byte) => parseInt(byte, 16));
}

async function mac(env, purpose, value) {
  const key = await crypto.subtle.importKey(
    "raw",
    textEncoder.encode("adigunelectplan:" + purpose + ":" + env.ACCOUNT_SECRET),
    { name: "HMAC", hash: "SHA-256" },
    false,
    ["sign"],
  );
  return hex(await crypto.subtle.sign("HMAC", key, textEncoder.encode(value)));
}

async function sealKey(env) {
  const digest = await crypto.subtle.digest(
    "SHA-256",
    textEncoder.encode("adigunelectplan:challenge:" + env.ACCOUNT_SECRET),
  );
  return crypto.subtle.importKey("raw", digest, "AES-GCM", false, [
    "encrypt",
    "decrypt",
  ]);
}

async function seal(env, data) {
  const iv = crypto.getRandomValues(new Uint8Array(12));
  const ciphertext = await crypto.subtle.encrypt(
    { name: "AES-GCM", iv },
    await sealKey(env),
    textEncoder.encode(JSON.stringify(data)),
  );
  return hex(iv) + "." + hex(ciphertext);
}

async function open(env, value) {
  if (!value || !/^[0-9a-f]{24}\.(?:[0-9a-f]{2}){17,1024}$/.test(value))
    return null;
  try {
    const [iv, ciphertext] = value.split(".");
    const plaintext = await crypto.subtle.decrypt(
      { name: "AES-GCM", iv: unhex(iv) },
      await sealKey(env),
      unhex(ciphertext),
    );
    return JSON.parse(new TextDecoder().decode(plaintext));
  } catch {
    return null;
  }
}
