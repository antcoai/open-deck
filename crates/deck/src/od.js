/*! od.js r7 */
/* OpenDeck Slide SDK (od.js), phiên bản giao thức 1.
 * Nhúng vào slide: <script src="../assets/od.js"></script>, rồi dùng window.od.
 * Mọi trao đổi với sân khấu đều qua postMessage (không chạm vào trang cha), nên slide vẫn chạy
 * khi sau này slide được cách ly (iframe sandbox), khi mở riêng trong trình duyệt hay trong file xuất.
 *
 * Kiểu tương tác (khai bằng <meta name="od-interactive" content="zones|full|none"> hoặc od.interactive()):
 *   none  : như slide thường, bấm chuột là sang slide.
 *   zones : bấm vào phần tương tác (nút, ô nhập, thanh kéo, [data-od-tt]…) thì slide tự xử lý,
 *           bấm vào chỗ trống thì sang slide. Mặc định khi slide có phần tương tác.
 *   full  : slide nhận hết chuột và phím (mini game). Chỉ PageDown/PageUp (bút trình chiếu) và Esc
 *           còn điều khiển trình chiếu; slide tự gọi od.next() khi xong.
 */
(function () {
  'use strict';
  if (window.od && window.od.version) return;
  var V = 1;
  var inFrame = window.parent !== window;
  var listeners = {};
  var state = {};
  var mode = 'none';
  // ngoài sân khấu OpenDeck (mở riêng, file HTML xuất, nhúng chỗ khác) là màn chính; sân khấu báo vai trò thật qua {deck:'role'}
  var role = 'standalone';
  var entered = false;
  // phần tử tương tác: bấm vào đây không chuyển slide
  var TT = 'a[href],button,input,select,textarea,label,summary,option,video[controls],audio[controls],iframe,' +
    '[contenteditable=""],[contenteditable="true"],[data-od-tt],[role=button],[role=slider],[role=checkbox],' +
    '[role=tab],[role=link],[draggable="true"],.jxgbox,od-graph,od-model3d,[data-od-on],[data-od-bind]';
  var FULL_KEYS = ['PageDown', 'PageUp', 'Escape'];
  var NAV_KEYS = ['ArrowRight', 'ArrowLeft', 'ArrowUp', 'ArrowDown', 'PageDown', 'PageUp', ' ', 'Enter', 'Backspace', 'Home', 'End'];

  function send(m) {
    if (!inFrame) return;
    m.od = V;
    try { window.parent.postMessage(m, '*'); } catch (e) { /* khung đã đóng */ }
  }
  function emit(type) {
    var args = Array.prototype.slice.call(arguments, 1);
    (listeners[type] || []).slice().forEach(function (f) {
      try { f.apply(null, args); } catch (e) { console.error('[od]', type, e); }
    });
  }
  function norm(m) { return m === 'zones' || m === 'full' ? m : 'none'; }
  function declared() {
    var meta = document.querySelector('meta[name="od-interactive"]');
    var v = meta ? meta.getAttribute('content') : document.documentElement.getAttribute('data-od');
    if (v) return norm(String(v).trim().toLowerCase());
    if (document.querySelector('od-game')) return 'full';   // khối game nhận hết chuột và phím
    return document.querySelector(TT) ? 'zones' : 'none';
  }
  function interactiveTarget(t) {
    return !!(t && t.closest && t.closest(TT));
  }
  function typing(t) {
    if (!t) return false;
    if (t.isContentEditable) return true;
    var tag = (t.tagName || '').toLowerCase();
    if (tag === 'textarea' || tag === 'select') return true;
    if (tag !== 'input') return false;
    var ty = (t.type || 'text').toLowerCase();
    return ['button', 'submit', 'reset', 'checkbox', 'radio', 'color', 'file', 'image'].indexOf(ty) < 0;
  }
  function needsArrows(t) {
    if (!t) return false;
    if (t.tagName && t.tagName.toLowerCase() === 'input' && (t.type || '').toLowerCase() === 'range') return true;
    return !!(t.closest && t.closest('[role=slider],[data-od-keys]'));
  }

  var od = {
    version: V,
    get mode() { return mode; },
    /** Màn đang chạy slide: audience (màn chiếu) | presenter | preview | standalone (mở riêng, file xuất). */
    get role() { return role; },
    /** Màn "chính" chạy game, phát trạng thái cho màn khác theo dõi. */
    get main() { return role === 'audience' || role === 'standalone'; },
    /** Ảnh tĩnh / ô xem trước / lúc xuất PDF: hiện trạng thái cuối, không chờ người dùng. */
    get final() { return /[?&]final\b/.test(location.search); },
    /** Đổi kiểu tương tác lúc chạy: 'none' | 'zones' | 'full'. */
    interactive: function (m) { mode = norm(m); send({ deck: 'mode', mode: mode }); },
    next: function () { send({ deck: 'nav', delta: 1 }); },
    prev: function () { send({ deck: 'nav', delta: -1 }); },
    /** Tới slide số n (đếm từ 1). */
    goto: function (n) { send({ deck: 'goto', slide: n | 0 }); },
    /** Sự kiện: enter, leave, step(n), state(key, value, fromOther), role(r). Trả về hàm huỷ đăng ký. */
    on: function (type, f) {
      (listeners[type] = listeners[type] || []).push(f);
      if (type === 'enter' && entered) { try { f(); } catch (e) { console.error(e); } }
      return function () { od.off(type, f); };
    },
    off: function (type, f) {
      var l = listeners[type] || [];
      var i = l.indexOf(f);
      if (i >= 0) l.splice(i, 1);
    },
    /** Trạng thái dùng chung giữa màn người trình bày và màn chiếu (giá trị phải chuyển được sang JSON). */
    state: {
      get: function (k) { return state[k]; },
      all: function () { return JSON.parse(JSON.stringify(state)); },
      /** Giá trị khởi đầu chỉ ở màn này (không gửi sang màn kia, không đè giá trị đã có). */
      init: function (k, v) {
        if (state[k] !== undefined) return;
        state[k] = v;
        emit('state', k, v, false);
      },
      set: function (k, v) {
        state[k] = v;
        send({ deck: 'state', key: String(k), value: v === undefined ? null : v });
        emit('state', k, v, false);
      }
    },
    /** Gửi sự kiện cho app (vd. điểm của game). Tên bắt đầu "od." để app dùng. */
    send: function (name, data) { send({ deck: 'event', name: String(name), data: data === undefined ? null : data }); }
  };
  window.od = od;
  // mở riêng (không có sân khấu báo 'play'): coi như vừa vào slide khi trang tải xong
  if (!inFrame) {
    var start = function () { if (!entered) { entered = true; emit('enter'); } };
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', function () { setTimeout(start, 0); });
    else setTimeout(start, 0);
  }

  addEventListener('message', function (e) {
    if (e.source !== window.parent) return;
    var d = e.data;
    if (!d || typeof d !== 'object') return;
    switch (d.deck) {
      case 'play':
        if (!entered) { entered = true; emit('enter'); }
        break;
      case 'leave':
        if (entered) { entered = false; emit('leave'); }
        break;
      case 'role':
        role = d.role === 'audience' || d.role === 'presenter' ? d.role : 'preview';
        emit('role', role);
        break;
      case 'step':
        emit('step', d.step | 0);
        break;
      case 'state':
        state[d.key] = d.value;
        emit('state', d.key, d.value, true);
        break;
      case 'input':
        if (d.ev && typeof d.ev === 'object') replay(d.ev);
        break;
      case 'state-init':
        if (d.state && typeof d.state === 'object') {
          Object.keys(d.state).forEach(function (k) { state[k] = d.state[k]; emit('state', k, d.state[k], true); });
        }
        break;
    }
  });

  // ---- chuột: chỉ khi nằm trong sân khấu và slide có tương tác
  var down = null;
  addEventListener('pointerdown', function (e) { down = { x: e.clientX, y: e.clientY, t: e.target }; }, true);
  addEventListener('click', function (e) {
    if (!inFrame || mode !== 'zones' || e.button !== 0 || e.defaultPrevented) return;
    var d = down; down = null;
    if (interactiveTarget(e.target) || (d && interactiveTarget(d.t))) return;
    if (d && Math.hypot(e.clientX - d.x, e.clientY - d.y) > 6) return;   // vừa kéo, không phải bấm
    var sel = window.getSelection && String(window.getSelection());
    if (sel) return;
    send({ deck: 'click', button: 0 });
  });
  addEventListener('contextmenu', function (e) {
    if (!inFrame || mode === 'none') return;
    if (mode === 'full' || interactiveTarget(e.target)) return;
    e.preventDefault();
    send({ deck: 'click', button: 2 });
  });

  // ---- phím: pha bắt trên window, chạy trước mã của slide
  addEventListener('keydown', function (e) {
    if (!inFrame || mode === 'none') return;
    var t = e.target;
    var mods = e.ctrlKey || e.altKey || e.metaKey;
    if (mode === 'full') {
      if (FULL_KEYS.indexOf(e.key) < 0) return;      // còn lại là của game
      if (e.key === 'Escape' && typing(t)) { t.blur(); return; }
      e.preventDefault();
      send({ deck: 'key', key: e.key, mods: mods });
      return;
    }
    if (typing(t)) { if (e.key === 'Escape') t.blur(); return; }
    if (needsArrows(t) && /^Arrow/.test(e.key)) return;
    if ((e.key === ' ' || e.key === 'Enter') && interactiveTarget(t) && t !== document.body) return;
    if (NAV_KEYS.indexOf(e.key) >= 0 && !mods) e.preventDefault();
    send({ deck: 'key', key: e.key, mods: mods });
  }, true);

  // ---- chuyển tiếp thao tác (kiểu full): phím và chuột ở màn người trình bày điều khiển game ở màn chiếu
  function forwarding() { return inFrame && mode === 'full' && role === 'presenter'; }
  var lastMove = 0;
  function fwd(e, ev) {
    if (!forwarding()) return false;
    e.preventDefault();
    e.stopImmediatePropagation();
    send({ deck: 'input', ev: ev });
    return true;
  }
  ['keydown', 'keyup'].forEach(function (type) {
    addEventListener(type, function (e) {
      if (FULL_KEYS.indexOf(e.key) >= 0) return;
      fwd(e, { type: type, key: e.key, code: e.code, shift: e.shiftKey, repeat: e.repeat });
    }, true);
  });
  ['pointerdown', 'pointerup', 'pointermove', 'click', 'dblclick', 'wheel'].forEach(function (type) {
    addEventListener(type, function (e) {
      if (!forwarding()) return;
      if (type === 'pointermove') { var t = Date.now(); if (t - lastMove < 30) { e.preventDefault(); e.stopImmediatePropagation(); return; } lastMove = t; }
      fwd(e, { type: type, x: e.clientX, y: e.clientY, button: e.button || 0, buttons: e.buttons || 0, dy: e.deltaY || 0 });
    }, { capture: true, passive: false });
  });
  /** Thao tác nhận từ màn kia: phát lại như người dùng làm ở đây (sự kiện tổng hợp). */
  function replay(ev) {
    if (!od.main) return;
    if (ev.type === 'keydown' || ev.type === 'keyup') {
      var tk = document.activeElement && document.activeElement !== document.body ? document.activeElement : document;
      tk.dispatchEvent(new KeyboardEvent(ev.type, { key: ev.key, code: ev.code, shiftKey: !!ev.shift, repeat: !!ev.repeat, bubbles: true, cancelable: true }));
      return;
    }
    var x = +ev.x || 0, y = +ev.y || 0;
    var el = document.elementFromPoint(x, y) || document.body;
    var o = { clientX: x, clientY: y, screenX: x, screenY: y, button: ev.button | 0, buttons: ev.buttons | 0, bubbles: true, cancelable: true, view: window };
    if (ev.type === 'wheel') { el.dispatchEvent(new WheelEvent('wheel', Object.assign({ deltaY: +ev.dy || 0 }, o))); return; }
    if (ev.type === 'click' || ev.type === 'dblclick') { el.dispatchEvent(new MouseEvent(ev.type, o)); return; }
    var p = Object.assign({ pointerId: 1, pointerType: 'mouse', isPrimary: true }, o);
    el.dispatchEvent(new PointerEvent(ev.type, p));
    var mouse = { pointerdown: 'mousedown', pointerup: 'mouseup', pointermove: 'mousemove' }[ev.type];
    if (mouse) el.dispatchEvent(new MouseEvent(mouse, o));
  }

  function hello() {
    mode = declared();
    send({ deck: 'mode', mode: mode });
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', hello);
  else hello();
})();
