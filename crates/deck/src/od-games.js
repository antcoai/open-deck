/* Khối game <od-game type="..."> (gộp sau od-blocks.js trong od.js).
 * Slide game chỉ cần HTML + dữ liệu JSON, không viết <script> code:
 *   <script type="application/json" data-od-data id="du-lieu">{...}</script>
 *   <od-game type="ghep-cap" data="#du-lieu"></od-game>
 * Có od-game thì slide tự là kiểu "full". Quy tắc chung của mọi game:
 *   chỉ màn chính (od.main) chạy luật chơi; trạng thái phát qua od.state để màn người trình bày vẽ theo;
 *   rời slide thì dừng; od.final (xuất PDF/PPTX) thì vẽ khung tĩnh; hết ván gửi od.send('ket-qua', …).
 * Thêm game: od.game('ten', function (el, D, g) { … return { view(s) {…}, stop() {…} } }) */
(function () {
  'use strict';
  var od = window.od;
  if (!od || !od.define || od.game) return;
  var W = 1920, H = 1080, games = {};
  od.game = function (name, make) { games[name] = make; };

  var css = document.createElement('style');
  css.textContent =
    'od-game{display:block;position:absolute;inset:0;overflow:hidden;font-family:inherit;color:#0f172a;user-select:none}' +
    'od-game canvas{position:absolute;inset:0;width:100%;height:100%;display:block}' +
    '.odg-hud{position:absolute;left:70px;right:70px;top:40px;display:flex;justify-content:space-between;align-items:center;font-size:40px;font-weight:800;pointer-events:none}' +
    '.odg-q{font-size:54px;padding:10px 36px;border-radius:22px;background:#fff;box-shadow:0 8px 28px rgba(15,23,42,.12)}' +
    '.odg-panel{position:absolute;left:50%;top:50%;transform:translate(-50%,-50%);width:960px;padding:56px;border-radius:32px;background:#fff;text-align:center;box-shadow:0 20px 60px rgba(15,23,42,.18);z-index:2}' +
    '.odg-panel h2{font-size:68px;margin:0 0 14px;line-height:1.1}' +
    '.odg-panel p{font-size:30px;color:#475569;margin:0 0 30px}' +
    '.odg-panel button{font:inherit;font-size:36px;font-weight:800;padding:20px 60px;border:0;border-radius:999px;background:var(--odg-accent,#1f6feb);color:#fff;cursor:pointer}' +
    '.odg-big{font-size:150px;font-weight:900;color:var(--odg-accent,#1f6feb);line-height:1}';
  (document.head || document.documentElement).appendChild(css);

  // ---- phần dùng chung
  function readData(el) {
    var sel = el.getAttribute('data'), node = sel ? document.querySelector(sel) : el.querySelector('script[type="application/json"]');
    if (!node) throw new Error('không thấy dữ liệu game (data="#id" trỏ tới <script type="application/json">)');
    return JSON.parse(node.textContent);
  }
  function panel(el) {
    var p = document.createElement('div');
    p.className = 'odg-panel';
    p.innerHTML = '<h2></h2><p></p><button type="button"></button>';
    el.appendChild(p);
    return {
      el: p,
      show: function (title, text, btn) {
        p.classList.remove('od-off');
        p.querySelector('h2').textContent = title;
        p.querySelector('p').textContent = text;
        p.querySelector('button').textContent = btn;
      },
      hide: function () { p.classList.add('od-off'); },
      onClick: function (f) { p.querySelector('button').addEventListener('click', f); }
    };
  }
  // toạ độ chuột trong khung 1920×1080 của game (đúng cả khi slide bị thu nhỏ)
  function local(el, e) {
    var r = el.getBoundingClientRect();
    return { x: (e.clientX - r.left) * W / r.width, y: (e.clientY - r.top) * H / r.height };
  }

  od.define('od-game', ['type', 'data'], function (el) {
    var type = el.getAttribute('type'), make = games[type];
    if (!make) throw new Error('không có game "' + type + '" (có: ' + Object.keys(games).join(', ') + ')');
    var D = readData(el);
    el.textContent = '';
    var key = 'od-game:' + (el.id || type), offs = [], raf = 0, pubT = 0;
    // g: công cụ cho từng game
    var g = {
      W: W, H: H, D: D,
      panel: function () { return panel(el); },
      local: function (e) { return local(el, e); },
      canvas: function () {
        var c = document.createElement('canvas'); c.width = W; c.height = H; el.appendChild(c); return c;
      },
      // phát trạng thái cho màn kia (gấp: ngay; không gấp: ~4 lần/giây)
      publish: function (s, urgent) {
        var t = performance.now();
        if (!urgent && t - pubT < 250) return;
        pubT = t;
        od.state.set(key, JSON.parse(JSON.stringify(s)));
      },
      saved: function () { return od.state.get(key); },
      loop: function (f) {
        var last = performance.now();
        cancelAnimationFrame(raf);
        (function tick(t) {
          var dt = Math.max(0, Math.min(0.05, (t - last) / 1000)); last = t;
          if (f(dt, t) !== false) raf = requestAnimationFrame(tick);
        })(last);
      },
      stopLoop: function () { cancelAnimationFrame(raf); raf = 0; },
      listen: function (target, ev, f, opt) { target.addEventListener(ev, f, opt); offs.push(function () { target.removeEventListener(ev, f, opt); }); },
      result: function (data) { od.send('ket-qua', Object.assign({ game: type }, data)); }
    };
    var inst = make(el, D, g) || {};
    offs.push(od.on('state', function (k, v, other) { if (k === key && other && v && inst.view) inst.view(v); }));
    offs.push(od.on('leave', function () { g.stopLoop(); if (inst.leave) inst.leave(); }));
    offs.push(od.on('enter', function () { if (inst.enter) inst.enter(); }));
    el._odgStop = function () { g.stopLoop(); offs.forEach(function (f) { f(); }); offs = []; if (inst.stop) inst.stop(); };
  }, function (el) { if (el._odgStop) el._odgStop(); });

  // ================================================================ hứng đáp án (bàn phím ← → hoặc chuột)
  // D: { tieuDe, thoiGian, cauHoi: [{ hoi, dung, sai: [] }] }
  od.game('hung-dap-an', function (el, D, g) {
    var BW = 260, BY = 960, cv = g.canvas(), cx = cv.getContext('2d');
    var hud = document.createElement('div');
    hud.className = 'odg-hud';
    hud.innerHTML = '<span>⭐ <b class="d">0</b></span><span class="odg-q"></span><span>⏱ <b class="c">0</b></span>';
    el.appendChild(hud);
    var P = g.panel();
    var s = { pha: 'cho', diem: 0, cau: 0, con: D.thoiGian, bx: W / 2, items: [] };
    var keys = {}, spawnIn = 0, flash = 0, endAt = 0;
    function view() {
      hud.querySelector('.d').textContent = s.diem;
      hud.querySelector('.c').textContent = Math.ceil(s.con);
      hud.querySelector('.odg-q').textContent = s.pha === 'choi' ? D.cauHoi[s.cau % D.cauHoi.length].hoi : D.tieuDe;
      if (s.pha === 'choi') P.hide();
      else if (s.pha === 'het') P.show('Điểm: ' + s.diem, 'PageDown để sang slide tiếp', 'Chơi lại');
      else P.show(D.tieuDe, 'Dùng ← → hoặc chuột để di chuyển giỏ, hứng đáp án đúng. Space để bắt đầu.', 'Bắt đầu');
      draw();
    }
    function draw() {
      cx.clearRect(0, 0, W, H);
      if (flash > 0) { cx.fillStyle = 'rgba(48,164,108,' + flash * 0.5 + ')'; cx.fillRect(0, 0, W, H); }
      s.items.forEach(function (it) {
        cx.beginPath(); cx.arc(it.x, it.y, 56, 0, Math.PI * 2);
        cx.fillStyle = '#fff'; cx.fill(); cx.lineWidth = 6; cx.strokeStyle = '#1f6feb'; cx.stroke();
        cx.fillStyle = '#0f172a'; cx.font = '800 44px sans-serif'; cx.textAlign = 'center'; cx.textBaseline = 'middle';
        cx.fillText(it.v, it.x, it.y + 2);
      });
      cx.fillStyle = '#f5a524'; cx.beginPath();
      if (cx.roundRect) cx.roundRect(s.bx - BW / 2, BY, BW, 60, 18); else cx.rect(s.bx - BW / 2, BY, BW, 60);
      cx.fill();
      cx.fillStyle = '#b45309'; cx.fillRect(s.bx - BW / 2 + 20, BY + 8, BW - 40, 8);
    }
    function start() {
      if (!od.main) return;
      s = { pha: 'choi', diem: 0, cau: 0, con: D.thoiGian, bx: W / 2, items: [] };
      spawnIn = 0; endAt = performance.now() + D.thoiGian * 1000;
      g.publish(s, true); view();
      g.loop(tick);
    }
    function tick(dt, t) {
      s.con = Math.max(0, (endAt - t) / 1000);          // giờ thật: máy chậm vẫn đúng thời gian
      if (s.con <= 0) { s.pha = 'het'; s.items = []; g.publish(s, true); view(); g.result({ diem: s.diem, soCau: D.cauHoi.length }); return false; }
      var dir = (keys.ArrowRight || keys.d ? 1 : 0) - (keys.ArrowLeft || keys.a ? 1 : 0);
      s.bx = Math.max(BW / 2, Math.min(W - BW / 2, s.bx + dir * 900 * dt));
      if ((spawnIn -= dt) <= 0) {
        spawnIn = 0.7;
        var q = D.cauHoi[s.cau % D.cauHoi.length], pool = [q.dung].concat(q.sai);
        var v = Math.random() < 0.35 ? q.dung : pool[Math.floor(Math.random() * pool.length)];
        s.items.push({ x: 120 + Math.random() * (W - 240), y: -60, v: v, ok: v === q.dung, sp: 220 + Math.random() * 160 + s.cau * 20 });
      }
      s.items.forEach(function (it) { it.y += it.sp * dt; });
      s.items = s.items.filter(function (it) {
        if (it.y > BY - 30 && it.y < BY + 30 && Math.abs(it.x - s.bx) < BW / 2) {
          if (it.ok) { s.diem++; s.cau++; flash = 0.4; } else s.diem = Math.max(0, s.diem - 1);
          g.publish(s, true);
          return false;
        }
        return it.y < H + 80;
      });
      flash = Math.max(0, flash - dt);
      view(); g.publish(s);
    }
    g.listen(window, 'keydown', function (e) { keys[e.key] = true; if (e.key === ' ' && s.pha !== 'choi') { e.preventDefault(); start(); } });
    g.listen(window, 'keyup', function (e) { keys[e.key] = false; });
    g.listen(el, 'pointermove', function (e) { if (s.pha === 'choi' && od.main) s.bx = g.local(e).x; });
    P.onClick(start);
    if (od.final) s.items = [{ x: 600, y: 420, v: D.cauHoi[0].dung }, { x: 1300, y: 600, v: D.cauHoi[0].sai[0] }];
    view();
    return {
      view: function (v) { s = v; view(); },
      leave: function () { if (s.pha === 'choi' && od.main) { s.pha = 'cho'; s.items = []; g.publish(s, true); view(); } },
      enter: function () { var v = g.saved(); if (v) s = v; view(); }
    };
  });

  // ================================================================ lật thẻ ghép cặp (chuột)
  // D: { tieuDe, cap: [["mặt A", "mặt B"], …] } — tối đa 9 cặp; chuỗi có dấu \ được vẽ bằng công thức
  od.game('ghep-cap', function (el, D, g) {
    var N = Math.min(D.cap.length, 9), cols = N * 2 <= 12 ? 4 : 6;
    var st = document.createElement('style');
    st.textContent =
      '.odg-gc-hud{position:absolute;left:80px;right:80px;top:44px;display:flex;justify-content:space-between;align-items:center;font-size:36px;font-weight:800}' +
      '.odg-gc-hud h1{margin:0;font-size:52px}' +
      '.odg-ban{position:absolute;left:160px;right:160px;top:170px;bottom:70px;display:grid;gap:26px}' +
      '.odg-the{perspective:1200px;cursor:pointer}' +
      '.odg-the .in{position:relative;width:100%;height:100%;transition:transform .45s cubic-bezier(.2,.75,.2,1);transform-style:preserve-3d}' +
      '.odg-the.mo .in,.odg-the.xong .in{transform:rotateY(180deg)}' +
      '.odg-the .mat{position:absolute;inset:0;border-radius:22px;display:grid;place-items:center;backface-visibility:hidden;-webkit-backface-visibility:hidden;font-size:38px;font-weight:700;text-align:center;padding:12px}' +
      '.odg-the .sau{background:linear-gradient(135deg,#18705f,#2fbf9b);color:rgba(255,255,255,.85);font-size:64px}' +
      '.odg-the .truoc{background:#fff;transform:rotateY(180deg);box-shadow:0 8px 24px rgba(15,23,42,.1)}' +
      '.odg-the .truoc od-math{font-size:46px}' +
      '.odg-the.xong .truoc{background:#e3f6ee;color:#0a7d4f;outline:4px solid #2fbf9b}';
    el.appendChild(st);
    el.style.setProperty('--odg-accent', '#18705f');
    var hud = document.createElement('div');
    hud.className = 'odg-gc-hud';
    hud.innerHTML = '<h1></h1><span>Lượt: <b class="l">0</b> · Đã ghép: <b class="x">0</b>/' + N + '</span>';
    hud.querySelector('h1').textContent = D.tieuDe;
    el.appendChild(hud);
    var ban = document.createElement('div');
    ban.className = 'odg-ban';
    ban.style.gridTemplateColumns = 'repeat(' + cols + ',1fr)';
    ban.style.gridTemplateRows = 'repeat(' + Math.ceil(N * 2 / cols) + ',minmax(0,1fr))';
    el.appendChild(ban);
    var P = g.panel(); P.hide();
    function order() { var a = []; for (var i = 0; i < N * 2; i++) a.push(i); return a; }
    var s = { thuTu: order(), mo: [], xong: [], luot: 0 }, khoa = false, hen = 0, drawn = '';

    function face(k) {
      var txt = String(D.cap[k >> 1][k & 1]);
      if (txt.indexOf('\\') >= 0) { var m = document.createElement('od-math'); m.textContent = txt; return m; }
      return document.createTextNode(txt);
    }
    function view() {
      if (drawn !== s.thuTu.join()) {
        drawn = s.thuTu.join();
        ban.textContent = '';
        s.thuTu.forEach(function (k, o) {
          var t = document.createElement('div');
          t.className = 'odg-the'; t.dataset.o = o;
          t.innerHTML = '<div class="in"><div class="mat sau">?</div><div class="mat truoc"></div></div>';
          t.querySelector('.truoc').appendChild(face(k));
          ban.appendChild(t);
        });
      }
      Array.prototype.forEach.call(ban.children, function (t, o) {
        var k = s.thuTu[o];
        t.classList.toggle('mo', od.final || s.mo.indexOf(o) >= 0);   // xuất PDF: lật hết để in ra thấy nội dung
        t.classList.toggle('xong', s.xong.indexOf(k >> 1) >= 0);
      });
      hud.querySelector('.l').textContent = s.luot;
      hud.querySelector('.x').textContent = s.xong.length;
      if (s.xong.length >= N) P.show('Hoàn thành! 🎉', 'Cả lớp ghép đủ sau ' + s.luot + ' lượt', 'Chơi lại'); else P.hide();
    }
    function pub() { g.publish(s, true); view(); }
    function shuffle() {
      var a = order();
      for (var i = a.length - 1; i > 0; i--) { var j = Math.floor(Math.random() * (i + 1)), x = a[i]; a[i] = a[j]; a[j] = x; }
      return a;
    }
    function reset() { if (!od.main) return; clearTimeout(hen); khoa = false; s = { thuTu: shuffle(), mo: [], xong: [], luot: 0 }; pub(); }
    function flip(o) {
      if (!od.main || khoa) return;
      var k = s.thuTu[o];
      if (s.mo.indexOf(o) >= 0 || s.xong.indexOf(k >> 1) >= 0) return;
      s.mo.push(o);
      if (s.mo.length < 2) return pub();
      s.luot++;
      var a = s.thuTu[s.mo[0]], b = s.thuTu[s.mo[1]];
      if (a >> 1 === b >> 1) {
        s.xong.push(a >> 1); s.mo = []; pub();
        if (s.xong.length === N) g.result({ luot: s.luot, soCap: N });
      } else {
        pub(); khoa = true;
        hen = setTimeout(function () { s.mo = []; khoa = false; hen = 0; pub(); }, 900);
      }
    }
    g.listen(ban, 'click', function (e) { var t = e.target.closest('.odg-the'); if (t) flip(+t.dataset.o); });
    P.onClick(reset);
    view();
    return {
      view: function (v) { s = v; view(); },
      enter: function () { var v = g.saved(); if (v) { s = v; view(); } else if (od.main) reset(); },
      leave: function () { if (hen) { clearTimeout(hen); hen = 0; khoa = false; if (od.main && s.mo.length) { s.mo = []; pub(); } } },
      stop: function () { clearTimeout(hen); }
    };
  });

  // ================================================================ bắn bong bóng (chuột)
  // D: { tieuDe, thoiGian, dung: [...], sai: [...] } — bấm bong bóng có giá trị trong "dung" (+1), "sai" (−1)
  od.game('ban-bong', function (el, D, g) {
    var cv = g.canvas(), cx = cv.getContext('2d');
    el.style.background = 'linear-gradient(#dff1ff,#f7fbff)';
    el.style.cursor = 'crosshair';
    var hud = document.createElement('div');
    hud.className = 'odg-hud';
    hud.innerHTML = '<span>⭐ <b class="d">0</b></span><span class="t"></span><span>⏱ <b class="c">0</b></span>';
    hud.querySelector('.t').textContent = D.tieuDe;
    el.appendChild(hud);
    var P = g.panel();
    var s = { pha: 'cho', diem: 0, con: D.thoiGian, bong: [] }, sinh = 0, endAt = 0;
    function draw() {
      cx.clearRect(0, 0, W, H);
      s.bong.forEach(function (b) {
        cx.beginPath(); cx.arc(b.x, b.y, b.r, 0, Math.PI * 2);
        cx.fillStyle = 'rgba(31,111,235,.16)'; cx.fill(); cx.lineWidth = 4; cx.strokeStyle = '#1f6feb'; cx.stroke();
        cx.fillStyle = '#0f172a'; cx.font = '800 52px sans-serif'; cx.textAlign = 'center'; cx.textBaseline = 'middle';
        cx.fillText(b.so, b.x, b.y + 2);
      });
    }
    function view() {
      hud.querySelector('.d').textContent = s.diem;
      hud.querySelector('.c').textContent = Math.ceil(s.con);
      if (s.pha === 'choi') P.hide();
      else if (s.pha === 'het') P.show('Điểm: ' + s.diem, 'PageDown để sang slide tiếp', 'Chơi lại');
      else P.show(D.tieuDe, 'Bấm vào bong bóng có đáp án đúng. Sai bị trừ điểm.', 'Bắt đầu');
      draw();
    }
    function start() {
      if (!od.main) return;
      s = { pha: 'choi', diem: 0, con: D.thoiGian, bong: [] }; sinh = 0; endAt = performance.now() + D.thoiGian * 1000;
      g.publish(s, true); view(); g.loop(tick);
    }
    function tick(dt, t) {
      s.con = Math.max(0, (endAt - t) / 1000);
      if (s.con <= 0) { s.pha = 'het'; s.bong = []; g.publish(s, true); view(); g.result({ diem: s.diem }); return false; }
      if ((sinh -= dt) <= 0) {
        sinh = 0.7;
        var dung = Math.random() < 0.45, ds = dung ? D.dung : D.sai;
        s.bong.push({ x: 160 + Math.random() * (W - 320), y: H + 80, r: 70, so: ds[Math.floor(Math.random() * ds.length)], dung: dung, v: 140 + Math.random() * 90 });
      }
      s.bong.forEach(function (b) { b.y -= b.v * dt; });
      s.bong = s.bong.filter(function (b) { return b.y > -100; });
      view(); g.publish(s);
    }
    g.listen(el, 'pointerdown', function (e) {
      if (!od.main || s.pha !== 'choi' || e.target.closest('.odg-panel')) return;
      var p = g.local(e), hit = -1;
      s.bong.forEach(function (b, i) { if (hit < 0 && Math.hypot(b.x - p.x, b.y - p.y) < b.r) hit = i; });
      if (hit >= 0) { s.diem += s.bong[hit].dung ? 1 : -1; s.bong.splice(hit, 1); g.publish(s, true); view(); }
    });
    g.listen(window, 'keydown', function (e) { if (e.key === ' ' && s.pha !== 'choi') { e.preventDefault(); start(); } });
    P.onClick(start);
    if (od.final) s.bong = [{ x: 560, y: 640, r: 70, so: D.dung[0] }, { x: 960, y: 480, r: 70, so: D.sai[0] }, { x: 1360, y: 700, r: 70, so: D.dung[1] }];
    view();
    return {
      view: function (v) { s = v; view(); },
      leave: function () { if (s.pha === 'choi' && od.main) { s.pha = 'cho'; s.bong = []; g.publish(s, true); view(); } },
      enter: function () { var v = g.saved(); if (v) s = v; view(); }
    };
  });
})();
