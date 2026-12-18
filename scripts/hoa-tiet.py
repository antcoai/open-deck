#!/usr/bin/env python3
"""Sinh bộ hoạ tiết SVG cho băng rôn, phướn, phông (crates/ai/kynang/hoa-tiet/*.svg).

Mọi hình đều vẽ lại bằng hình học trong file này, không chép ảnh có sẵn.
Hình một màu dùng `currentColor` (tô bằng `color:` trong CSS); hình nhiều màu có màu cố định.
Mỗi file có tiền tố id riêng để nhiều hình cùng nằm trên một trang không đụng nhau.
Chạy lại sau khi sửa: python3 scripts/hoa-tiet.py
"""
import math, os, random

OUT = os.path.join(os.path.dirname(__file__), '..', 'crates', 'ai', 'kynang', 'hoa-tiet')


def f(x):
    """Số gọn: tối đa 1 chữ số thập phân."""
    s = f'{x:.1f}'
    return s[:-2] if s.endswith('.0') else ('-0' if s == '-0.0' else s)


def pt(x, y):
    return f'{f(x)},{f(y)}'


def pol(cx, cy, r, a):
    """Toạ độ cực, góc độ, 0° = hướng lên, chiều kim đồng hồ."""
    t = math.radians(a)
    return cx + r * math.sin(t), cy - r * math.cos(t)


def svg(vb, body, extra=''):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{vb}" aria-hidden="true"{extra}>{body}</svg>'


def star(cx, cy, R, r=None, n=5, rot=0):
    r = r if r is not None else R * 0.382
    ps = []
    for i in range(2 * n):
        ps.append(pt(*pol(cx, cy, R if i % 2 == 0 else r, rot + i * 180 / n)))
    return 'M' + ' L'.join(ps) + 'Z'


# ───────── sao vàng có khối (năm cánh, mỗi cánh hai nửa sáng tối) ─────────
def sao_khoi():
    R, r = 50, 19.1
    parts = []
    for i in range(5):
        tip = pol(50, 52, R, i * 72)
        l = pol(50, 52, r, i * 72 - 36)
        rr = pol(50, 52, r, i * 72 + 36)
        parts.append(f'<path fill="#ffe14d" d="M50,52 L{pt(*tip)} L{pt(*l)}Z"/>')
        parts.append(f'<path fill="#f5b800" d="M50,52 L{pt(*tip)} L{pt(*rr)}Z"/>')
    return svg('0 0 100 100', ''.join(parts))


# ───────── cờ Tổ quốc phẳng: rộng = 2/3 dài, tâm sao ở giao hai đường chéo, bán kính sao = 1/5 chiều dài ─────────
def co():
    return svg('0 0 300 200', f'<rect width="300" height="200" fill="#da251d"/><path fill="#ffff00" d="{star(150, 100, 60)}"/>')


# ───────── cờ Tổ quốc tung bay (sóng nhẹ, có sáng tối) ─────────
def co_bay():
    W, H = 300, 200
    def edge(y0, amp, ph):
        pts = []
        for i in range(31):
            x = W * i / 30
            pts.append((x, y0 + amp * math.sin(i / 30 * 2 * math.pi * 1.15 + ph) * (0.3 + 0.7 * i / 30)))
        return pts
    top, bot = edge(0, 14, 0.3), edge(H, 14, 0.3)
    d = 'M' + ' L'.join(pt(x, y + 16) for x, y in top) + ' L' + ' L'.join(pt(x, y - 16 + 16) for x, y in reversed(bot)) + 'Z'
    # bóng: dải sáng tối theo pha sóng
    stops = []
    for i in range(13):
        k = i / 12
        v = math.sin(k * 2 * math.pi * 1.15 + 0.3 + math.pi / 2)
        a = 0.22 * v * (0.3 + 0.7 * k)
        col = '#fff' if a > 0 else '#000'
        stops.append(f'<stop offset="{f(k * 100)}%" stop-color="{col}" stop-opacity="{abs(a):.2f}"/>')
    # sao lệch theo sóng ở giữa cờ
    cx, cy = W / 2, H / 2 + 16 + 14 * math.sin(0.5 * 2 * math.pi * 1.15 + 0.3) * 0.65
    body = (f'<defs><linearGradient id="odcb-s" x1="0" x2="1">{"".join(stops)}</linearGradient>'
            f'<clipPath id="odcb-c"><path d="{d}"/></clipPath></defs>'
            f'<path d="{d}" fill="#da251d"/>'
            f'<path d="{star(cx, cy, 60, rot=-4)}" fill="#ffff00" clip-path="url(#odcb-c)"/>'
            f'<rect width="{W}" height="{H + 40}" fill="url(#odcb-s)" clip-path="url(#odcb-c)"/>')
    return svg(f'0 0 {W} {H + 32}', body)


