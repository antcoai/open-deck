// Chép nguyên văn từ src/export/html.js (bản Electron): trình chiếu trong file HTML xuất ra.
function player(DECK) {
  const $ = id => document.getElementById(id), blobs = new Map(), [W, H] = DECK.size;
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
  const doc = file => {
    let h = new TextDecoder().decode(bytes(script(DECK.files[file][0]))); const dir = dirOf(file);
    h = h.replace(/(<(?!a\b)[a-z][^>]*?\s)(src|href|poster)\s*=\s*(["'])([^"']+)\3/gi, (m, a, k, q, u) => { const b = window.hpUrl(dir, u); return b ? `${a}${k}=${q}${b}${q}` : m; })
      .replace(/url\(\s*(['"]?)([^'")]+)\1\s*\)/g, (m, q, u) => { const b = window.hpUrl(dir, u); return b ? `url(${q}${b}${q})` : m; });
    const s = '<style>aside.notes{display:none!important}</style><script>(' + DECK.shim + ')(' + JSON.stringify(dir) + ',' + JSON.stringify(file) + ')<\/script>';
    return /<head[^>]*>/i.test(h) ? h.replace(/<head[^>]*>/i, m => m + s) : s + h;
  };
  const MOVES = {
    'fade-black': [[{ opacity: 0, filter: 'brightness(0)' }, { opacity: 1, filter: 'brightness(1)' }], [{ filter: 'brightness(1)', opacity: 1 }, { filter: 'brightness(0)', opacity: 0 }]],
    'slide': [[{ transform: 'translateX(100%)' }, { transform: 'none' }], [{ transform: 'none' }, { transform: 'translateX(-30%)', opacity: 0 }]],
    'slide-right': [[{ transform: 'translateX(-100%)' }, { transform: 'none' }], [{ transform: 'none' }, { transform: 'translateX(30%)', opacity: 0 }]],
    'slide-up': [[{ transform: 'translateY(100%)' }, { transform: 'none' }], [{ transform: 'none' }, { transform: 'translateY(-25%)', opacity: 0 }]],
    'slide-down': [[{ transform: 'translateY(-100%)' }, { transform: 'none' }], [{ transform: 'none' }, { transform: 'translateY(25%)', opacity: 0 }]],
    'push': [[{ transform: 'translateY(100%)' }, { transform: 'none' }], [{ transform: 'none' }, { transform: 'translateY(-40%) scale(.94)', opacity: .4 }]],
    'push-left': [[{ transform: 'translateX(100%)' }, { transform: 'none' }], [{ transform: 'none' }, { transform: 'translateX(-100%)' }]],
    'cover': [[{ transform: 'translateX(100%)' }, { transform: 'none' }], [{ transform: 'none', filter: 'brightness(1)' }, { transform: 'scale(.94)', filter: 'brightness(.72)' }]],
    'zoom': [[{ transform: 'scale(1.12)', opacity: 0 }, { transform: 'none', opacity: 1 }], [{ opacity: 1 }, { opacity: 0 }]],
    'zoom-in': [[{ transform: 'scale(.82)', opacity: 0 }, { transform: 'none', opacity: 1 }], [{ transform: 'none', opacity: 1 }, { transform: 'scale(1.14)', opacity: 0 }]],
    'blur': [[{ filter: 'blur(22px)', transform: 'scale(1.03)', opacity: 0 }, { filter: 'blur(0px)', transform: 'none', opacity: 1 }], [{ filter: 'blur(0px)', opacity: 1 }, { filter: 'blur(14px)', opacity: 0 }]],
    'wipe': [[{ clipPath: 'polygon(0 0,0 0,-25% 100%,-25% 100%)' }, { clipPath: 'polygon(0 0,125% 0,100% 100%,-25% 100%)' }], [{ transform: 'none' }, { transform: 'scale(1.06)' }]],
    'wipe-right': [[{ clipPath: 'inset(0 100% 0 0)' }, { clipPath: 'inset(0 0 0 0)' }], [{ transform: 'none', opacity: 1 }, { transform: 'scale(1.03)', opacity: .85 }]],
    'wipe-up': [[{ clipPath: 'inset(100% 0 0 0)' }, { clipPath: 'inset(0 0 0 0)' }], [{ transform: 'none', opacity: 1 }, { transform: 'translateY(-4%)', opacity: .85 }]],
    'iris': [[{ clipPath: 'circle(0% at 50% 50%)' }, { clipPath: 'circle(75% at 50% 50%)' }], [{ transform: 'none' }, { transform: 'scale(.96)' }]],
    'curtain': [[{ clipPath: 'inset(0 50% 0 50%)' }, { clipPath: 'inset(0 0 0 0)' }], [{ transform: 'none', opacity: 1 }, { transform: 'scale(.97)', opacity: .7 }]],
    'flip-x': [[{ transform: 'perspective(1600px) rotateY(75deg) scale(.92)', opacity: 0 }, { transform: 'perspective(1600px) rotateY(0deg) scale(1)', opacity: 1 }], [{ transform: 'perspective(1600px) rotateY(0deg)', opacity: 1 }, { transform: 'perspective(1600px) rotateY(-65deg) scale(.92)', opacity: 0 }]],
    'cube': [[{ transform: 'perspective(1800px) translateX(48%) rotateY(55deg) scale(.9)', opacity: .2 }, { transform: 'perspective(1800px) translateX(0) rotateY(0deg) scale(1)', opacity: 1 }], [{ transform: 'perspective(1800px) translateX(0) rotateY(0deg) scale(1)', opacity: 1 }, { transform: 'perspective(1800px) translateX(-48%) rotateY(-55deg) scale(.9)', opacity: 0 }]],
  };
  let cur = -1, frame = null, gen = 0;
  const fit = () => { const s = Math.min(innerWidth / W, innerHeight / H); $('st').style.transform = `translate(${(innerWidth - W * s) / 2}px,${(innerHeight - H * s) / 2}px) scale(${s})`; };
  const show = (n, push = true) => {
    n = Math.max(0, Math.min(DECK.slides.length - 1, n)); if (n === cur) return; cur = n; const g = ++gen;
    const sl = DECK.slides[n];
    $('no').textContent = (n + 1) + ' / ' + DECK.slides.length; document.title = sl.title + ' — ' + DECK.title;
    if (push) { try { history.replaceState(null, '', '#' + (n + 1)); } catch { /* vài trình duyệt chặn khi mở từ file */ } }
    [...$('st').children].forEach(f => { if (f !== frame) f.remove(); });
    const f = document.createElement('iframe'), old = frame; let done = false; f.allow = 'autoplay; fullscreen'; f.title = sl.title;
    const ready = () => {
      if (done || g !== gen) return; done = true; frame = f;
      const tr = sl.transition || '';
      const mv = MOVES[tr];
      const ms = tr === 'none' ? 0 : Math.round(((sl.transitionDuration > 0 ? Math.min(sl.transitionDuration, 5) : (mv ? 0.7 : 0.35))) * 1000);
      if (old && tr === 'none') {
        f.style.transition = 'none'; old.style.transition = 'none'; f.classList.add('on'); old.remove();
      } else if (old && mv && f.animate) {
        f.style.transition = 'none'; old.style.transition = 'none'; f.classList.add('on'); f.style.opacity = '1'; old.style.opacity = '1'; old.style.zIndex = '0'; f.style.zIndex = '1';
        const o1 = { duration: ms, easing: 'cubic-bezier(.2,.7,.2,1)' };
        const o2 = { duration: ms, easing: 'cubic-bezier(.2,.7,.2,1)', fill: 'forwards' };
        f.animate(mv[0], o1);
        old.animate(mv[1], o2);
        setTimeout(() => { old.remove(); f.style.zIndex = ''; }, ms + 40);
      } else {
        if (ms > 0) f.style.transition = `opacity ${ms}ms ease`;
        f.classList.add('on');
        if (old) setTimeout(() => old.remove(), Math.max(ms, 450) + 40);
      }
      try { f.contentWindow.postMessage({ deck: 'play' }, '*'); } catch { /* khung đã đóng */ }
      f.contentWindow.focus();
    };
    f._ready = ready; f.onload = () => setTimeout(ready, 600); f.srcdoc = doc(sl.file); $('st').append(f);
  };
  window.hpKey = e => {
    if (e.metaKey || e.ctrlKey || e.altKey || /^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName)) return false;
    const k = e.key;
    if (['ArrowRight', 'ArrowDown', 'PageDown', ' ', 'Enter'].includes(k)) show(cur + 1); else if (['ArrowLeft', 'ArrowUp', 'PageUp', 'Backspace'].includes(k)) show(cur - 1);
    else if (k === 'Home') show(0); else if (k === 'End') show(1e9); else if (k === 'f' || k === 'F') full(); else return false;
    return true;
  };
  const full = () => (document.fullscreenElement ? document.exitFullscreen() : document.documentElement.requestFullscreen().catch(() => {}));
  addEventListener('keydown', e => { if (window.hpKey(e)) e.preventDefault(); });
  addEventListener('message', e => { const f = [...$('st').children].find(x => x.contentWindow === e.source); if (!f || !e.data) return; if (e.data.deck === 'ready') f._ready(); if (e.data.deck === 'nav') show(cur + (e.data.delta > 0 ? 1 : -1)); });
  addEventListener('resize', fit); addEventListener('hashchange', () => show((parseInt(location.hash.slice(1), 10) || 1) - 1, false));
  let tx = null; addEventListener('touchstart', e => { tx = e.touches[0].clientX; }, { passive: true }); addEventListener('touchend', e => { const d = tx == null ? 0 : e.changedTouches[0].clientX - tx; if (Math.abs(d) > 50) show(cur + (d < 0 ? 1 : -1)); tx = null; });
  $('pv').onclick = () => show(cur - 1); $('nx').onclick = () => show(cur + 1); $('fs').onclick = full;
  fit(); show((parseInt(location.hash.slice(1), 10) || 1) - 1, false);
}
