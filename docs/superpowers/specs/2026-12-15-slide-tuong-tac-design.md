# Slide tương tác: nền móng (od.js)

Ngày: 2026-12-15 · Trạng thái: đợt 1 (nền móng) và đợt 1b (khối web, hành động, game) đã làm; các đợt sau còn mở

## Vì sao

Khi trình chiếu, slide đang chỉ chuyển tới bằng chuột hoặc phím. Giáo viên cần slide dùng được như một trang web: kéo thanh trượt, xoay hình 3D, bấm nút, chơi mini game. Sau này người dùng (và AI) còn phải tự thiết kế được game, nên cần một nền móng chung, ổn định để các phần khác nối vào: kho học liệu, điện thoại học sinh, lưu kết quả.

## Hướng đã chọn: C

API chỉ trao đổi bằng `postMessage` ngay từ đầu, nhưng slide vẫn chạy cùng nguồn gốc `deck://localhost` như hiện nay.

- **A (bỏ):** để slide gọi thẳng vào trang cha. Nhanh nhưng không đóng được lỗ hổng: slide của người khác gọi được kênh lệnh của app.
- **B (để sau):** cách ly bằng iframe `sandbox` ngay. An toàn, nhưng phải viết lại phần sân khấu đang đọc thẳng vào iframe (`hold_media`, `freeze`) và kiểm lại toàn bộ.
- **C:** slide viết theo API này không dựa vào việc cùng nguồn gốc, nên đợt 2 bật cách ly mà không phải sửa slide nào.

## Thành phần

| Phần | File | Vai trò |
|---|---|---|
| SDK trong slide | `crates/deck/src/od.js` → `assets/od.js` của bộ | `window.od`: kiểu tương tác, chuyển slide, sự kiện, trạng thái dùng chung, gửi sự kiện cho app |
| Chép SDK vào bộ | `crates/deck/src/od.rs` | `ensure_for` (khi editor hoặc AI ghi slide), `ensure_deck` (khi mở hoặc nạp lại bộ); dòng đầu `/*! od.js rN */` để chỉ nâng cấp, không hạ cấp |
| Sân khấu | `crates/bridge/src/stage.rs`, `crates/app/assets/stage.html` | Nhớ kiểu tương tác của từng khung; bật `.live` cho khung và `.pass` cho `#cover`; chuyển tin của slide về app; nhớ `od.state` theo file |
| App | `crates/app/src/slidectl.rs` và móc trong `app.rs::stage_msg` | `goto`; chuyển `slide-state` giữa màn người trình bày và màn chiếu; nhận `slide-event` |

SDK nằm trong chính bộ slide chứ không do app phát, nên slide chạy giống nhau trong app, trên điện thoại (`remote` phát file từ đĩa), khi xuất HTML/zip và khi mở riêng trong trình duyệt. Ngoài sân khấu thì `od.*` không làm gì nhưng không lỗi.

## Kiểu tương tác

Slide khai bằng `<meta name="od-interactive" content="zones|full|none">` hoặc `<html data-od="…">`, hay đổi lúc chạy bằng `od.interactive(m)`. Không khai gì thì là `zones` nếu slide có phần tương tác (nút, ô nhập, `[data-od-tt]`, `.jxgbox`…), ngược lại là `none`.

| Kiểu | Chuột | Phím |
|---|---|---|
| `none` | Như cũ: `#cover` nhận, bấm là chuyển slide | Như cũ |
| `zones` | Bấm vào phần tương tác thì slide xử lý; bấm chỗ trống (không kéo, không bôi chữ) thì `click` như cũ; chuột phải ở chỗ trống là lùi | Ô nhập giữ phím gõ; thanh kéo, `[role=slider]`, `[data-od-keys]` giữ phím mũi tên; còn lại chuyển cho app |
| `full` | Slide nhận hết | Chỉ PageDown, PageUp (bút trình chiếu) và Esc về app; còn lại của slide |