# ───────── mặt trống đồng (theo mặt trống Đông Sơn: sao giữa, các vành, chim Lạc bay ngược chiều kim đồng hồ) ─────────
def chim_lac_path(s=1.0):
    """Chim Lạc nhìn nghiêng, hướng sang phải, gốc toạ độ ở thân. Mỏ dài, mào, cánh xoè, đuôi dài."""
    d = ('M-30,2 C-22,-2 -12,-4 -2,-4 L4,-9 L8,-6 L6,-3 C10,-3 16,-2 34,-1 L14,1 '
         'C8,2 4,3 0,4 L-6,10 L-10,10 L-8,4 C-16,5 -24,6 -38,12 L-30,5 Z '
         'M-8,-4 L-18,-16 L-4,-5 Z M-2,-4 L-8,-18 L2,-5 Z')
    return d


def huou_path():
    """Hươu cách điệu đi sang phải: thân dài, cổ ngoảnh, gạc nhánh, bốn chân mảnh."""
    return ('M-16,-2 C-10,-6 6,-6 12,-3 L16,-10 L20,-11 L22,-8 L18,-6 L15,0 C14,4 12,6 10,6 '
            'L11,14 L9,14 L7,7 L-6,7 L-8,14 L-10,14 L-10,6 C-14,5 -17,3 -18,0 L-22,-2 Z '
            'M18,-11 L16,-18 L14,-15 M16,-18 L19,-21 M18,-11 L22,-17 L24,-20 M22,-17 L26,-16')


