/* ---- Khối web (od-*) và kích hoạt → hành động (data-od-on). Nối sau od.js thành một file.
 * Thư viện nạp khi cần, từ thư mục lib/ cạnh od.js (app chép vào bộ khi slide dùng khối).
 * Mô tả thuộc tính từng khối: crates/deck/src/blocks.json.
 */
(function () {
  'use strict';
  var od = window.od;
  if (!od || od._blocks) return;
  od._blocks = true;

  var me = document.currentScript && document.currentScript.src;
  var BASE = me ? new URL('lib/', me).href : '../assets/lib/';
  var LIBS = {
    katex: { css: ['katex/katex.min.css'], js: ['katex/katex.min.js', 'katex/mhchem.min.js'] },
    jsxgraph: { css: ['jsxgraph/jsxgraph.css'], js: ['jsxgraph/jsxgraphcore.js'] },
    three: { css: [], js: ['three/three.min.js'] }
  };
  var loading = {};
  function script(url) {
    return new Promise(function (ok, bad) {
      var s = document.createElement('script');
      s.src = url; s.onload = ok; s.onerror = function () { bad(new Error('không tải được ' + url)); };
      document.head.appendChild(s);
    });
  }
  function css(url) {
    if (document.querySelector('link[data-od-lib="' + url + '"]')) return;
    var l = document.createElement('link');
    l.rel = 'stylesheet'; l.href = url; l.setAttribute('data-od-lib', url);
    document.head.appendChild(l);
  }
  /** Nạp thư viện theo tên (katex | jsxgraph | three), mỗi thư viện một lần. */
  od.lib = function (name) {
    if (loading[name]) return loading[name];
    var L = LIBS[name];
    if (!L) return Promise.reject(new Error('không có thư viện ' + name));
    L.css.forEach(function (c) { css(BASE + c); });
    loading[name] = L.js.reduce(function (p, j) { return p.then(function () { return script(BASE + j); }); }, Promise.resolve());
    return loading[name];
  };

  // ---- sẵn sàng: mọi khối đã vẽ xong → html[data-od-ready], od.whenReady()
  var pending = 0, waiters = [];
  function hold() { pending++; document.documentElement.removeAttribute('data-od-ready'); }
  function release() {
    pending = Math.max(0, pending - 1);
    if (pending === 0) {
      document.documentElement.setAttribute('data-od-ready', '1');
      waiters.splice(0).forEach(function (f) { f(); });
    }
  }
  od.whenReady = function () {
    return new Promise(function (ok) { if (document.documentElement.hasAttribute('data-od-ready')) ok(); else waiters.push(ok); });
  };
  /** Lỗi của khối (công thức sai, hàm sai…): app và AI đọc để sửa. */
  od.errors = [];
  function fail(el, msg) {
    od.errors.push({ block: el.tagName.toLowerCase(), id: el.id || '', error: String(msg) });
    el.classList.add('od-error');
    el.setAttribute('data-od-error', String(msg));
    console.error('[od]', el.tagName.toLowerCase(), msg);
  }

  var st = document.createElement('style');
  st.textContent =
    'od-math,od-graph,od-model3d{display:block;position:relative}' +
    'od-math[inline]{display:inline-block}' +
    'od-graph{width:800px;height:600px}od-model3d{width:640px;height:480px}' +
    'od-graph>.jxgbox{width:100%;height:100%;border:0;border-radius:inherit;background:transparent}' +
    'od-model3d>canvas{display:block;width:100%!important;height:100%!important;outline:none;touch-action:none}' +
    '.od-error{outline:3px dashed #e5484d;outline-offset:4px}' +
    '.od-off{display:none!important}' +
    // [hidden] luôn ẩn, kể cả khối (display:block) hay nút có lớp đặt display riêng
    '[hidden]{display:none!important}';
  (document.head || document.documentElement).appendChild(st);

  function domReady(f) {
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', f, { once: true }); else f();
  }
  function num(v, d) { var x = parseFloat(v); return isFinite(x) ? x : d; }
  function range(v, d) {
    var p = String(v || '').split(',').map(Number);
    return p.length === 2 && isFinite(p[0]) && isFinite(p[1]) && p[0] < p[1] ? p : d;
  }
  var nth = 0;
  function key(el, k) {
    if (!el.id) el.id = el.tagName.toLowerCase() + '-' + (++nth);
    return el.tagName.toLowerCase() + ':' + el.id + ':' + k;
  }
  function cssVar(name, d) {
    var v = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
    return v || d;
  }

  /** Khung chung: vẽ khi trang đã đọc xong, vẽ lại khi đổi thuộc tính (màn Sửa). */
  function define(tag, attrs, draw, drop) {
    if (customElements.get(tag)) return;
    customElements.define(tag, class extends HTMLElement {
      static get observedAttributes() { return attrs; }
      connectedCallback() { var self = this; if (this._on) return; this._on = true; domReady(function () { self._draw(); }); }
      disconnectedCallback() { this._on = false; if (drop) drop(this); }
      attributeChangedCallback() { if (this._drawn) this._draw(); }
      _draw() {
        var self = this;
        if (drop && this._drawn) drop(this);
        this._drawn = true;
        this.classList.remove('od-error');
        this.removeAttribute('data-od-error');
        hold();
        Promise.resolve().then(function () { return draw(self); })
          .catch(function (e) { fail(self, e && e.message || e); })
          .then(release);
      }
    });
  }

  // khối tự định nghĩa (od-games.js và slide muốn thêm khối riêng): od.define(tag, thuộc tính, vẽ, dọn)
  od.define = define;

  // ================================================================ od-math
  // <od-math tex="\frac{a}{b}"></od-math> hoặc <od-math>\ce{2H2 + O2 -> 2H2O}</od-math>; inline = trong dòng
  define('od-math', ['tex', 'inline'], function (el) {
    if (el._src == null) el._src = el.getAttribute('tex') != null ? el.getAttribute('tex') : el.textContent.trim();
    if (el.hasAttribute('tex')) el._src = el.getAttribute('tex');
    return od.lib('katex').then(function () {
      try {
        window.katex.render(el._src, el, { displayMode: !el.hasAttribute('inline'), throwOnError: true, strict: false });
      } catch (e) {
        el.textContent = el._src;
        throw e;
      }
    });
  });

  // ================================================================ od-graph
  // fn="a*x^2-2; sin(x)" x="-5,5" y="-5,5" params="a:-3,3,1" points="A:1,2" grid axis colors="#hex,…"
  var MATH = { sin: 'Math.sin', cos: 'Math.cos', tan: 'Math.tan', asin: 'Math.asin', acos: 'Math.acos', atan: 'Math.atan',
    sqrt: 'Math.sqrt', abs: 'Math.abs', exp: 'Math.exp', ln: 'Math.log', log: 'Math.log10', floor: 'Math.floor',
    ceil: 'Math.ceil', round: 'Math.round', sign: 'Math.sign', min: 'Math.min', max: 'Math.max', pi: 'Math.PI', e: 'Math.E' };
  /** Biểu thức toán → hàm JS. Chỉ cho phép số, phép tính, x, tham số và hàm toán có sẵn. */
  function compile(expr, names) {
    var src = String(expr).replace(/\s+/g, '');
    if (!src) throw new Error('hàm rỗng');
    if (/[^0-9a-zA-Z_.+\-*/^(),]/.test(src)) throw new Error('ký tự lạ trong "' + expr + '"');
    src = src.replace(/(\d)([a-zA-Z(])/g, '$1*$2').replace(/\)([a-zA-Z0-9(])/g, ')*$1');
    var js = src.replace(/[a-zA-Z_][a-zA-Z0-9_]*/g, function (w) {
      if (w === 'x') return 'x';
      if (names.indexOf(w) >= 0) return 'p.' + w + '()';
      if (MATH[w]) return MATH[w];
      throw new Error('không biết "' + w + '" trong "' + expr + '"');
    }).replace(/\^/g, '**');
    var f = new Function('x', 'p', 'return ' + js + ';');
    f(0.5, names.reduce(function (o, n) { o[n] = function () { return 1; }; return o; }, {}));
    return f;
  }
  function parseList(s) {
    return String(s || '').split(';').map(function (t) { return t.trim(); }).filter(Boolean);
  }
  define('od-graph', ['fn', 'x', 'y', 'params', 'points', 'grid', 'axis', 'colors'], function (el) {
    return od.lib('jsxgraph').then(function () {
      var JXG = window.JXG;
      el.textContent = '';
      var box = document.createElement('div');
      box.className = 'jxgbox';
      box.id = (el.id || 'g' + (++nth)) + '-box';
      el.appendChild(box);
      var xr = range(el.getAttribute('x'), [-5, 5]), yr = range(el.getAttribute('y'), xr);
      var b = JXG.JSXGraph.initBoard(box.id, {
        boundingbox: [xr[0], yr[1], xr[1], yr[0]], axis: el.getAttribute('axis') !== 'off', grid: el.getAttribute('grid') !== 'off',
        showCopyright: false, showNavigation: false, pan: { enabled: false }, zoom: { enabled: false }, keepAspectRatio: false
      });
      el._board = b;
      var colors = (el.getAttribute('colors') || '').split(',').map(function (c) { return c.trim(); }).filter(Boolean);
      if (!colors.length) colors = [cssVar('--accent', '#1f6feb'), '#e5484d', '#30a46c', '#f5a524', '#8e4ec6'];
      var p = {}, names = [], dx = (xr[1] - xr[0]), dy = (yr[1] - yr[0]);
      parseList(el.getAttribute('params')).forEach(function (spec, i) {
        var m = /^([a-zA-Z_]\w*)\s*:\s*([-\d.]+)\s*,\s*([-\d.]+)\s*(?:,\s*([-\d.]+))?\s*(?:,\s*([-\d.]+))?$/.exec(spec);
        if (!m) throw new Error('tham số sai: "' + spec + '" (dạng a:min,max,đầu,bước)');
        var lo = +m[2], hi = +m[3], v0 = m[4] != null ? +m[4] : lo, stp = m[5] != null ? +m[5] : 0;
        var y = yr[1] - dy * (0.07 + 0.08 * i);
        var s = b.create('slider', [[xr[0] + dx * 0.05, y], [xr[0] + dx * 0.35, y], [lo, v0, hi]],
          { name: m[1], snapWidth: stp || -1, precision: 2, label: { fontSize: 18 } });
        p[m[1]] = function () { return s.Value(); };
        names.push(m[1]);
        var k = key(el, m[1]), quiet = false, t = 0;
        s.on('drag', function () {
          if (quiet) return;
          var now = Date.now();
          if (now - t > 60) { t = now; od.state.set(k, s.Value()); }
        });
        s.on('up', function () { if (!quiet) od.state.set(k, s.Value()); });
        el._subs = el._subs || [];
        el._subs.push(od.on('state', function (kk, v, other) {
          if (kk !== k || !other || typeof v !== 'number') return;
          quiet = true; s.setValue(v); b.update(); quiet = false;
        }));
        var saved = od.state.get(k);
        if (typeof saved === 'number') s.setValue(saved);
      });
      parseList(el.getAttribute('fn')).forEach(function (expr, i) {
        var f = compile(expr, names);
        b.create('functiongraph', [function (x) { return f(x, p); }], { strokeWidth: 4, strokeColor: colors[i % colors.length], highlight: false });
      });
      parseList(el.getAttribute('points')).forEach(function (spec) {
        var m = /^([^:]+):\s*([-\d.]+)\s*,\s*([-\d.]+)$/.exec(spec);
        if (!m) throw new Error('điểm sai: "' + spec + '" (dạng A:x,y)');
        b.create('point', [+m[2], +m[3]], { name: m[1].trim(), size: 5, label: { fontSize: 20 } });
      });
      b.update();
    });
  }, function (el) {
    (el._subs || []).forEach(function (f) { f(); });
    el._subs = [];
    if (el._board && window.JXG) { window.JXG.JSXGraph.freeBoard(el._board); el._board = null; }
  });

  // ================================================================ od-model3d
  // shape="cube|box|sphere|cone|cylinder|pyramid|prism|tetra|octa|torus" hoặc src="../assets/mo-hinh.glb"
  // color edges wireframe auto-rotate bg="#fff" camera="3,2,4"
  define('od-model3d', ['shape', 'src', 'color', 'edges', 'wireframe', 'auto-rotate', 'bg', 'camera'], function (el) {
    return od.lib('three').then(function () {
      var T = window.THREE;
      el.textContent = '';
      var w = el.clientWidth || 640, h = el.clientHeight || 480;
      var r = new T.WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true });
      r.setPixelRatio(Math.min(2, window.devicePixelRatio || 1));
      r.setSize(w, h, false);
      el.appendChild(r.domElement);
      var sc = new T.Scene();
      var bg = el.getAttribute('bg');
      if (bg) sc.background = new T.Color(bg);
      var cam = new T.PerspectiveCamera(40, w / h, 0.01, 1000);
      var cp = (el.getAttribute('camera') || '3,2.2,4').split(',').map(Number);
      cam.position.set(num(cp[0], 3), num(cp[1], 2.2), num(cp[2], 4));
      sc.add(new T.HemisphereLight(0xffffff, 0x445566, 2.2));
      var dl = new T.DirectionalLight(0xffffff, 1.6); dl.position.set(4, 6, 5); sc.add(dl);
      var ctl = new T.OrbitControls(cam, r.domElement);
      ctl.enableDamping = !od.final; ctl.enablePan = false;
      var spin = el.hasAttribute('auto-rotate') && !od.final;
      ctl.autoRotate = spin;
      el._three = { r: r, ctl: ctl, alive: true };
      var color = el.getAttribute('color') || cssVar('--accent', '#2b6cb0');
      function frame(obj) {
        var box = new T.Box3().setFromObject(obj), size = box.getSize(new T.Vector3()), c = box.getCenter(new T.Vector3());
        obj.position.sub(c);
        var k = 2 / Math.max(size.x, size.y, size.z, 1e-6);
        obj.scale.multiplyScalar(k);
        sc.add(obj);
      }
      var done;
      var src = el.getAttribute('src');
      if (src) {
        done = new Promise(function (ok, bad) {
          new T.GLTFLoader().load(src, function (g) { frame(g.scene); ok(); }, undefined, function () { bad(new Error('không mở được mô hình ' + src)); });
        });
      } else {
        var shape = (el.getAttribute('shape') || 'cube').toLowerCase();
        var G = {
          cube: function () { return new T.BoxGeometry(1.6, 1.6, 1.6); },
          box: function () { return new T.BoxGeometry(2, 1.2, 1.4); },
          sphere: function () { return new T.SphereGeometry(1, 48, 32); },
          cone: function () { return new T.ConeGeometry(1, 2, 48); },
          cylinder: function () { return new T.CylinderGeometry(1, 1, 2, 48); },
          pyramid: function () { var g = new T.ConeGeometry(1.2, 1.8, 4); g.rotateY(Math.PI / 4); return g; },
          prism: function () { return new T.CylinderGeometry(1, 1, 2, 3); },
          tetra: function () { return new T.TetrahedronGeometry(1.3); },
          octa: function () { return new T.OctahedronGeometry(1.3); },
          torus: function () { return new T.TorusGeometry(1, 0.38, 32, 96); }
        }[shape];
        if (!G) throw new Error('không có hình "' + shape + '" (cube box sphere cone cylinder pyramid prism tetra octa torus)');
        var geo = G();
        var flat = ['cube', 'box', 'pyramid', 'prism', 'tetra', 'octa'].indexOf(shape) >= 0;
        var mat = new T.MeshStandardMaterial({ color: color, flatShading: flat, roughness: 0.55, metalness: 0.05,
          wireframe: el.hasAttribute('wireframe'), transparent: true, opacity: el.hasAttribute('wireframe') ? 1 : 0.92 });
        var g = new T.Group();
        g.add(new T.Mesh(geo, mat));
        if (el.getAttribute('edges') !== 'off' && flat) {
          g.add(new T.LineSegments(new T.EdgesGeometry(geo), new T.LineBasicMaterial({ color: 0x0f172a })));
        }
        frame(g);
        done = Promise.resolve();
      }
      // góc nhìn dùng chung giữa hai màn: kéo xoay ở màn này, màn kia xoay theo
      var k = key(el, 'cam'), quiet = false, t = 0;
      function push() {
        if (quiet) return;
        var now = Date.now();
        if (now - t < 80) return;
        t = now;
        var p = cam.position;
        od.state.set(k, [+p.x.toFixed(4), +p.y.toFixed(4), +p.z.toFixed(4)]);
      }
      ctl.addEventListener('start', function () { if (ctl.autoRotate) { ctl.autoRotate = false; spin = false; } });
      ctl.addEventListener('change', function () { if (!spin) push(); });
      ctl.addEventListener('end', function () { t = 0; push(); });
      el._unsub = od.on('state', function (kk, v, other) {
        if (kk !== k || !other || !Array.isArray(v)) return;
        quiet = true; spin = false; ctl.autoRotate = false;
        cam.position.set(v[0], v[1], v[2]); ctl.update(); quiet = false;
      });
      var saved = od.state.get(k);
      if (Array.isArray(saved)) { cam.position.set(saved[0], saved[1], saved[2]); spin = false; ctl.autoRotate = false; }
      new ResizeObserver(function () {
        var W = el.clientWidth, H = el.clientHeight;
        if (!W || !H) return;
        r.setSize(W, H, false); cam.aspect = W / H; cam.updateProjectionMatrix();
      }).observe(el);
      function loop() {
        if (!el._three || !el._three.alive) return;
        quiet = spin; ctl.update(); quiet = false;
        r.render(sc, cam);
        if (!od.final) requestAnimationFrame(loop);
      }
      return done.then(function () { ctl.update(); r.render(sc, cam); requestAnimationFrame(loop); });
    });
  }, function (el) {
    if (el._unsub) { el._unsub(); el._unsub = null; }
    if (el._three) { el._three.alive = false; el._three.ctl.dispose(); el._three.r.dispose(); el._three = null; }
  });

  // ================================================================ kích hoạt → hành động
  // data-od-on="click: show #dap-an, add diem 1; hover: play .sao"
  // Kích hoạt: click dblclick hover enter change. Hành động: show hide toggle SEL · class SEL TÊN · play SEL ·
  // set KHOÁ GIÁ_TRỊ · add KHOÁ SỐ · next · prev · goto N · send TÊN
  // Hiện/ẩn/lớp/chạy lại đều đi qua od.state nên màn người trình bày và màn chiếu luôn giống nhau.
  // Gắn dữ liệu: data-od-text="khoá" (hiện giá trị), data-od-if="khoá" | "!khoá" | "khoá=giá trị" | "khoá>=3",
  // data-od-bind="khoá" (ô nhập ↔ trạng thái).
  function parseRules(s) {
    var out = [];
    String(s || '').split(';').forEach(function (part) {
      var i = part.indexOf(':');
      if (i < 0) return;
      var trig = part.slice(0, i).trim().toLowerCase();
      var acts = part.slice(i + 1).split(',').map(function (a) { return a.trim(); }).filter(Boolean)
        .map(function (a) { var w = a.split(/\s+/); return { op: w[0].toLowerCase(), args: w.slice(1) }; });
      if (trig && acts.length) out.push({ trig: trig, acts: acts });
    });
    return out;
  }
  od.parseRules = parseRules;
  function value(s) {
    if (s == null) return true;
    try { return JSON.parse(s); } catch (e) { return s; }
  }
  function isOn(sel) {
    var el = document.querySelector(sel);
    return !!el && !el.hidden && !el.classList.contains('od-off');
  }
  function run(acts, src) {
    acts.forEach(function (a) {
      var A = a.args, sel = A[0];
      switch (a.op) {
        case 'show': od.state.set('@v ' + sel, true); break;
        case 'hide': od.state.set('@v ' + sel, false); break;
        case 'toggle': od.state.set('@v ' + sel, !isOn(sel)); break;
        case 'class': {
          var k = '@c ' + sel + ' ' + A[1], el = document.querySelector(sel);
          od.state.set(k, !(el && el.classList.contains(A[1])));
          break;
        }
        case 'play': od.state.set('@p ' + sel, (od.state.get('@p ' + sel) || 0) + 1); break;
        case 'set': od.state.set(A[0], value(A.slice(1).join(' ') || null)); break;
        case 'add': od.state.set(A[0], (Number(od.state.get(A[0])) || 0) + num(A[1], 1)); break;
        case 'next': od.next(); break;
        case 'prev': od.prev(); break;
        case 'goto': od.goto(num(A[0], 1)); break;
        case 'send': od.send(A[0] || 'event', { from: src && src.id || null, state: od.state.all() }); break;
        default: console.warn('[od] hành động lạ:', a.op);
      }
    });
  }
  function fire(trig, e) {
    var el = e.target && e.target.closest && e.target.closest('[data-od-on]');
    while (el) {
      parseRules(el.getAttribute('data-od-on')).forEach(function (r) { if (r.trig === trig) run(r.acts, el); });
      el = el.parentElement && el.parentElement.closest('[data-od-on]');
    }
  }
  document.addEventListener('click', function (e) { fire('click', e); });
  document.addEventListener('dblclick', function (e) { fire('dblclick', e); });
  document.addEventListener('change', function (e) { fire('change', e); });
  document.addEventListener('mouseover', function (e) {
    var el = e.target.closest && e.target.closest('[data-od-on]');
    if (el && !(e.relatedTarget && el.contains(e.relatedTarget))) fire('hover', e);
  });
  od.on('enter', function () {
    document.querySelectorAll('[data-od-on]').forEach(function (el) {
      parseRules(el.getAttribute('data-od-on')).forEach(function (r) { if (r.trig === 'enter') run(r.acts, el); });
    });
  });

  function test(expr) {
    var m = /^\s*(!)?\s*([^<>=!]+)(>=|<=|==|=|!=|>|<)?(.*)$/.exec(expr || '');
    if (!m) return false;
    var v = od.state.get(m[2].trim());
    m[4] = m[4].trim();
    if (!m[3]) return m[1] ? !v : !!v;
    var w = value(m[4]);
    switch (m[3]) {
      case '=': case '==': return v == w;   // so lỏng: "3" bằng 3
      case '!=': return v != w;
      case '>': return Number(v) > Number(w);
      case '<': return Number(v) < Number(w);
      case '>=': return Number(v) >= Number(w);
      case '<=': return Number(v) <= Number(w);
    }
    return false;
  }
  od.test = test;
  function apply(k, v) {
    var m;
    if ((m = /^@v (.+)$/.exec(k))) {
      document.querySelectorAll(m[1]).forEach(function (el) { el.hidden = false; el.classList.toggle('od-off', !v); });
    } else if ((m = /^@c (.+) (\S+)$/.exec(k))) {
      document.querySelectorAll(m[1]).forEach(function (el) { el.classList.toggle(m[2], !!v); });
    } else if ((m = /^@p (.+)$/.exec(k))) {
      document.querySelectorAll(m[1]).forEach(function (el) {
        el.style.animation = 'none'; void el.offsetWidth; el.style.animation = '';
        el.classList.remove('od-play'); void el.offsetWidth; el.classList.add('od-play');
      });
    }
    document.querySelectorAll('[data-od-text]').forEach(function (el) {
      if (el.getAttribute('data-od-text') === k) el.textContent = v == null ? '' : v;
    });
    document.querySelectorAll('[data-od-if]').forEach(function (el) {
      el.classList.toggle('od-off', !test(el.getAttribute('data-od-if')));
    });
    document.querySelectorAll('[data-od-bind]').forEach(function (el) {
      if (el.getAttribute('data-od-bind') !== k || document.activeElement === el) return;
      if (el.type === 'checkbox') el.checked = !!v; else if (v != null) el.value = v;
    });
  }
  od.on('state', function (k, v) { apply(k, v); });
  document.addEventListener('input', function (e) {
    var el = e.target;
    var k = el && el.getAttribute && el.getAttribute('data-od-bind');
    if (!k) return;
    od.state.set(k, el.type === 'checkbox' ? el.checked : (el.type === 'range' || el.type === 'number') ? Number(el.value) : el.value);
  });
  domReady(function () {
    // ban đầu: điều kiện data-od-if theo trạng thái rỗng, giá trị khởi đầu từ data-od-init='{"diem":0}'
    var init = document.documentElement.getAttribute('data-od-init') || (document.body && document.body.getAttribute('data-od-init'));
    if (init) {
      try { var o = JSON.parse(init); Object.keys(o).forEach(function (k) { od.state.init(k, o[k]); }); }
      catch (e) { console.error('[od] data-od-init sai JSON', e); }
    }
    document.querySelectorAll('[data-od-if]').forEach(function (el) { el.classList.toggle('od-off', !test(el.getAttribute('data-od-if'))); });
    document.querySelectorAll('[data-od-text]').forEach(function (el) {
      var v = od.state.get(el.getAttribute('data-od-text'));
      if (v !== undefined) el.textContent = v;
    });
    // các khối cũng vẽ ở DOMContentLoaded (đăng ký sau): đợi chúng bắt đầu rồi mới xét "sẵn sàng"
    setTimeout(function () { hold(); release(); }, 0);
    // báo sân khấu: slide đã vẽ xong, chuyển sang được (sân khấu chờ tin này thay vì hiện khung trống)
    od.whenReady().then(function () {
      if (window.parent !== window) try { window.parent.postMessage({ deck: 'drawn', od: 1 }, '*'); } catch (e) { /* khung đã đóng */ }
    });
  });
})();
