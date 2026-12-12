// Chạy trong trang web: đo phần tử theo khung 1920 rộng (toạ độ cả trang) và rút nội dung chính.
// Chuyển từ collect() của mau_web.mjs (skill thiet-ke-slide), thêm: gộp chữ trong một khối (giữ đậm/nghiêng/màu),
// khối màu + viền + đổ bóng, nền chuyển màu, SVG thay currentColor, bỏ ký tự font icon.
window.__odScroll = async () => {
  const step = innerHeight * 0.85, max = 20000;
  for (let y = 0; y < Math.min(document.documentElement.scrollHeight, max); y += step) {
    scrollTo(0, y); await new Promise((r) => setTimeout(r, 120));
  }
  scrollTo(0, 0); await new Promise((r) => setTimeout(r, 600));
  // giấu bảng xin cookie / lớp phủ cố định che trang
  for (const e of document.querySelectorAll('body *')) {
    const c = getComputedStyle(e);
    if ((c.position === 'fixed' || c.position === 'sticky') && /cookie|consent|gdpr|quyền riêng tư|privacy/i.test(e.innerText || '') && (e.innerText || '').length < 2000) e.style.setProperty('display', 'none', 'important');
  }
  if (document.fonts && document.fonts.ready) await Promise.race([document.fonts.ready, new Promise((r) => setTimeout(r, 3000))]);
  return document.documentElement.scrollHeight;
};