def trong_dong():
    C = 200
    g = []
    def ring(r, w=1.3):
        g.append(f'<circle cx="{C}" cy="{C}" r="{r}" fill="none" stroke-width="{w}"/>')
    def dots(r, k, rad=1.2):
        for i in range(k):
            x, y = pol(C, C, r, i * 360 / k)
            g.append(f'<circle cx="{f(x)}" cy="{f(y)}" r="{rad}" stroke="none"/>')
    def circles(r, k, rad):
        """Vòng tròn có chấm giữa, nối nhau bằng đường tiếp tuyến."""
        for i in range(k):
            a = i * 360 / k
            x, y = pol(C, C, r, a)
            g.append(f'<circle cx="{f(x)}" cy="{f(y)}" r="{f(rad)}" fill="none" stroke-width="1.1"/><circle cx="{f(x)}" cy="{f(y)}" r="{f(rad * 0.32)}" stroke="none"/>')
            a2 = a + 360 / k
            p1, p2 = pol(C, C, r + rad, a), pol(C, C, r - rad, a2)
            g.append(f'<path d="M{pt(*p1)} L{pt(*p2)}" fill="none" stroke-width=".8"/>')
    def zigzag(r1, r2, k):
        ps = [pt(*pol(C, C, r1 if i % 2 == 0 else r2, i * 180 / k)) for i in range(2 * k + 1)]
        g.append(f'<path d="M{" L".join(ps)}" fill="none" stroke-width="1.1"/>')
    def ladder(r1, r2, k):
        ring(r1, 1.1); ring(r2, 1.1)
        for i in range(k):
            a = i * 360 / k
            g.append(f'<path d="M{pt(*pol(C, C, r1, a))} L{pt(*pol(C, C, r2, a + 360 / k * 0.8))}" fill="none" stroke-width=".9"/>')
    # sao 14 cánh, giữa các cánh là chữ V lồng (lông công cách điệu)
    n = 14
    ps = [pt(*pol(C, C, 30 if i % 2 == 0 else 8, i * 180 / n)) for i in range(2 * n)]
    g.append(f'<path d="M{" L".join(ps)}Z" stroke="none"/>')
    for i in range(n):
        a = i * 360 / n + 180 / n
        for k, rr in enumerate((14, 20, 26)):
            p1, p2, p3 = pol(C, C, rr + 4, a - 6 + k), pol(C, C, rr, a), pol(C, C, rr + 4, a + 6 - k)
            g.append(f'<path d="M{pt(*p1)} L{pt(*p2)} L{pt(*p3)}" fill="none" stroke-width="1.2"/>')
    ring(33, 1.8)
    dots(37, 70)
    circles(44, 30, 4.2)
    ring(49.5)
    zigzag(51, 56, 60)
    ring(57.5)
    circles(63, 38, 4)
    ring(68)
    dots(71, 110)
    ring(74, 1.6)
    # vành 6: người hoá trang đội mũ lông, đi ngược chiều kim đồng hồ
    for i in range(30):
        a = i * 12
        b0, b1 = pol(C, C, 76, a), pol(C, C, 86, a)
        g.append(f'<path d="M{pt(*b0)} L{pt(*b1)}" fill="none" stroke-width="2.2" stroke-linecap="round"/>')
        hx, hy = pol(C, C, 87.5, a)
        g.append(f'<circle cx="{f(hx)}" cy="{f(hy)}" r="1.8" stroke="none"/>')
        for da in (-4.5, -2.2, 0):
            p0, p1 = pol(C, C, 89, a), pol(C, C, 96, a + da - 2)
            g.append(f'<path d="M{pt(*p0)} L{pt(*p1)}" fill="none" stroke-width=".9"/>')
        l0, l1 = pol(C, C, 82, a - 3.5), pol(C, C, 82, a + 3)
        g.append(f'<path d="M{pt(*l0)} L{pt(*pol(C, C, 83, a))} L{pt(*l1)}" fill="none" stroke-width="1"/>')
    ring(98, 1.6)
    circles(103, 54, 4)
    ring(108, 1.6)
    # vành 8: hai đàn hươu, mỗi đàn 10 con, đi ngược chiều kim đồng hồ
    for i in range(20):
        a = i * 18 + (4 if i >= 10 else 0)
        x, y = pol(C, C, 118, a)
        g.append(f'<path transform="translate({f(x)},{f(y)}) rotate({f(a + 90)}) scale(-.42,.42)" d="{huou_path()}" stroke="none"/>')
    ring(128, 1.6)
    circles(133, 64, 4)
    ring(138, 1.6)
    # vành 10: 18 chim Lạc bay ngược chiều kim đồng hồ, xen 18 chim đậu nhỏ
    for i in range(18):
        a = i * 20
        x, y = pol(C, C, 152, a)
        g.append(f'<path transform="translate({f(x)},{f(y)}) rotate({f(a - 180)}) scale(.6)" d="{chim_lac_path()}" stroke="none"/>')
        x2, y2 = pol(C, C, 143, a + 10)
        g.append(f'<path transform="translate({f(x2)},{f(y2)}) rotate({f(a + 10)}) scale(.28)" d="M0,-14 L4,-6 L3,10 L0,14 L-3,10 L-4,-6 Z M0,-14 L10,-18 L1,-12 Z" stroke="none"/>')
    ring(166, 1.6)
    dots(170, 160, 1.1)
    zigzag(174, 179, 90)
    ring(181, 1.2)
    circles(186, 90, 3.6)
    ring(191, 1.6)
    ring(196, 3)
    body = f'<g fill="currentColor" stroke="currentColor">{"".join(g)}</g>'
    return svg('0 0 400 400', body)


# ───────── sen (nhìn chính diện, ba lớp cánh, gân cánh) ─────────
def petal(cx, by, w, h, rot):
    """Cánh sen: gốc tại (cx, by), mũi nhọn hướng lên, xoay rot độ quanh gốc."""
    d = (f'M{f(cx)},{f(by)} C{f(cx - w)},{f(by - h * 0.25)} {f(cx - w * 0.75)},{f(by - h * 0.8)} {f(cx)},{f(by - h)} '
         f'C{f(cx + w * 0.75)},{f(by - h * 0.8)} {f(cx + w)},{f(by - h * 0.25)} {f(cx)},{f(by)}Z')
    return d, f'rotate({f(rot)} {f(cx)} {f(by)})'


