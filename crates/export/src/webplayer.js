// Trình xem trang web (khổ web-page): các mục xếp chồng, mỗi mục một khung tự khớp chiều cao.
function webplayer(DECK) {
  const $ = id => document.getElementById(id), blobs = new Map();
  const norm = p => { const o = []; for (const s of p.split('/')) { if (s === '..') o.pop(); else if (s && s !== '.') o.push(s); } return o.join('/'); };
  const bytes = b => Uint8Array.from(atob(b), c => c.charCodeAt(0));
  const script = i => $('f' + i).textContent;
  const dirOf = p => p.split('/').slice(0, -1).join('/');
  window.hpUrl = (dir, u) => {
    if (!u || /^([a-z][\w+.-]*:|\/\/|#)/i.test(u)) return null;
    const raw = u.split(/[?#]/)[0]; let p; try { p = norm(dir + '/' + decodeURIComponent(raw)); } catch { return null; }
    const i = DECK.files[p]; if (i == null) return null;
    if (!blobs.has(p)) {
      blobs.set(p, '');
      let d = bytes(script(i[0]));
      if (/\.css$/i.test(p)) d = new TextDecoder().decode(d).replace(/url\(\s*(['"]?)([^'")]+)\1\s*\)/g, (m, q, x) => { const b = window.hpUrl(dirOf(p), x); return b ? `url("${b}")` : m; }).replace(/@import\s+(['"])([^'"]+)\1/g, (m, q, x) => { const b = window.hpUrl(dirOf(p), x); return b ? `@import "${b}"` : m; });
      blobs.set(p, URL.createObjectURL(new Blob([d], { type: i[1] })));
    }
    const f = u.match(/#.*$/); return blobs.get(p) + (f ? f[0] : '');
  };
  // phím để trình duyệt cuộn trang, không chuyển mục
  window.hpKey = () => false;
  // chạy trong từng mục: báo chiều cao, bấm #mã-mục thì trang ngoài cuộn tới, link ngoài mở tab mới
  const inner = id => {
    const P = parent, post = () => { const b = document.body; if (b) P.postMessage({ deck: 'h', id, h: Math.ceil(b.scrollHeight) }, '*'); };
    addEventListener('load', post); addEventListener('resize', post);
    document.addEventListener('DOMContentLoaded', () => { post(); new ResizeObserver(post).observe(document.body); });
    document.addEventListener('click', e => {
      const a = e.target.closest && e.target.closest('a[href]'); if (!a) return;
      const h = a.getAttribute('href') || '';
      if (h.startsWith('#')) { e.preventDefault(); if (h.length > 1) P.postMessage({ deck: 'go', id: decodeURIComponent(h.slice(1)) }, '*'); }
      else if (!/^(tel|mailto|sms|javascript):/i.test(h)) { a.target = '_blank'; a.rel = 'noopener'; }
    }, true);
  };
  const doc = (file, id) => {
    let h = new TextDecoder().decode(bytes(script(DECK.files[file][0]))); const dir = dirOf(file);
    h = h.replace(/(<(?!a\b)[a-z][^>]*?\s)(src|href|poster)\s*=\s*(["'])([^"']+)\3/gi, (m, a, k, q, u) => { const b = window.hpUrl(dir, u); return b ? `${a}${k}=${q}${b}${q}` : m; })
      .replace(/url\(\s*(['"]?)([^'")]+)\1\s*\)/g, (m, q, u) => { const b = window.hpUrl(dir, u); return b ? `url(${q}${b}${q})` : m; });
    const s = '<style>aside.notes{display:none!important}html,body{height:auto!important;overflow:visible!important}</style><script>(' + DECK.shim + ')(' + JSON.stringify(dir) + ',' + JSON.stringify(file) + ');(' + inner + ')(' + JSON.stringify(id) + ')<\/script>';
    return /<head[^>]*>/i.test(h) ? h.replace(/<head[^>]*>/i, m => m + s) : s + h;
  };
  const frames = new Map();
  const go = (id, smooth) => { const f = frames.get(id); if (!f) return; f.scrollIntoView({ behavior: smooth ? 'smooth' : 'auto', block: 'start' }); try { history.replaceState(null, '', '#' + id); } catch { /* mở từ file */ } };
  const play = f => { if (f._ready && f._seen && !f._played) { f._played = true; try { f.contentWindow.postMessage({ deck: 'play' }, '*'); } catch { /* khung đã đóng */ } } };
  const io = new IntersectionObserver(l => l.forEach(e => { if (e.isIntersecting) { e.target._seen = true; play(e.target); } }), { threshold: 0.15 });
  for (const s of DECK.sections) {
    const f = document.createElement('iframe');
    f.title = s.title; f.dataset.sec = s.id; f.allow = 'autoplay; fullscreen'; f.loading = 'eager';
    f.srcdoc = doc(s.file, s.id); frames.set(s.id, f); $('pg').append(f); io.observe(f);
    f.onload = () => setTimeout(() => { f._ready = true; play(f); }, 600);
  }
  let jumped = false;
  addEventListener('message', e => {
    const f = [...frames.values()].find(x => x.contentWindow === e.source); if (!f || !e.data) return;
    if (e.data.deck === 'h' && e.data.h > 0) {
      f.style.height = e.data.h + 'px';
      const want = decodeURIComponent(location.hash.slice(1));
      if (!jumped && want && frames.has(want)) { clearTimeout(go.t); go.t = setTimeout(() => { jumped = true; go(want, false); }, 300); }
    }
    if (e.data.deck === 'ready') { f._ready = true; play(f); }
    if (e.data.deck === 'go') go(e.data.id, true);
  });
  document.title = DECK.title;
}
