(async () => {
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const say = async (m) => { document.title = m; await wait(150); };
  const step = async (name, fn) => {
    await say(`-- ${name}`);
    let out;
    try { out = await fn(); } catch (e) { out = `throw ${e?.message ?? e}`; }
    await wait(1200);
    await say(`   ${name} => ${out}`);
  };
  const click = (href, target) => {
    const a = document.createElement('a');
    a.href = href;
    if (target) a.target = target;
    a.rel = 'noopener noreferrer';
    document.body.append(a);
    const left = a.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
    a.remove();
    return left ? 'left to the webview' : 'opened in the browser by the page';
  };
  // trusted=true means a person clicked in the window during the run.
  document.addEventListener('click', (e) => {
    if (e.isTrusted) document.title = 'REAL USER CLICK';
  }, true);
  await wait(3000);
  await say(`ua ${navigator.userAgent}`);
  await say(`origin ${location.origin} text "${document.body.innerText.replace(/\s+/g, ' ').slice(0, 160)}"`);
  await document.fonts.ready;
  await say(`fonts ${[...document.fonts].filter((f) => f.status === 'loaded').map((f) => `${f.family} ${f.weight}`).join(', ') || 'none loaded'}`);
  await say(`service worker ${(await navigator.serviceWorker?.getRegistrations?.().catch(() => []))?.length || 0}`);
  // What the shell gives the page. Only the presence of a link is reported, not its value.
  const bridge = window.__TAURI_INTERNALS__;
  await step('deep-link listener', () => bridge.invoke('plugin:event|listen', {
    event: 'deep-link://new-url',
    target: { kind: 'Any' },
    handler: bridge.transformCallback((e) => { document.title = `PAGE GOT LINK ${String(e.payload).split('?')[0]}`; }),
  }));
  await step('command outside the capability', () => bridge.invoke('plugin:updater|check'));
  await step('file through opener', () => bridge.invoke('plugin:opener|open_url', { url: 'file:///etc/hosts' }));
  const api = (path) => fetch(`https://www.fluenvo.com${path}`, { headers: { 'X-Fluenvo-App': 'tauri/0.0.0' } })
    .then(async (r) => `${r.status} ${(await r.text()).slice(0, 80)}`);
  await step('api open', () => api('/api/app-config'));
  await step('api needs sign-in', () => api('/api/vnd-status'));
  // The app plays YouTube through this page of the site: straight from the bundle it is "Error 153".
  await step('youtube player', () => new Promise((res) => {
    const f = document.createElement('iframe');
    f.allow = 'autoplay; encrypted-media';
    f.src = 'https://www.fluenvo.com/player.html?v=aqz-KE-bpKQ&autoplay=1';
    const end = (r) => { f.remove(); res(r); };
    window.addEventListener('message', (e) => {
      if (e.source !== f.contentWindow || !e.data) return;
      if (e.data.fluenvoPlayer === 'error') end(`error ${e.data.data}`);
      if (e.data.fluenvoPlayer === 'state' && e.data.data === 1) end('playing');
    });
    setTimeout(() => end('no answer: is player.html on the site yet?'), 20000);
    document.body.append(f);
  }));
  await step('youtube iframe stays in app', () => new Promise((res) => {
    const f = document.createElement('iframe');
    f.src = 'https://www.youtube.com/embed/aqz-KE-bpKQ?enablejsapi=1';
    f.onload = () => res('iframe loaded');
    setTimeout(() => res('iframe timeout'), 15000);
    document.body.append(f);
  }));
  await step('blank link, foreign host', () => click('https://t.me/share/url?text=x', '_blank'));
  await step('blank link, own host', () => click('#/terms', '_blank'));
  await step('plain link, foreign host', () => click('https://example.com/plain'));
  await step('window.open foreign', () => String(window.open('https://example.com/open', '_blank')));
  await step('window.open after await', async () => { await wait(2500); return String(window.open('https://example.com/late', '_blank')); });
  await step('window.open empty', () => String(window.open('', '_blank')));
  await step('location.href foreign', () => { window.location.href = 'https://example.com/href'; return 'set'; });
  await step('file scheme', () => click('file:///etc/hosts'));
  const hosts = {};
  performance.getEntriesByType('resource').forEach((r) => {
    const u = new URL(r.name);
    const key = u.host === 'www.fluenvo.com' ? u.host + u.pathname : u.host;
    hosts[key] = (hosts[key] || 0) + 1;
  });
  await say(`requests ${JSON.stringify(hosts)}`);
  await say(`still at ${location.href}`);
  await say('DONE');
})();
