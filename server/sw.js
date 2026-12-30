// Service Worker：静态资源缓存
// 【教学：SW 生命周期】
//   install：安装时把关键页面预缓存进 caches（caches.open + addAll）
//   activate：清理旧版本缓存（版本号 CACHE 变化时）
//   fetch：每次请求都经过这里——按请求类型分流（M7 第 5 步）：
//     /static/ 开头 → Cache-first（静态资源不变，命中直接返回）
//
// M6 实际验证发现的两个坑：
//   1. 注册必须显式 { scope: '/' }，否则 SW 只管 /static/ 管不到页面导航
//   2. 光有 fetch 缓存不够——首次注册的页面还没被 SW 控制，
//      导航请求从未经过 SW 就进不了缓存；必须 install 时 addAll 预缓存
const CACHE = 'train-record-v16';
const ENTRY = '/static/app/';
const BUNDLE = /^\/static\/app\/[\w-]+\.(?:js|wasm)$/;
const PRECACHE = [
    '/static/app/mark.svg',
    '/static/app/manifest.webmanifest',
    '/static/app/icon-192.png',
    '/static/app/icon-512.png',
];

function isStatic(url) {
    return url.origin === self.location.origin && url.pathname.startsWith('/static/');
}

function isEntry(path) {
    return path === ENTRY || path === ENTRY + 'index.html';
}

async function storeApp(cache, response) {
    if (response.status !== 200 || response.redirected) throw new Error(ENTRY);
    const html = await response.clone().text();
    const assets = [];
    for (const [link] of html.matchAll(/<link\b[^>]*>/gi)) {
        const path = link.match(/\bhref=["']([^"']+)["']/i)?.[1];
        if (!path || !BUNDLE.test(path)) continue;
        const integrity = link.match(/\bintegrity=["']([^"']+)["']/i)?.[1];
        if (!integrity) throw new Error(path);
        assets.push({ path, integrity });
    }
    if (!assets.some(a => a.path.endsWith('.js')) || !assets.some(a => a.path.endsWith('.wasm'))) {
        throw new Error(ENTRY);
    }
    await Promise.all(assets.map(async ({ path, integrity }) => {
        if (await cache.match(path)) return;
        const asset = await fetch(path, { cache: 'no-cache', integrity });
        if (asset.status !== 200 || asset.redirected) throw new Error(path);
        await cache.put(path, asset);
    }));
    await cache.put(ENTRY, response);
}

self.addEventListener('install', (e) => {
    e.waitUntil((async () => {
        const cache = await caches.open(CACHE);
        await Promise.all(PRECACHE.map(url => cache.add(url).catch(() => null)));
        const windows = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
        if (windows.some(client => isEntry(new URL(client.url).pathname)) || await caches.match(ENTRY)) {
            await storeApp(cache, await fetch(ENTRY, { cache: 'no-cache' }));
        }
        await self.skipWaiting();
    })());
});

self.addEventListener('activate', (e) => {
    e.waitUntil((async () => {
        const old = (await caches.keys()).filter(k => /^train-record-v\d+$/.test(k) && k !== CACHE);
        await Promise.all(old.map(k => caches.delete(k)));
        await self.clients.claim();
    })());
});

async function staticResponse(e, path) {
    const entry = isEntry(path);
    const key = entry ? ENTRY : e.request;
    const cache = await caches.open(CACHE).catch(() => null);
    if (!cache) return fetch(e.request);
    if (!entry) {
        const hit = await cache.match(key);
        if (hit) return hit;
        if (BUNDLE.test(path)) return fetch(e.request);
    }
    try {
        const response = await fetch(e.request);
        if (response.status === 200 && !response.redirected) {
            const copy = response.clone();
            e.waitUntil((entry ? storeApp(cache, copy) : cache.put(key, copy)).catch(() => null));
        }
        return response;
    } catch {
        return (entry && await cache.match(key)) || Response.error();
    }
}

self.addEventListener('fetch', (e) => {
    if (e.request.method !== 'GET' || e.request.headers.has('Range')) return;
    const url = new URL(e.request.url);
    if (isStatic(url)) e.respondWith(staticResponse(e, url.pathname));
});