def sen(color=False):
    g = []
    layers = [  # (xoay, rộng, cao, màu tô, độ đậm một màu)
        ((-62, 62), 24, 70, '#f8bbd0', .55),
        ((-40, 40), 26, 86, '#f48fb1', .7),
        ((-18, 18), 26, 98, '#f06292', .85),
        ((0,), 28, 112, '#ec407a', 1),
    ]
    defs = ''
    if color:
        defs = ('<defs><linearGradient id="odsen-g" x1="0" y1="1" x2="0" y2="0">'
                '<stop offset="0" stop-color="#fff"/><stop offset=".55" stop-color="#f8bbd0"/><stop offset="1" stop-color="#e91e63"/></linearGradient></defs>')
    for rots, w, h, col, op in layers:
        for r in rots:
            d, tr = petal(100, 130, w, h, r)
            fill = 'url(#odsen-g)' if color else 'currentColor'
            extra = '' if color else f' fill-opacity="{op}"'
            stroke = ' stroke="#c2185b" stroke-width=".8"' if color else ''
            g.append(f'<path d="{d}" transform="{tr}" fill="{fill}"{extra}{stroke}/>')
            # gân giữa cánh
            vs = '#c2185b' if color else 'currentColor'
            vo = '.45' if color else '.35'
            g.append(f'<path d="M100,{f(130 - h * 0.12)} L100,{f(130 - h * 0.88)}" transform="{tr}" fill="none" stroke="{vs}" stroke-opacity="{vo}" stroke-width="1.1"/>')
    # đài sen dưới
    base = '#2e7d32' if color else 'currentColor'
    g.append(f'<path d="M58,131 C78,145 122,145 142,131 C128,138 72,138 58,131Z" fill="{base}"/>')
    return svg('0 0 200 150', defs + ''.join(g))


# ───────── hoa mai, hoa đào (cành ngang, hoa 5 cánh, nụ) ─────────
def flower(cx, cy, r, rot, petal_col, edge_col, heart, notch, pid):
    g = [f'<g transform="translate({f(cx)},{f(cy)}) rotate({f(rot)})">']
    for i in range(5):
        a = i * 72
        if notch:  # cánh đào: đầu cánh hơi lõm
            d = (f'M0,0 C{f(-r * .55)},{f(-r * .25)} {f(-r * .7)},{f(-r * .95)} {f(-r * .18)},{f(-r * 1.02)} '
                 f'L0,{f(-r * .9)} L{f(r * .18)},{f(-r * 1.02)} C{f(r * .7)},{f(-r * .95)} {f(r * .55)},{f(-r * .25)} 0,0Z')
        else:      # cánh mai: tròn đầu
            d = (f'M0,0 C{f(-r * .6)},{f(-r * .3)} {f(-r * .62)},{f(-r * 1.02)} 0,{f(-r * 1.02)} '
                 f'C{f(r * .62)},{f(-r * 1.02)} {f(r * .6)},{f(-r * .3)} 0,0Z')
        g.append(f'<path d="{d}" transform="rotate({a})" fill="url(#{pid})" stroke="{edge_col}" stroke-width="{f(r * .03)}"/>')
    # nhụy: các tia mảnh có đầu chấm
    for i in range(12):
        a = i * 30 + 8
        x, y = pol(0, 0, r * .42, a)
        g.append(f'<path d="M0,0 L{pt(x, y)}" stroke="{heart}" stroke-width="{f(r * .035)}"/><circle cx="{f(x)}" cy="{f(y)}" r="{f(r * .055)}" fill="{heart}"/>')
    g.append(f'<circle r="{f(r * .13)}" fill="{heart}"/></g>')
    return ''.join(g)