window.__odCollect = () => {
  const K = 1920 / innerWidth;
  const PW = document.documentElement.scrollWidth;
  const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  const tr = (c) => !c || c === 'transparent' || /rgba\([^)]*,\s*0\)$/.test(c);
  const px = (v) => Math.round((parseFloat(v) || 0) * K);
  const rad = (v) => (v && v !== '0px') ? v.replace(/([\d.]+)px/g, (_, n) => Math.round(n * K) + 'px') : '';
  const R = (r) => ({ x: Math.round((r.left + scrollX) * K), y: Math.round((r.top + scrollY) * K), w: Math.round(r.width * K), h: Math.round(r.height * K) });
  const PUA = /[-]/;
  const INLINE = new Set(['inline', 'inline-block', 'inline-flex', 'contents']);
  const MEDIA = /^(IMG|SVG|VIDEO|CANVAS|PICTURE|IFRAME|INPUT|SELECT|TEXTAREA|OBJECT|EMBED)$/i;
  const textLeaf = (e) => {
    const t = (e.innerText || '').trim();
    if (!t || PUA.test(t)) return false;
    for (const d of e.querySelectorAll('*')) {
      if (MEDIA.test(d.tagName)) return false;
      const c = getComputedStyle(d);
      if (c.display === 'none') continue;
      if (d.tagName !== 'BR' && !INLINE.has(c.display)) return false;
    }
    return true;
  };
  const inl = (e, base) => {
    let s = '';
    for (const n of e.childNodes) {
      if (n.nodeType === 3) s += esc(n.textContent.replace(/\s+/g, ' '));
      else if (n.nodeType === 1) {
        if (n.tagName === 'BR') { s += '<br>'; continue; }
        const c = getComputedStyle(n);
        if (c.display === 'none' || c.visibility === 'hidden') continue;
        const st = [];
        if (c.fontWeight !== base.fontWeight) st.push('font-weight:' + c.fontWeight);
        if (c.fontStyle !== base.fontStyle) st.push('font-style:' + c.fontStyle);
        if (c.color !== base.color) st.push('color:' + c.color);
        if (!tr(c.backgroundColor)) st.push('background:' + c.backgroundColor);
        if (c.textDecorationLine !== 'none' && c.textDecorationLine !== base.textDecorationLine) st.push('text-decoration:' + c.textDecorationLine);
        const inner = inl(n, c);
        if (!inner.trim()) { s += inner; continue; }
        s += st.length ? `<span style="${st.join(';')}">${inner}</span>` : inner;
      }
    }
    return s;
  };
  const els = [];
  const done = new Set();
  const all = document.body ? document.body.querySelectorAll('*') : [];
  for (const e of all) {
    if (els.length > 3000) break;
    if (done.has(e)) continue;
    const c = getComputedStyle(e);
    if (c.display === 'none' || c.visibility === 'hidden' || +c.opacity < 0.03) { e.querySelectorAll('*').forEach((d) => done.add(d)); continue; }
    const r = e.getBoundingClientRect();
    if (r.width < 1 || r.height < 1) continue;
    if (r.right + scrollX < 0 || r.left + scrollX > PW) continue;
    const box = R(r);
    const tag = e.tagName.toUpperCase();
    const op = +c.opacity < 1 ? +c.opacity : undefined;
    // khối màu, nền chuyển màu, viền, đổ bóng
    const bgi = c.backgroundImage && c.backgroundImage !== 'none' ? c.backgroundImage : '';
    const grad = /gradient\(/.test(bgi) && !/url\(/.test(bgi) ? bgi : '';
    const bw = [c.borderTopWidth, c.borderRightWidth, c.borderBottomWidth, c.borderLeftWidth].map(parseFloat);
    const uniform = bw.every((v) => v === bw[0]) && bw[0] > 0 && !tr(c.borderTopColor) && c.borderTopStyle !== 'none';
    const fill = tr(c.backgroundColor) ? '' : c.backgroundColor;
    if ((fill || grad || uniform || (c.boxShadow !== 'none' && fill)) && box.w > 6 && box.h > 2) {
      els.push({ t: 'shape', ...box, fill: fill || undefined, grad: grad || undefined, radius: rad(c.borderRadius) || undefined, opacity: op,
        border: uniform ? `${Math.max(1, px(bw[0]))}px ${c.borderTopStyle} ${c.borderTopColor}` : undefined,
        shadow: c.boxShadow !== 'none' ? c.boxShadow : undefined });
    } else if (!uniform && bw[2] > 0 && !tr(c.borderBottomColor) && box.w > 40 && c.borderBottomStyle !== 'none') {
      els.push({ t: 'shape', x: box.x, y: box.y + box.h - Math.max(1, px(bw[2])), w: box.w, h: Math.max(1, px(bw[2])), fill: c.borderBottomColor });
    }
    if (/url\(/.test(bgi) && box.w > 16 && box.h > 16) {
      const u = bgi.match(/url\("?([^")]+)"?\)/)[1];
      els.push({ t: 'img', ...box, url: new URL(u, location.href).href, fit: /contain/.test(c.backgroundSize) ? 'contain' : 'cover', pos: c.backgroundPosition, radius: rad(c.borderRadius) || undefined, opacity: op });
    }
    if (tag === 'IMG') {
      const u = e.currentSrc || e.src;
      if (u && box.w > 4 && box.h > 4) els.push({ t: 'img', ...box, url: u, alt: e.alt || '', fit: c.objectFit, pos: c.objectPosition, radius: rad(c.borderRadius) || undefined, opacity: op });
      continue;
    }
    if (tag === 'SVG') {
      if (box.w > 6 && box.h > 6) {
        const s = e.cloneNode(true);
        s.setAttribute('xmlns', 'http://www.w3.org/2000/svg');
        s.setAttribute('width', r.width); s.setAttribute('height', r.height);
        s.querySelectorAll('script,foreignObject').forEach((x) => x.remove());
        let out = s.outerHTML.replace(/currentColor/g, c.color);
        if (!s.getAttribute('fill') && !/fill=/.test(out)) out = out.replace('<svg', `<svg fill="${c.fill && c.fill !== 'none' ? c.fill : c.color}"`);
        if (out.length < 300000) els.push({ t: 'svg', ...box, svg: out, opacity: op });
      }
      e.querySelectorAll('*').forEach((d) => done.add(d));
      continue;
    }
    if (tag === 'VIDEO' && e.poster) { els.push({ t: 'img', ...box, url: e.poster, fit: 'cover' }); continue; }
    if (MEDIA.test(tag)) continue;
    if (textLeaf(e)) {
      e.querySelectorAll('*').forEach((d) => done.add(d));
      const pl = parseFloat(c.paddingLeft) + bw[3], pr = parseFloat(c.paddingRight) + bw[1], pt = parseFloat(c.paddingTop) + bw[0], pb = parseFloat(c.paddingBottom) + bw[2];
      // khung chữ thật (Range) để bắt đúng chiều rộng chữ, không phải cả khối
      const rg = document.createRange(); rg.selectNodeContents(e);
      const tr0 = rg.getBoundingClientRect();
      const inner = { left: r.left + pl, top: r.top + pt, width: Math.max(1, r.width - pl - pr), height: Math.max(1, r.height - pt - pb) };
      const size = parseFloat(c.fontSize) * K;
      const lines = Math.max(1, Math.round(tr0.height / (parseFloat(c.lineHeight) || parseFloat(c.fontSize) * 1.2)));
      const html = inl(e, c).replace(/^\s+|\s+$/g, '');
      if (!html) continue;
      els.push({ t: 'text', ...R(inner), html, text: (e.innerText || '').trim(), font: c.fontFamily, size: +size.toFixed(1), weight: +c.fontWeight || 400,
        italic: c.fontStyle === 'italic', color: c.color, ls: c.letterSpacing === 'normal' ? undefined : px(c.letterSpacing) + 'px', upper: c.textTransform === 'uppercase' || undefined,
        align: c.textAlign, lh: c.lineHeight === 'normal' ? undefined : +(parseFloat(c.lineHeight) * K).toFixed(1), lines, deco: c.textDecorationLine !== 'none' ? c.textDecorationLine : undefined, opacity: op,
        tw: Math.round(tr0.width * K) });
    }
  }
  const bodyBg = [document.body, document.documentElement].map((e) => e && getComputedStyle(e).backgroundColor).find((x) => !tr(x)) || 'rgb(255, 255, 255)';
  return { k: K, width: innerWidth, height: document.documentElement.scrollHeight, bg: bodyBg, els, title: document.title };
};

window.__odContent = () => {
  const meta = (n) => (document.querySelector(`meta[property="${n}"],meta[name="${n}"]`) || {}).content || '';
  const pick = document.querySelector('article') || document.querySelector('main,[role=main]') || document.body;
  const skip = (e) => e !== pick && e.closest('nav,footer,aside,form,[role=navigation],[aria-hidden=true]') && !pick.closest('nav,footer,aside');
  const vis = (e) => { const r = e.getBoundingClientRect(); const c = getComputedStyle(e); return r.width > 0 && r.height > 0 && c.visibility !== 'hidden' && c.display !== 'none'; };
  const out = []; const imgs = []; const seenImg = new Set();
  const txt = (e) => (e.innerText || '').replace(/\s+\n/g, '\n').replace(/[ \t]+/g, ' ').trim();
  for (const e of pick.querySelectorAll('h1,h2,h3,h4,p,li,blockquote,img,figcaption,table,pre,dt,dd')) {
    if (skip(e) || !vis(e)) continue;
    const t = e.tagName;
    if (t === 'IMG') {
      const u = e.currentSrc || e.src;
      if (u && e.naturalWidth >= 200 && e.naturalHeight >= 120 && !seenImg.has(u)) { seenImg.add(u); imgs.push({ url: u, w: e.naturalWidth, h: e.naturalHeight, alt: e.alt || '' }); out.push(`![${e.alt || ''}](img:${imgs.length})`); }
      continue;
    }
    if (t !== 'TABLE' && e.closest('table')) continue;
    if ((t === 'P' || t === 'LI') && e.parentElement && e.parentElement.closest('li,blockquote')) continue;
    if (t === 'TABLE') {
      const rows = [...e.rows].slice(0, 30).map((r) => '| ' + [...r.cells].map((c) => txt(c).replace(/\|/g, '/').replace(/\n/g, ' ')).join(' | ') + ' |');
      if (rows.length) { out.push(rows[0], '|' + ' --- |'.repeat(e.rows[0].cells.length), ...rows.slice(1)); }
      continue;
    }
    const s = txt(e); if (!s) continue;
    if (/^H\d$/.test(t)) out.push('\n' + '#'.repeat(+t[1]) + ' ' + s);
    else if (t === 'LI') out.push('- ' + s.split('\n')[0]);
    else if (t === 'BLOCKQUOTE') out.push('> ' + s.replace(/\n/g, '\n> '));
    else if (t === 'PRE') out.push('```\n' + s.slice(0, 2000) + '\n```');
    else out.push(s);
  }
  let md = out.join('\n\n').replace(/\n{3,}/g, '\n\n').trim();
  if (md.length > 40000) md = md.slice(0, 40000) + '\n\n(… cắt bớt)';
  const og = meta('og:image');
  if (og && !seenImg.has(og)) imgs.push({ url: new URL(og, location.href).href, w: 0, h: 0, alt: 'og:image' });
  return { title: meta('og:title') || document.title, description: meta('description') || meta('og:description'), site: meta('og:site_name') || location.hostname, lang: document.documentElement.lang || '', md, images: imgs.slice(0, 24) };
};
