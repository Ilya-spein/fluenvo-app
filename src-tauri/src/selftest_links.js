(async () => {
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const say = async (m) => { document.title = m; await wait(150); };
  const step = async (name, fn) => {
    await say(`-- ${name}`);
    let out;
    try { out = await fn(); } catch (e) { out = `throw ${e.name}: ${e.message}`; }
    await wait(1200);
    await say(`   ${name} => ${out}`);
  };
  const click = (href, target) => {
    const a = document.createElement('a');
    a.href = href;
    if (target) a.target = target;
    a.rel = 'noopener noreferrer';
    document.body.append(a);
    a.click();
    a.remove();
    return 'clicked';
  };
  // trusted=true means a person clicked in the window during the run.
  document.addEventListener('click', (e) => {
    if (e.isTrusted) document.title = 'REAL USER CLICK';
  }, true);
  await wait(3000);
  await say(`ua ${navigator.userAgent}`);
  await say(`tauri=${!!window.__TAURI__} sw=${'serviceWorker' in navigator} bodyLen=${document.body.innerText.length}`);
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
  await say(`still at ${location.href}`);
  await say('DONE');
})();