def bud(x, y, r, rot, col, sepal):
    return (f'<g transform="translate({f(x)},{f(y)}) rotate({f(rot)})"><ellipse cy="{f(-r * .5)}" rx="{f(r * .55)}" ry="{f(r * .8)}" fill="{col}"/>'
            f'<path d="M{f(-r * .5)},0 Q0,{f(-r * .6)} {f(r * .5)},0 Q0,{f(r * .35)} {f(-r * .5)},0Z" fill="{sepal}"/></g>')


def branch(pts, w0, w1, col):
    """Cành thon dần: viền hai bên đường cong qua các điểm."""
    left, right = [], []
    n = len(pts)
    for i, (x, y) in enumerate(pts):
        x2, y2 = pts[min(i + 1, n - 1)]
        x1, y1 = pts[max(i - 1, 0)]
        dx, dy = x2 - x1, y2 - y1
        L = math.hypot(dx, dy) or 1
        nx, ny = -dy / L, dx / L
        w = (w0 + (w1 - w0) * i / (n - 1)) / 2
        left.append((x + nx * w, y + ny * w)); right.append((x - nx * w, y - ny * w))
    d = 'M' + ' L'.join(pt(*p) for p in left) + ' L' + ' L'.join(pt(*p) for p in reversed(right)) + 'Z'
    return f'<path d="{d}" fill="{col}"/>'


def curve(p0, p1, p2, k=24):
    out = []
    for i in range(k + 1):
        t = i / k
        out.append(((1 - t) ** 2 * p0[0] + 2 * (1 - t) * t * p1[0] + t * t * p2[0], (1 - t) ** 2 * p0[1] + 2 * (1 - t) * t * p1[1] + t * t * p2[1]))
    return out


def canh_hoa(kind):
    rnd = random.Random(7 if kind == 'mai' else 11)
    if kind == 'mai':
        grad = '<radialGradient id="odmai-p"><stop offset="0" stop-color="#ffb300"/><stop offset=".35" stop-color="#ffd54f"/><stop offset="1" stop-color="#ffe680"/></radialGradient>'
        pid, edge, heart, notch, bud_col, wood = 'odmai-p', '#e6a100', '#d35400', False, '#ffc107', '#4e342e'
    else:
        grad = '<radialGradient id="oddao-p"><stop offset="0" stop-color="#d81b60"/><stop offset=".4" stop-color="#f48fb1"/><stop offset="1" stop-color="#fde4ec"/></radialGradient>'
        pid, edge, heart, notch, bud_col, wood = 'oddao-p', '#e57399', '#ad1457', True, '#ec407a', '#3e2723'
    main = curve((10, 150), (160, 60), (390, 70))
    side1 = curve((150, 95), (200, 20), (260, 10), 14)
    side2 = curve((250, 72), (300, 120), (360, 140), 14)
    side3 = curve((80, 118), (110, 165), (170, 180), 12)
    g = [branch(main, 14, 3, wood), branch(side1, 6, 1.5, wood), branch(side2, 5, 1.5, wood), branch(side3, 5, 1.5, wood)]
    leaf = '#689f38'
    spots = [(main, [0.25, 0.42, 0.58, 0.72, 0.9]), (side1, [0.5, 1.0]), (side2, [0.6, 1.0]), (side3, [0.7, 1.0])]
    flowers, buds = [], []
    for line, ts in spots:
        for t in ts:
            x, y = line[min(int(t * (len(line) - 1)), len(line) - 1)]
            if rnd.random() < 0.72:
                flowers.append((x + rnd.uniform(-6, 6), y + rnd.uniform(-10, 4), rnd.uniform(15, 22), rnd.uniform(0, 72)))
            else:
                buds.append((x, y - 2, rnd.uniform(6, 9), rnd.uniform(-40, 40)))
    if kind == 'mai':  # vài lá non xanh
        for x, y, a in [(120, 108, -30), (300, 66, 30), (215, 40, -60)]:
            g.append(f'<ellipse cx="{x}" cy="{y}" rx="9" ry="3.6" transform="rotate({a} {x} {y})" fill="{leaf}"/>')
    for b in buds:
        g.append(bud(*b, bud_col, '#7cb342' if kind == 'mai' else '#6d4c41'))
    for x, y, r, rot in flowers:
        g.append(flower(x, y, r, rot, None, edge, heart, notch, pid))
    return svg('0 -24 410 236', f'<defs>{grad}</defs>' + ''.join(g))