- Chỉ bật ở màn người trình bày (`look=presenter`) và màn chiếu (`look=audience`). Ô "tiếp theo" (`mode=final`) và trang chủ không bật.
- Đang cầm bút vẽ hoặc laser thì `#cover` nhận lại chuột: `#cover.pass:not(.drawing):not(.lasering)`.
- Khi chuyển slide: khung cũ nhận `leave`, và nếu phím đang ở trong khung cũ thì sân khấu lấy lại phím.

## Giao thức

Mọi tin là object có `deck: <loại>`. Tin do od.js gửi có thêm `od: 1`.

**Slide → sân khấu**

| `deck` | Trường | Sân khấu làm gì |
|---|---|---|
| `mode` | `mode` | Ghi kiểu tương tác; gửi lại `state-init` nếu đã có trạng thái của file này |
| `nav` | `delta` ±1 | → app `{"kind":"nav"}` (chỉ khung đang hiện) |
| `goto` | `slide` (từ 1) | → app `{"kind":"goto","slide"}` → `Cmd::Goto` |
| `click` | `button` 0/2 | → app `{"kind":"click","button"}`, giống bấm vào `#cover` |
| `key` | `key`, `mods` | → app `{"kind":"key"}` |
| `state` | `key`, `value` (JSON) | Nhớ; → app `{"kind":"slide-state","file","key","value"}` |
| `event` | `name`, `data` | → app `{"kind":"slide-event","file","name","data"}` (chỉ khung đang hiện) |
| `ready` | `steps` | Như cũ (deck.js gửi) |

Slide đang tương tác (`mode` khác `none`) mà gửi tin `nav`, `key` hay `click` không có `od` thì sân khấu bỏ qua. Lý do: `deck.js` cũ tự gửi `nav` khi gặp phím mũi tên.

| `drawn` | | Mọi khối đã vẽ xong. Khung có od.js chỉ được coi là sẵn sàng sau tin này; quá 3 giây vẫn chưa xong thì chờ tiếp (slide cũ vẫn trên màn) tối đa `SDK_WAIT_MS` = 9 giây |
| `input` | `ev` | Thao tác ở màn người trình bày (kiểu `full`) → app `{"kind":"slide-input"}` → màn chiếu `__od.slide_input(file, ev)` |

**Sân khấu → slide:** `play` (→ sự kiện `enter`), `leave`, `step`, `state`, `state-init`, `role`, `input`.

**App → sân khấu:** `__od.slide_state(file, key, valueJson)`. Trạng thái đổi ở màn người trình bày thì sang màn chiếu, và ngược lại (`slidectl::mirror_of`).

## API `window.od` (phiên bản 1)

```js
od.version            // 1
od.mode               // 'none' | 'zones' | 'full'
od.final              // true khi là ảnh tĩnh / ô xem trước / xuất PDF: hiện trạng thái cuối
od.interactive(m)
od.next(); od.prev(); od.goto(n)          // n đếm từ 1
od.on('enter'|'leave'|'step'|'state', f)  // trả về hàm huỷ; state: (key, value, fromOther)
od.state.get(k); od.state.set(k, v); od.state.all()
od.send(name, data)   // sự kiện cho app (điểm, kết quả…)
```

Ví dụ slide game tối thiểu:

```html
<meta name="od-interactive" content="full">
<script src="../assets/od.js"></script>
<button id="b">Bấm!</button> <b id="n">0</b>
<script>
  let n = 0;
  b.onclick = () => { od.state.set('n', ++n); if (n === 5) { od.send('xong', { n }); od.next(); } };
  od.on('state', (k, v, other) => { if (k === 'n') { n = v; document.getElementById('n').textContent = v; } });
</script>
```

Quy tắc cho người viết slide:
1. Chỉ gọi `od.send` khi chính người dùng thao tác, không gọi khi nhận `state` từ màn kia (`fromOther`).
2. Vẽ theo `od.state` để hai màn giống nhau.

## Game và HTML phức tạp (đợt 1b)

