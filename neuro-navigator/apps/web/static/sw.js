// sw.js — service worker for push notifications and offline caching

const CACHE = 'neuro-v1';
const PRECACHE = ['/', '/chat', '/favourites', '/guardian'];

self.addEventListener('install', (e) => {
  e.waitUntil(
    caches.open(CACHE).then((c) => c.addAll(PRECACHE))
  );
  self.skipWaiting();
});

self.addEventListener('activate', (e) => {
  e.waitUntil(
    caches.keys().then((keys) =>
      Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k)))
    )
  );
  self.clients.claim();
});

self.addEventListener('fetch', (e) => {
  // network-first for API calls, cache-first for static assets
  if (e.request.url.includes('/api/')) {
    e.respondWith(
      fetch(e.request).catch(() => caches.match(e.request))
    );
    return;
  }

  e.respondWith(
    caches.match(e.request).then((cached) =>
      cached || fetch(e.request).then((res) => {
        if (res.ok) {
          const clone = res.clone();
          caches.open(CACHE).then((c) => c.put(e.request, clone));
        }
        return res;
      })
    )
  );
});

// push notification handler
self.addEventListener('push', (e) => {
  if (!e.data) return;

  const data = e.data.json();

  e.waitUntil(
    self.registration.showNotification(data.title ?? 'Neuro Navigator', {
      body: data.body,
      icon: '/icons/icon-192.png',
      badge: '/icons/badge-72.png',
      // gentle vibration — not jarring
      vibrate: [150, 80, 150],
      data: { locationId: data.locationId, url: data.url },
      actions: [
        { action: 'view',  title: 'View on map' },
        { action: 'mute',  title: 'Mute this place' },
      ],
      // silent: true for crowd alerts (informational, not urgent)
      // silent: false for panic alerts
      silent: data.type !== 'panic',
    })
  );
});

self.addEventListener('notificationclick', (e) => {
  e.notification.close();

  const { action } = e;
  const { locationId, url } = e.notification.data ?? {};

  if (action === 'view' || !action) {
    const target = locationId ? `/?highlight=${locationId}` : (url ?? '/');
    e.waitUntil(
      clients.matchAll({ type: 'window' }).then((wins) => {
        const existing = wins.find((w) => w.focused);
        if (existing) {
          existing.navigate(target);
          existing.focus();
        } else {
          clients.openWindow(target);
        }
      })
    );
  }

  if (action === 'mute') {
    // fire-and-forget — mute this location's alerts
    fetch('/api/notifications/mute', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ locationId }),
    });
  }
});