# ───────── đèn lồng đỏ ─────────
def den_long():
    body = ('<defs><radialGradient id="oddl-b" cx=".38" cy=".4" r=".7"><stop offset="0" stop-color="#ff6b5b"/><stop offset=".55" stop-color="#d62828"/><stop offset="1" stop-color="#8d0801"/></radialGradient>'
            '<linearGradient id="oddl-v" x1="0" x2="1"><stop offset="0" stop-color="#b8860b"/><stop offset=".5" stop-color="#ffe08a"/><stop offset="1" stop-color="#b8860b"/></linearGradient></defs>'
            '<path d="M60,0 L60,22" stroke="#b8860b" stroke-width="2"/>'
            '<rect x="38" y="20" width="44" height="12" rx="3" fill="url(#oddl-v)"/>'
            '<ellipse cx="60" cy="88" rx="54" ry="58" fill="url(#oddl-b)"/>')
    for k in (-38, -20, 0, 20, 38):
        body += f'<path d="M{60 + k * 0.32},32 Q{60 + k * 1.45},88 {60 + k * 0.32},144" fill="none" stroke="#7a0600" stroke-opacity=".45" stroke-width="1.6"/>'
    body += ('<rect x="38" y="142" width="44" height="12" rx="3" fill="url(#oddl-v)"/>'
             '<circle cx="60" cy="160" r="5" fill="url(#oddl-v)"/>')
    for i in range(9):
        x = 48 + i * 3
        body += f'<path d="M60,164 Q{x},180 {x},{205 + (i % 3) * 4}" fill="none" stroke="#e0a800" stroke-width="1.3"/>'
    return svg('0 0 120 215', body)


# ───────── mây cách điệu (cuộn xoắn, một màu, vẽ bằng nét) ─────────
def spiral(cx, cy, r, turns, start, cw=True, k=40):
    pts = []
    for i in range(k + 1):
        t = i / k
        a = start + (1 if cw else -1) * t * 360 * turns
        rr = r * (1 - 0.78 * t)
        pts.append(pol(cx, cy, rr, a))
    return pts


def lobe(cx, cy, r, a0, sweep, cw):
    """Một cuộn mây: cung tròn quét `sweep` độ rồi xoắn vào tâm thêm một vòng."""
    sg = 1 if cw else -1
    pts = [pol(cx, cy, r, a0 + sg * sweep * i / 30) for i in range(31)]
    a1 = a0 + sg * sweep
    for i in range(1, 41):
        t = i / 40
        pts.append(pol(cx, cy, r * (1 - 0.72 * t), a1 + sg * 330 * t))
    return pts


def may():
    s = []
    lobes = [
        lobe(78, 78, 30, 200, 190, True),
        lobe(140, 58, 40, 235, 205, True),
        lobe(210, 76, 30, 260, 170, True),
    ]
    for p in lobes:
        s.append('<path d="M' + ' L'.join(pt(*q) for q in p) + '"/>')
    # chân mây: đường lượn nối các cuộn, hai đầu cuộn nhỏ
    s.append('<path d="M48,92 C34,100 22,108 30,118 C38,126 52,116 44,110"/>')
    s.append('<path d="M48,108 C90,114 120,100 160,104 C200,108 230,112 262,100 C282,92 290,80 282,74 C274,69 266,78 274,84"/>')
    inner = ''.join('<path d="M' + ' L'.join(pt(*q) for q in p[:31]) + '" transform="translate(0,0)"/>' for p in [])
    return svg('0 0 300 130', f'<g fill="none" stroke="currentColor" stroke-width="6" stroke-linecap="round" stroke-linejoin="round">{"".join(s)}</g>')


# ───────── dải hoạ tiết lặp (đặt ngang, kéo giãn bằng width:100%) ─────────
def band(pid, tw, th, tile, w=8000):
    """Dải lặp: khung rất rộng + slice, nên khi đặt vào hộp bất kỳ, hình co theo chiều cao, cắt bớt chiều ngang."""
    return svg(f'0 0 {w} {th}',
               f'<defs><pattern id="{pid}" width="{tw}" height="{th}" patternUnits="userSpaceOnUse">{tile}</pattern></defs>'
               f'<rect width="{w}" height="{th}" fill="url(#{pid})"/>', ' preserveAspectRatio="xMidYMid slice"')