Slide là một trang HTML đầy đủ trong iframe, nên mọi thứ trình duyệt chạy được (canvas, WebGL, Web Audio, thư viện JS) đều dùng được. Phần nền bảo đảm những điều sau:

1. **Nhận đủ chuột và phím:** kiểu `full`. Khi slide hiện, khung game được tự focus nên phím Space và mũi tên vào game chứ không chuyển slide. PageDown, PageUp và Esc vẫn điều khiển trình chiếu.
2. **Hai màn không lệch nhau:** sân khấu báo vai trò qua `{deck:'role'}`, slide đọc bằng `od.role` (`audience` | `presenter` | `preview`, hoặc `standalone` khi ngoài OpenDeck). `od.main` là true ở màn chiếu và khi mở riêng. Game chỉ chạy vòng lặp khi `od.main`, phát `od.state` khoảng 4 lần mỗi giây; màn người trình bày vẽ lại theo trạng thái.
3. **Điều khiển từ laptop:** ở kiểu `full` trên màn người trình bày, od.js chặn phím và chuột (pointer, click, wheel) rồi gửi `input` sang màn chiếu. Ở màn chiếu, od.js phát lại thành sự kiện tổng hợp tại đúng toạ độ (`elementFromPoint`).
4. **Không hiện khung trống:** `drawn` và `SDK_WAIT_MS` như bảng ở trên.
5. **Vòng đời:** dừng vòng lặp khi `leave`; khung đang tải sẵn ở phía sau không được chạy game.
6. **Nội dung tách khỏi code:** `<script type="application/json" data-od-data>`. Đây sẽ là chỗ màn Sửa dựng bảng nhập liệu.

Game mẫu: `crates/deck/samples/game-hung-dap-an.html` (`deck::od::SAMPLES`).

## Khối web và hành động (đợt 1b)

- `od.js` = `od.js` (lõi) + `od-blocks.js`, gộp thành một file khi biên dịch (`deck::od::JS`).
- Khối: `<od-math>` (KaTeX + mhchem), `<od-graph>` (JSXGraph: hàm, tham số kéo được và đồng bộ hai màn, điểm), `<od-model3d>` (three.js: 10 hình hoặc .glb/.gltf, góc nhìn đồng bộ hai màn).
- Mô tả thuộc tính nằm ở `crates/deck/src/blocks.json` (`deck::od::blocks()`) để màn Sửa tự dựng bảng thuộc tính.
- Thư viện nằm ở `crates/deck/lib/` (tạo bằng `scripts/vendor-libs.sh`, ghi phiên bản trong `lib/VERSIONS`). Thư viện được nhúng vào app và chỉ chép vào `assets/lib/<tên>/` khi có slide dùng; file `.version` để không chép lại.
- Hành động `data-od-on` và gắn dữ liệu `data-od-text`, `data-od-if`, `data-od-bind`, `data-od-init`. Hiện, ẩn, lớp CSS và chạy lại hiệu ứng đều đi qua `od.state` nên hai màn luôn giống nhau.
- Lỗi khối được ghi vào `od.errors` và viền đỏ (`data-od-error`). Khi xong, slide đặt `html[data-od-ready]` và `od.whenReady()` trả về.

## Kho mẫu, khối game và trợ lý AI (đợt 1c)

