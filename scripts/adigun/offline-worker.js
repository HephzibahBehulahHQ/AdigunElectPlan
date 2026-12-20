'use strict';
// Generated at packaging. Cache known public assets only, never session or project responses.
const prefix = 'adigunelectplan-studio-';
const cacheName = prefix + '__BUILD__';
const files = __FILES__;
const root = self.registration.scope;
const urls = new Map(Object.keys(files).map(path => [new URL(path, root).href, path]));
urls.set(root, 'index.html');
urls.set(new URL('studio/', root).href, 'studio/index.html');

self.addEventListener('install', event => {
  event.waitUntil((async () => {
    const cache = await caches.open(cacheName);
    // Browser integrity checking prevents partial deployments from mixing releases.
    await cache.addAll(Object.entries(files).map(([path, digest]) => {
      const bytes = digest.match(/../g).map(hex => parseInt(hex, 16));
      return new Request(new URL(path, root), {
        credentials: 'omit', redirect: 'error', cache: 'no-cache',
        integrity: 'sha256-' + btoa(String.fromCharCode(...bytes))
      });
    }));
  })());
});

self.addEventListener('activate', event => {
  event.waitUntil((async () => {
    for (const key of await caches.keys()) {
      if (key.startsWith(prefix) && key !== cacheName) await caches.delete(key);
    }
    await self.clients.claim();
  })());
});

self.addEventListener('fetch', event => {
  const request = event.request;
  if (request.method !== 'GET' || request.headers.has('authorization') || request.headers.has('range')) return;
  const resource = new URL(request.url);
  resource.hash = "";
  const path = urls.get(resource.href);
  if (!path) return;
  event.respondWith((async () => {
    // Always check for a current release online. Immutable hashed modules can be large.
    const cache = await caches.open(cacheName);
    const cached = await cache.match(new URL(path, root));
    if (cached && !navigator.onLine) return cached;
    if (cached && /-[0-9a-f]{16}(_bg)?\.(wasm|js)$/.test(path)) return cached;
    try {
      const fresh = await fetch(request);
      return fresh.ok || !cached ? fresh : cached;
    } catch (error) {
      if (cached) return cached;
      throw error;
    }
  })());
});