def hoi_van():
    # hồi văn chữ "回" nối liền: nét vuông xoắn vào trong
    tile = ('<g fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="square">'
            '<path d="M2,38 L2,4 L34,4 L34,32 L10,32 L10,12 L26,12 L26,24 L18,24"/>'
            '<path d="M34,38 L44,38"/>'
            '<path d="M0,2 L44,2" stroke-width="2"/><path d="M0,42 L44,42" stroke-width="2"/></g>')
    return band('odhv', 44, 44, tile)


def song():
    tile = ('<g fill="none" stroke="currentColor" stroke-width="3.2" stroke-linecap="round">'
            '<path d="M0,40 C10,40 14,30 22,22 C30,14 44,14 48,24 C51,32 42,36 38,30 C35,25 41,21 44,24"/>'
            '<path d="M48,24 C56,38 70,40 80,40"/>'
            '<path d="M0,52 C20,52 30,46 40,46 C52,46 60,52 80,52" stroke-width="2.2" opacity=".7"/></g>')
    return band('odsg', 80, 56, tile)


def vien_trong():
    # đường diềm trống đồng: vòng tròn tiếp tuyến có chấm + hai hàng thang chéo
    tile = ['<g fill="currentColor" stroke="currentColor">']
    tile.append('<path d="M0,2 L40,2 M0,14 L40,14 M0,46 L40,46 M0,58 L40,58" stroke-width="2" fill="none"/>')
    for x in range(0, 40, 8):
        tile.append(f'<path d="M{x},2 L{x + 6},14 M{x},46 L{x + 6},58" stroke-width="1.6" fill="none"/>')
    tile.append('<circle cx="20" cy="30" r="10" fill="none" stroke-width="2.2"/><circle cx="20" cy="30" r="3"/>'
                '<path d="M30,30 L40,30 M0,30 L10,30" stroke-width="2"/>')
    tile.append('</g>')
    return band('odvt', 40, 60, ''.join(tile))


# ───────── tia sáng toả từ tâm (dùng làm nền sau chữ) ─────────
def tia_sang():
    rays = []
    n = 36
    for i in range(n):
        a = i * 360 / n
        p1, p2 = pol(500, 500, 760, a - 2.6), pol(500, 500, 760, a + 2.6)
        rays.append(f'M500,500 L{pt(*p1)} L{pt(*p2)}Z')
    body = ('<defs><radialGradient id="odts-g"><stop offset="0" stop-color="#fff" stop-opacity=".9"/>'
            '<stop offset=".55" stop-color="#fff" stop-opacity=".25"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>'
            '<mask id="odts-m"><rect width="1000" height="1000" fill="url(#odts-g)"/></mask></defs>'
            f'<path mask="url(#odts-m)" fill="currentColor" d="{" ".join(rays)}"/>')
    return svg('0 0 1000 1000', body, ' preserveAspectRatio="xMidYMid slice"')