- **Kho mẫu:** `crates/deck/tuongtac/` (mục lục `tuongtac.json`, nhúng vào app qua `deck::od::recipes()` / `recipe_html()`). Gồm 11 slide: thẻ lật, lời giải từng bước, điền đáp án, trắc nghiệm, đồ thị tham số, hình 3D, tổng hợp khối, ba trò chơi `<od-game>`, và khung game tự viết.
- **Khối game:** `<od-game type="hung-dap-an|ghep-cap|ban-bong" data="#id">` (`od-games.js`, gộp vào `od.js`). Slide game chỉ có HTML và dữ liệu JSON. Có `od-game` thì slide tự là kiểu `full`. Game mới đăng ký bằng `od.game(tên, (el, D, g) => …)`; khối mới bằng `od.define(...)`.
- **Trợ lý AI trong app:** công cụ `get_interactive` (bỏ trống `id` để xem danh sách và cú pháp; truyền `id` để lấy HTML). Bộ kiểm duyệt `guard.rs` vẫn chặn `<script>` code, chỉ cho qua `<script src="../assets/od.js">` (app tự chép vào bộ) và khối `<script type="application/json">`. Vì vậy mẫu có code (`can_script: true`) chỉ để tham khảo; AI làm game bằng `<od-game>`.
- **Claude Code:** skill `slide-tuong-tac` (`~/.claude/skills/slide-tuong-tac`: `kho.py`, `cai-od.sh`, `kiem.py`) dùng chung kho mẫu này.
- **Test:** `deck::od::tests::recipes_complete` kiểm mục lục khớp file, kiểu khớp với khai trong slide, JSON đọc được và quy tắc game. `ai/tests/tools.rs::kho_slide_tuong_tac_chep_vao_bo` kiểm mọi mẫu không có code đều ghi được vào bộ và kéo theo `od.js` cùng thư viện.

## Đo đạc (máy ảo Xvfb, không GPU, 2026-12-15)

- **Tải slide có đủ ba khối trong WebKitGTK:** khoảng 3,5 giây, chủ yếu để đọc khoảng 2 MB thư viện. Nhờ tải sẵn slide kế tiếp và tin `drawn`, slide cũ đứng trên màn chứ không hiện màn đen.
- **Game mẫu:** màn người trình bày 17–31 khung/giây, màn chiếu 2–18 khung/giây khi có thẻ bình chọn/QR (làm mờ nền) đè lên. Đồng hồ game tính theo giờ thật nên vẫn đúng. Cần đo lại trên máy thật có GPU.
- **Đã kiểm bằng chuột và phím thật** (xdotool) trong app:
  - Bấm nút ở màn chiếu.
  - Kéo thanh trượt.
  - Bấm chỗ trống thì chuyển slide.
  - Bấm "Bắt đầu" ở màn người trình bày thì game chạy ở màn chiếu.
  - Phím ← → ở màn người trình bày điều khiển giỏ ở màn chiếu.
  - Trạng thái (điểm, câu hỏi) hiện ở cả hai màn.

## Để lại cho các đợt sau

1. **Cách ly (đợt 2):** phát slide từ nguồn gốc riêng hoặc `sandbox="allow-scripts"`; chuyển `hold_media`/`freeze` sang tin nhắn (`{deck:'freeze'}`); kiểm `ipc` ở màn Sửa (slide hiện gọi được `parent.ipc`).
2. **Điện thoại:** `od.audience.send/on` qua `remote`; mỗi game có thêm trang `*.phone.html` làm tay cầm. Nối ở `slidectl::slide_event`.
3. **Kết quả:** sự kiện `od.result(...)` → màn Dữ liệu và xuất file.
4. **Xuất file:** player của bản HTML xuất ra chưa hiểu `nav`/`goto`/`state` từ od.js; PDF/PPTX chụp với `?final` nên slide phải vẽ trạng thái cuối khi `od.final`.
5. **Sẵn sàng để chụp:** đã có `html[data-od-ready]` và `od.whenReady()`. Bước chụp PDF/PPTX (crate `capture`) cần chờ thuộc tính này.
8. **Mô phỏng nặng:** WebKitGTK chạy mọi khung của một webview trong một tiến trình. Slide rất nặng có thể làm chậm cả sân khấu, nên cần đo trên máy thật. Có thể cần cờ `data-od-preload="off"` để không tải sẵn slide đó.
6. **Soạn game:** dữ liệu tách khỏi code (`<script type="application/json" data-od-data>`) và bảng sửa dữ liệu trong màn Sửa; các game mẫu trong kho học liệu.
7. **Màn Sửa:** khung sửa (`?hpedit`) vẫn coi slide như tĩnh; cần chế độ "Thử tương tác".
