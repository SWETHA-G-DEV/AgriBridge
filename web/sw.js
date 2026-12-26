const CACHE = "agribridge-v10";
const SHELL = ["/", "/index.html", "/style.css", "/auth.js","/ui.css","/voice.js","/offline.js", "/script.js", "/backend.js", "/farmer.js", "/prices.js", "/manifest.json", "/icon-192.png", "/icon-512.png"];
const CACHEABLE_API = ["/api/prices", "/api/markets", "/api/commodities"];

self.addEventListener("install", (e) => {
  e.waitUntil(caches.open(CACHE).then((c) => c.addAll(SHELL)).then(() => self.skipWaiting()));
});

self.addEventListener("activate", (e) => {
  e.waitUntil(
    caches.keys().then((keys) => Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim())
  );
});


self.addEventListener("fetch", (e) => {
  const req = e.request;
  if (req.method !== "GET") return;
  const url = new URL(req.url);
  if (url.origin !== self.location.origin) return;

  if (url.pathname.startsWith("/api/") && !CACHEABLE_API.some((p) => url.pathname === p || url.pathname.startsWith(p + "/"))) {
    return;
  }

  e.respondWith(
    fetch(req)
      .then((res) => {
        if (res && res.ok) {
          const copy = res.clone();
          caches.open(CACHE).then((c) => c.put(req, copy));

        }
        return res;
      })
      .catch(() => caches.match(req).then((hit) => {
        if (!hit) return caches.match("/index.html");
        const headers = new Headers(hit.headers);
        headers.set("x-from-cache", "1");
        return new Response(hit.body, { status: hit.status, headers });
      }))
  );
});
