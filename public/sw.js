/* Service worker untuk Remote di ponsel.
   - Aset (/assets/, /js/, /icons/, favicon, manifest) langsung dari cache dan
     diperbarui di latar belakang, jadi papan terbuka cepat.
   - HTML dan /api/ selalu dari jaringan.
   - Desktop tidak pernah dilayani dari cache: ia satu mesin dengan servernya. */

const CACHE = "kumideck-3";
const AWAL = [
  "/favicon.svg", "/manifest.webmanifest", "/icons/icon-192.png",
  "/assets/dasar.css", "/assets/remote.css", "/assets/sprite.svg",
  "/js/remote/main.js", "/js/remote/papan.js", "/js/remote/bawah.js", "/js/remote/keadaan.js",
  "/js/inti/api.js", "/js/inti/dom.js", "/js/inti/tema.js", "/js/inti/ubin.js", "/js/inti/ikon.js", "/js/inti/label.js", "/js/inti/aksi.js",
];
const ASET = /^\/(assets|js|icons)\/|^\/(favicon\.svg|manifest\.webmanifest)$/;

self.addEventListener("install", (e) => {
  e.waitUntil(caches.open(CACHE)
    /* Satu berkas yang gagal tidak boleh membatalkan semuanya. */
    .then((c) => Promise.all(AWAL.map((j) => c.add(new Request(j, { cache: "reload" })).catch(() => {}))))
    .then(() => self.skipWaiting()));
});

self.addEventListener("activate", (e) => {
  e.waitUntil(caches.keys()
    .then((n) => Promise.all(n.filter((k) => k !== CACHE).map((k) => caches.delete(k))))
    .then(() => self.clients.claim()));
});

self.addEventListener("fetch", (e) => {
  const url = new URL(e.request.url);
  if (e.request.method !== "GET" || e.request.mode === "navigate" || url.origin !== location.origin || !ASET.test(url.pathname)) return;
  e.respondWith(layani(e));
});

async function layani(e) {
  const klien = e.clientId && await self.clients.get(e.clientId);
  if (!klien || !new URL(klien.url).pathname.startsWith("/remote")) return fetch(e.request);
  const cache = await caches.open(CACHE);
  const ada = await cache.match(e.request);
  const baru = fetch(e.request).then((r) => {
    if (r.ok) cache.put(e.request, r.clone());
    return r;
  });
  if (!ada) return baru;
  e.waitUntil(baru.catch(() => {}));
  return ada;
}
