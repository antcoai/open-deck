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
        if (c.fontSize !== base.fontSize) st.push('font-size:' + px(c.fontSize) + 'px');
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
  // Lớp vẽ: chuỗi z-index số của các tổ tiên tạo lớp (có định vị, hoặc là con của flex/grid), từ ngoài vào trong.
  const zc = new Map();
  const zOf = (e) => {
    if (!e || e === document.body || e === document.documentElement) return [];
    if (zc.has(e)) return zc.get(e);
    const up = zOf(e.parentElement);
    const c = getComputedStyle(e);
    const p = e.parentElement ? getComputedStyle(e.parentElement).display : '';
    const z = c.zIndex !== 'auto' && (c.position !== 'static' || /flex|grid/.test(p)) ? [...up, +c.zIndex] : up;
    zc.set(e, z);
    return z;
  };
  // Vùng cắt: giao các khung tổ tiên có overflow khác visible (theo toạ độ trang, đơn vị CSS px)
  const cc = new Map();
  const clipOf = (e) => {
    if (!e || e === document.body || e === document.documentElement) return null;
    if (cc.has(e)) return cc.get(e);
    let up = clipOf(e.parentElement);
    const c = getComputedStyle(e);
    if (c.position === 'fixed') up = null;
    let out = up;
    if (c.overflowX !== 'visible' || c.overflowY !== 'visible') {
      const r = e.getBoundingClientRect();
      const me = { l: r.left + scrollX, t: r.top + scrollY, r: r.right + scrollX, b: r.bottom + scrollY };
      out = up ? { l: Math.max(up.l, me.l), t: Math.max(up.t, me.t), r: Math.min(up.r, me.r), b: Math.min(up.b, me.b) } : me;
    }
    cc.set(e, out);
    return out;
  };
  const els = [];
  let snaps = 0;
  const done = new Set();
  const all = document.body ? document.body.querySelectorAll('*') : [];
  // gắn lớp cho các khối vừa thêm từ phần tử trước (vòng lặp có nhiều chỗ `continue` sớm)
  let lastE = null, lastN = 0;
  const tagZ = () => {
    if (!lastE || lastN === els.length) return;
    const z = zOf(lastE);
    const cl = clipOf(lastE.parentElement);
    for (let i = lastN; i < els.length; i++) {
      const q = els[i];
      if (z.length) q.z = z;
      if (cl) {
        // phần bị khung cha cắt mất (đơn vị khung 1920), đổi thành clip-path:inset lúc dựng slide
        const ins = [cl.t * K - q.y, q.x + q.w - cl.r * K, q.y + q.h - cl.b * K, cl.l * K - q.x].map((v) => Math.max(0, Math.round(v)));
        if (ins[0] + ins[2] >= q.h || ins[1] + ins[3] >= q.w) { q.hidden = true; continue; }
        if (ins.some((v) => v > 1)) q.clip = ins;
      }
    }
  };
  for (const e of all) {
    if (els.length > 3000) break;
    tagZ(); lastE = e; lastN = els.length;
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
    // canvas (WebGL, biểu đồ) và video không ảnh bìa: đánh dấu để app chụp riêng thành ảnh
    if ((tag === 'CANVAS' || tag === 'VIDEO') && box.w >= 120 && box.h >= 60 && snaps < 8) {
      e.setAttribute('data-od-snap', snaps);
      els.push({ t: 'snap', ...box, snap: snaps++, radius: rad(c.borderRadius) || undefined, opacity: op });
      continue;
    }
    if (MEDIA.test(tag)) continue;
    // một khối chữ: kiểu chữ lấy từ phần tử `c`, khung lấy từ Range `rg`, `inner` = vùng nội dung của phần tử
    const pushText = (rg, inner, html, text) => {
      const t0 = rg.getBoundingClientRect();
      const size = parseFloat(c.fontSize) * K;
      // số dòng thật: đếm các đầu dòng khác nhau (cách nhau quá nửa dòng) của các mảnh chữ, không chia chiều cao
      // (phần tử nội dòng cao hơn chữ làm chiều cao Range lớn hơn một dòng)
      const lhp = parseFloat(c.lineHeight) || parseFloat(c.fontSize) * 1.2;
      const tops = [...rg.getClientRects()].filter((q) => q.width > 0 && q.height > 0).map((q) => q.top + q.height / 2).sort((a, b) => a - b);
      let lines = tops.length ? 1 : Math.max(1, Math.round(t0.height / lhp));
      for (let i = 1; i < tops.length; i++) if (tops[i] - tops[i - 1] > lhp * 0.6) lines++;
      // Khung theo chữ thật: ảnh float hoặc chữ ngắn làm khối rộng hơn chữ. Rộng = dòng dài nhất + chút dư, không quá
      // khối gốc, nên chữ vẫn xuống dòng đúng như trang (font thay thế hơi rộng hơn cũng không bị đẩy dòng).
      let b = inner;
      if (t0.width > 0 && t0.height > 0) {
        const W = Math.min(Math.max(inner.width, t0.width), t0.width + Math.min(t0.width * 0.06, parseFloat(c.fontSize)) + 2);
        const al = c.textAlign;
        const left = /center/.test(al) ? t0.left + t0.width / 2 - W / 2 : /right|end/.test(al) ? t0.right - W : t0.left;
        // chiều dọc giữ theo hộp nội dung (đầu dòng), không theo vùng nét chữ của Range, kẻo chữ lệch xuống
        b = { left, top: inner.top, width: W, height: inner.height };
      }
      els.push({ t: 'text', ...R(b), html, text, font: c.fontFamily, size: +size.toFixed(1), weight: +c.fontWeight || 400,
        italic: c.fontStyle === 'italic', color: c.color, ls: c.letterSpacing === 'normal' ? undefined : px(c.letterSpacing) + 'px', upper: c.textTransform === 'uppercase' || undefined,
        align: c.textAlign, lh: c.lineHeight === 'normal' ? undefined : +(parseFloat(c.lineHeight) * K).toFixed(1), lines, deco: c.textDecorationLine !== 'none' ? c.textDecorationLine : undefined, opacity: op,
        tw: Math.round(t0.width * K) });
    };
    if (textLeaf(e)) {
      e.querySelectorAll('*').forEach((d) => done.add(d));
      const pl = parseFloat(c.paddingLeft) + bw[3], pr = parseFloat(c.paddingRight) + bw[1], pt = parseFloat(c.paddingTop) + bw[0], pb = parseFloat(c.paddingBottom) + bw[2];
      const rg = document.createRange(); rg.selectNodeContents(e);
      const inner = { left: r.left + pl, top: r.top + pt, width: Math.max(1, r.width - pl - pr), height: Math.max(1, r.height - pt - pb) };
      const html = inl(e, c).replace(/^\s+|\s+$/g, '');
      if (html) pushText(rg, inner, html, (e.innerText || '').trim());
    } else {
      // chữ nằm thẳng trong phần tử có thêm icon/khối con (nút "Products ▾", "Get started ›"): lấy riêng từng đoạn chữ
      for (const n of e.childNodes) {
        const s = n.nodeType === 3 ? n.textContent.replace(/\s+/g, ' ').trim() : '';
        if (!s || PUA.test(s)) continue;
        const rg = document.createRange(); rg.selectNodeContents(n);
        const t0 = rg.getBoundingClientRect();
        if (t0.width < 1 || t0.height < 1) continue;
        // đoạn chữ rời không có hộp riêng: lùi lên nửa khoảng cách dòng để đầu dòng khớp
        const lh = parseFloat(c.lineHeight) || parseFloat(c.fontSize) * 1.2;
        const nl = Math.max(1, Math.round(t0.height / lh));
        const top = t0.top - Math.max(0, (lh * nl - t0.height) / 2);
        pushText(rg, { left: t0.left, top, width: t0.width, height: Math.max(t0.height, lh * nl) }, esc(s), s);
      }
    }
  }
  tagZ();
  for (let i = els.length - 1; i >= 0; i--) if (els[i].hidden) els.splice(i, 1);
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
