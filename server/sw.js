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
const CACHE = 'train-record-v15';
const PRECACHE = [
    '/static/app/',
    '/static/app/mark.svg',
    '/static/app/manifest.webmanifest',
    '/static/app/icon-192.png',
    '/static/app/icon-512.png',
];

self.addEventListener('install', (e) => {
    // 逐条预缓存：生产环境可能没有 /static/app/（未构建 WASM），
    // 单条失败不应让整个 Service Worker 安装失败。
    e.waitUntil(
        caches.open(CACHE).then((c) =>
            Promise.all(PRECACHE.map((url) => c.add(url).catch(() => null)))
        )
    );
    self.skipWaiting();
});

function isStatic(url) {
    return url.origin === self.location.origin && url.pathname.startsWith('/static/');
}

self.addEventListener('activate', (e) => {
    e.waitUntil((async () => {
        const old = (await caches.keys()).filter(k => /^train-record-v\d+$/.test(k) && k !== CACHE);
        await Promise.all(old.map(k => caches.delete(k)));
        await self.clients.claim();
    })());
});

self.addEventListener('message', (e) => {
    if (!Array.isArray(e.data?.preload)) return;
    const assets = e.data.preload.slice(0, 2).filter(href =>
        typeof href === 'string' && href.startsWith(self.location.origin + '/static/app/') &&
        /^\/static\/app\/[\w-]+\.(js|wasm)$/.test(href.slice(self.location.origin.length))
    );
    e.waitUntil(caches.open(CACHE).then(cache => Promise.all(assets.map(href =>
        cache.add(new Request(href, { mode: 'same-origin', cache: 'only-if-cached' })).catch(() => null)
    ))));
});

async function staticResponse(e, path) {
    const entry = path === '/static/app/' || path === '/static/app/index.html';
    const key = entry ? '/static/app/' : e.request;
    const cache = await caches.open(CACHE).catch(() => null);
    if (!cache) return fetch(e.request);
    if (!entry) {
        const hit = await cache.match(key);
        if (hit) return hit;
    }
    try {
        const response = await fetch(e.request);
        if (response.status === 200 && !response.redirected) {
            e.waitUntil(cache.put(key, response.clone()).catch(() => null));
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