# ───────── pháo hoa ─────────
def phao_hoa():
    g = []
    rnd = random.Random(3)
    for cx, cy, R, n in [(110, 100, 90, 28), (260, 70, 55, 20), (300, 170, 40, 16)]:
        for i in range(n):
            a = i * 360 / n + rnd.uniform(-3, 3)
            r0, r1 = R * 0.25, R * rnd.uniform(0.8, 1.0)
            g.append(f'<path d="M{pt(*pol(cx, cy, r0, a))} L{pt(*pol(cx, cy, r1, a))}" stroke-width="{f(R / 45)}"/>')
            x, y = pol(cx, cy, r1 + R * 0.08, a)
            g.append(f'<circle cx="{f(x)}" cy="{f(y)}" r="{f(R / 30)}" stroke="none"/>')
        for i in range(n // 2):
            x, y = pol(cx, cy, R * 0.55, i * 720 / n + 9)
            g.append(f'<circle cx="{f(x)}" cy="{f(y)}" r="{f(R / 55)}" stroke="none"/>')
    return svg('0 0 360 220', f'<g fill="currentColor" stroke="currentColor" stroke-linecap="round">{"".join(g)}</g>')


# ───────── dải lụa (hai dải cong vắt ngang, đỏ và vàng nhũ) ─────────
def dai_lua():
    body = ('<defs><linearGradient id="oddl2-r" x1="0" x2="1"><stop offset="0" stop-color="#8d0801"/><stop offset=".45" stop-color="#e63946"/><stop offset="1" stop-color="#9d0208"/></linearGradient>'
            '<linearGradient id="oddl2-v" x1="0" x2="1"><stop offset="0" stop-color="#b8860b"/><stop offset=".35" stop-color="#ffe9a0"/><stop offset=".6" stop-color="#f4c430"/><stop offset="1" stop-color="#a87400"/></linearGradient></defs>'
            '<path d="M0,250 C300,120 600,330 1000,140 L1000,190 C620,370 300,170 0,300Z" fill="url(#oddl2-r)"/>'
            '<path d="M0,300 C300,170 620,370 1000,190 L1000,206 C620,392 300,190 0,318Z" fill="url(#oddl2-v)"/>'
            '<path d="M0,336 C320,220 640,410 1000,236 L1000,248 C640,428 320,236 0,350Z" fill="url(#oddl2-v)" opacity=".7"/>')
    return svg('0 0 1000 420', body, ' preserveAspectRatio="none"')


def de_vang():
    body = ('<defs><linearGradient id="odde-g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff3b0"/>'
            '<stop offset=".45" stop-color="#f5c542"/><stop offset="1" stop-color="#b8860b"/></linearGradient></defs>'
            '<g fill="url(#odde-g)">'
            # một đường bao liền: lưng, cổ, đầu, mõm, ngực, bốn chân, bụng, mông
            '<path d="M66,70 C90,60 140,58 170,62 C178,50 186,38 196,30 C206,22 222,22 230,30 C238,38 240,50 234,56 '
            'C226,60 214,58 208,64 C202,74 198,88 194,100 L197,154 L186,154 L181,114 L176,114 L175,154 L164,154 L165,116 '
            'C150,120 120,120 104,118 L102,154 L91,154 L91,116 L86,114 L81,154 L70,154 L74,108 C64,100 60,86 66,70Z"/>'
            '<path d="M68,72 C58,66 56,56 62,48 C66,58 70,64 78,68Z"/>'
            '<path d="M200,34 C190,34 180,40 174,48 C186,48 196,44 204,40Z"/>'
            '<path d="M226,58 C229,68 225,78 218,86 C218,76 216,66 218,58Z"/>'
            '</g>'
            '<path d="M186,150 h11 v6 h-11z M164,150 h11 v6 h-11z M91,150 h11 v6 h-11z M70,150 h11 v6 h-11z" fill="#8a5a00"/>'
            '<path d="M210,26 C206,8 186,0 172,8 C160,16 164,32 176,32 C184,32 186,24 180,20" fill="none" stroke="url(#odde-g)" stroke-width="7" stroke-linecap="round"/>'
            '<circle cx="222" cy="36" r="2.6" fill="#5a0a0a"/>')
    return svg('0 0 250 165', body)


ASSETS = {
    'sao-khoi': sao_khoi,
    'co': co,
    'co-bay': co_bay,
    'de-vang': de_vang,
    'trong-dong': trong_dong,
    'sen': lambda: sen(False),
    'sen-hong': lambda: sen(True),
    'canh-mai': lambda: canh_hoa('mai'),
    'canh-dao': lambda: canh_hoa('dao'),
    'den-long': den_long,
    'may': may,
    'hoi-van': hoi_van,
    'song': song,
    'vien-trong': vien_trong,
    'tia-sang': tia_sang,
    'phao-hoa': phao_hoa,
    'dai-lua': dai_lua,
}

if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    for k, fn in ASSETS.items():
        s = fn()
        with open(os.path.join(OUT, k + '.svg'), 'w') as fh:
            fh.write(s + '\n')
        print(f'{k:12} {len(s):6} byte')
