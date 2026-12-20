const endpoint = 'https://fqcbfnktdvqojyezxeis.supabase.co/functions/v1/adigunelectplan-accounts';
const sessionKey = 'adigunelectplan.account.session.v1';
const sealed = /^[0-9a-f]{24}\.(?:[0-9a-f]{2}){17,1024}$/;
const uuid = /^[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i;
const modes = new Set(['sign-in', 'register', 'reset-password']);

export function createElectPlanAccount({fetcher = fetch, storage} = {}) {
  let challenge = null;
  let session = null;
  let pending = false;
  try {
    storage ??= globalThis.sessionStorage;
    const saved = storage?.getItem(sessionKey);
    if (typeof saved === 'string' && sealed.test(saved)) session = saved;
  } catch {
    // Account actions still work in memory when the browser blocks storage.
  }

  function rememberSession(value) {
    session = value;
    try {
      if (value) storage?.setItem(sessionKey, value);
      else storage?.removeItem(sessionKey);
    } catch {
      // The server remains authoritative even if the storage copy is stale.
    }
  }

  async function request(body, tickets, expected) {
    if (pending) throw new Error('account-busy');
    pending = true;
    try {
      const response = await fetcher(endpoint, {
        method: 'POST',
        headers: {'Content-Type': 'application/json'},
        credentials: 'omit',
        redirect: 'error',
        cache: 'no-store',
        signal: AbortSignal.timeout(15000),
        body: JSON.stringify({...body, tickets}),
      });
      const result = await response.json();
      if (!response.ok) {
        const code = typeof result?.error === 'string' && /^[a-z-]{1,60}$/.test(result.error)
          ? result.error : 'account-unavailable';
        const error = new Error(code);
        if (response.status === 429 && code === 'wait-and-retry' &&
            Number.isInteger(result.retryAfterSeconds) && result.retryAfterSeconds > 0 && result.retryAfterSeconds <= 86400)
          error.retryAfterSeconds = result.retryAfterSeconds;
        if (result?.ticketUpdates?.challenge === null) challenge = null;
        throw error;
      }
      if (!expected.includes(result?.step)) throw new Error('account-unavailable');
      const updates = result.ticketUpdates ?? {};
      for (const kind of ['challenge', 'session']) {
        if (Object.hasOwn(updates, kind) && updates[kind] !== null &&
            (typeof updates[kind] !== 'string' || !sealed.test(updates[kind]))) {
          throw new Error('account-unavailable');
        }
      }
      if ((result.step === 'verify' && !updates.challenge) ||
          (body.step === 'verify' && updates.challenge !== null) ||
          (body.step === 'verify' && result.step === 'signed-in' && !updates.session) ||
          (result.step === 'signed-out' && updates.session !== null) ||
          (result.step === 'signed-in' && !Number.isFinite(result.expiresAt))) {
        throw new Error('account-unavailable');
      }
      if (Object.hasOwn(updates, 'challenge')) challenge = updates.challenge;
      if (Object.hasOwn(updates, 'session')) rememberSession(updates.session);
      if (body.step === 'guest' && result.step === 'guest' && session) rememberSession(null);
      const safe = result.step === 'signed-in'
        ? {step: result.step, expiresAt: result.expiresAt, privateIdentityReady: result.privateIdentityReady === true && typeof result.userId === 'string' && uuid.test(result.userId)}
        : {step: result.step};
      if (safe.privateIdentityReady) safe.userId = result.userId;
      if (body.step === 'guest' && body.allowStart === true) safe.remainingMs = result.remainingMs;
      return safe;
    } finally {
      pending = false;
    }
  }

  return {
    startTrial(installationId) {
      try {
        const saved = storage?.getItem(sessionKey);
        session = typeof saved === 'string' && sealed.test(saved) ? saved : null;
      } catch {
        // Keep the in-memory session if browser storage is unavailable.
      }
      return request({step: 'guest', allowStart: true, installationId}, session ? {session} : {}, ['guest', 'signed-in']);
    },
    status() {
      return session
        ? request({step: 'guest', allowStart: false}, {session}, ['guest', 'signed-in'])
        : Promise.resolve({step: 'guest'});
    },
    async begin(mode, email, password) {
      if (!modes.has(mode)) throw new Error('invalid-request');
      return request({step: 'begin', mode, email, password}, {}, ['verify']);
    },
    async verify(code) {
      if (!challenge) throw new Error('invalid-email-code');
      return request({step: 'verify', code}, {challenge}, ['signed-in', 'registered', 'password-reset']);
    },
    signOut() {
      return request({step: 'sign-out'}, session ? {session} : {}, ['signed-out']);
    },
  };
}
