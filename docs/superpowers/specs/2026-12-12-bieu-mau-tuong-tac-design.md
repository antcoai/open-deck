# Biểu mẫu tương tác cho khán giả — thiết kế (đợt 1)

Ngày: 2026-12-12 · Trạng thái: đã làm (người dùng yêu cầu làm ngay, bỏ bước duyệt)

## 1. Mục đích

Diễn giả soạn sẵn các biểu mẫu (bình chọn, khảo sát, đám mây từ…), lưu cùng bộ slide, rồi mở ra cho khán giả trả lời
trên điện thoại trong lúc trình chiếu, xem kết quả trực tiếp trên màn chiếu, và giữ lại/xuất kết quả sau buổi.

Hiện trạng (đã đọc code):

- `remote::model::AudienceState` chỉ có **một** bình chọn đang chạy: 1 câu, 2–4 lựa chọn, chọn một. Tạo bằng tay trong
  popup "Tương tác" (`crates/app/src/ui/engage.rs`), mất khi tắt app, không xuất được.
- `deck.json` đã có `engage.polls` (bình chọn soạn sẵn, có `slide`) và `engage.qaPrep`, đọc bởi
  `remotectl::read_engage`. App **không có chỗ tạo/sửa** chúng.
- Đường dữ liệu điện thoại → app đã có: trang `crates/remote/assets/watch.html`, `POST /watch/vote`, snapshot qua
  `/watch/poll` (long-poll) và `/watch/events` (SSE). Relay (`remote::relay`) chuyển nguyên yêu cầu HTTP nên không cần sửa.
- Màn chiếu vẽ kết quả bằng `bridge::overlay` (`poll_html`).

## 2. Mục tiêu / không làm / tránh

**Mục tiêu đợt 1**

1. Trình quản lý biểu mẫu trong app: tạo, sửa, nhân bản, xoá, sắp thứ tự; lưu trong `deck.json`.
2. Năm loại câu: chọn một, chọn nhiều, đám mây từ, trả lời tự do, thang điểm.
3. Biểu mẫu có thể gắn vào một slide và **tự mở khi chiếu tới slide đó** (bật/tắt theo biểu mẫu).
4. Popup "Tương tác" làm lại: chọn và mở biểu mẫu, xem kết quả từng câu, điều khiển thứ tự hiện lên màn chiếu.
5. Trang điện thoại làm lại phần trả lời; màn chiếu hiện kết quả đúng kiểu từng loại câu.
6. Kết quả mỗi lần mở được lưu lại; xuất CSV và Markdown.

**Không làm trong đợt 1** (để đợt 2): quiz có đáp án đúng, đếm giờ, bảng xếp hạng, tên người chơi; câu xếp hạng;
AI tự sinh biểu mẫu (AI đang sinh `engage.polls` vẫn chạy nhờ đọc tương thích); đưa biểu mẫu vào file xuất
HTML/PDF/PPTX; nhiều biểu mẫu chạy song song.

**Tránh (dù chạy được vẫn coi là hỏng)**

- Thu thông tin cá nhân (tên, email, SĐT). Đợt 1 hoàn toàn ẩn danh.
- Câu trả lời tự do / đám mây từ hiện lên màn chiếu khi diễn giả chưa cho phép.
- Gửi bộ slide cho người khác mà lộ kết quả cũ (kết quả **không** nằm trong thư mục deck).
- Làm chậm hoặc làm hỏng Q&A, cảm xúc, bình chọn hiện có trong lúc chiếu.

## 3. Ràng buộc

- Viết trong codebase Rust (`opendeck-rs`). Giao diện, chú thích, commit bằng tiếng Việt. Chỉ dùng font Google Fonts.
- Trang điện thoại phải chạy qua LAN, Cloudflare tunnel và relay như hiện nay (đường dẫn tương đối, không thêm host).
- Mỗi lúc chỉ **một** biểu mẫu đang mở (giữ snapshot gọn, đúng thói quen trình chiếu). Q&A chạy song song như cũ.
- Giới hạn: tối đa 50 biểu mẫu/deck, 20 câu/biểu mẫu, 2–8 lựa chọn/câu, câu hỏi ≤ 200 ký tự, lựa chọn ≤ 80,
  trả lời tự do ≤ 300, mỗi từ trong đám mây ≤ 25 ký tự.

## 4. Các cách đã cân nhắc

| Cách | Mô tả | Được / mất |
|---|---|---|
| **1. Biểu mẫu trong `deck.json`, gắn vào slide (đã chọn)** | Nâng `engage.polls` thành `engage.forms`; trình quản lý trong app; tự mở theo slide | Dùng lại toàn bộ đường điện thoại ↔ app và lớp phủ; mở được bất cứ lúc nào. Phải viết trình soạn mới. |
| 2. Mỗi câu là một slide | Như Mentimeter | Trực quan nhưng đụng `edit`, `export`, `bridge`; không "chen" được vào slide khác. |
| 3. Chỉ nâng popup hiện có | Thêm loại câu + nút lưu | Nhanh nhưng không có "quản lý biểu mẫu". |

Người dùng chọn **cách 1**, phạm vi đợt 1 như mục 2 ("làm đi").

## 5. Thiết kế

### 5.1 Dữ liệu trong `deck.json`

```jsonc
"engage": {
  "qaPrep": [ ... ],            // giữ nguyên
  "forms": [
    {
      "id": "f7a2c1",           // 6 hex, ổn định, dùng làm khoá lưu kết quả
      "title": "Khảo sát mở đầu",
      "slide": 3,               // 1-based; 0 hoặc thiếu = không gắn slide
      "autoOpen": true,         // tới slide thì tự mở (chỉ khi máy chủ QR đang bật)
      "questions": [
        { "id": "q1", "type": "single",    "text": "Bạn đến từ đâu?", "options": ["Hà Nội", "TP.HCM", "Khác"] },
        { "id": "q2", "type": "multi",     "text": "Bạn quan tâm gì?", "options": ["A", "B", "C"], "maxPick": 2 },
        { "id": "q3", "type": "wordcloud", "text": "Một từ mô tả hôm nay?", "maxWords": 3 },
        { "id": "q4", "type": "text",      "text": "Góp ý cho diễn giả" },
        { "id": "q5", "type": "scale",     "text": "Mức hài lòng", "min": 1, "max": 5, "minLabel": "Tệ", "maxLabel": "Tuyệt" }
      ]
    }
  ]
}
```

- `maxPick` mặc định = số lựa chọn; `maxWords` mặc định 1 (tối đa 3); `scale` chỉ cho `min` ∈ {0,1}, `max` ∈ {5,10}.
- **Tương thích:** nếu không có `forms` mà có `polls`, mỗi `polls[i]` thành một biểu mẫu một câu `single`
  (`autoOpen: false`, id sinh từ vị trí: `p0`, `p1`…). Khi người dùng lưu trong trình quản lý, app ghi `forms`
  và **xoá** `polls`. Khoá lạ trong `engage` và trong `deck.json` được giữ nguyên khi ghi.
- Gói kiểu "Chợ số" (không có `deck.json`, chỉ `assets/config.js`): lưu vào `forms.json` cạnh đó, dạng `{"forms": [...]}`
  (quyết định khi làm: không tạo `deck.json` để khỏi đổi cách nhận dạng gói).
- Kiểu dữ liệu đặt trong crate `deck` (module mới `forms.rs`: `Form`, `FormQuestion`, `QType`, đọc/ghi/kiểm tra),
  vì là một phần của gói slide. `remote` dùng lại kiểu này (thêm phụ thuộc `remote → deck` nếu chưa có; nếu không
  muốn phụ thuộc thì đặt kiểu ở `remote::model` và `deck` chỉ đọc/ghi JSON thô — để người làm chọn, xem mục 7).

### 5.2 Trạng thái khi chạy (`remote::model`)

`AudienceState` thay `poll: Option<Poll>` bằng `run: Option<FormRun>`:

```
FormRun {
  form: Form,                 // bản chụp định nghĩa lúc mở
  run_id: String,             // 8 hex, mỗi lần mở một run_id mới
  started_at, open: bool,
  stage_q: Option<usize>,     // câu đang hiện kết quả trên màn chiếu (None = ẩn)
  answers: per câu → dữ liệu tổng hợp + danh sách thô
  responders: HashSet<voter>, // ai đã gửi ít nhất một câu
  answered: HashSet<(voter, qid)>
}
```

- **Gửi trả lời:** mỗi người trả lời mỗi câu **một lần**, không sửa (giống bình chọn hiện nay). Kiểm tra theo kiểu:
  `single` 1 chỉ số hợp lệ; `multi` 1..=maxPick chỉ số, không trùng; `wordcloud` 1..=maxWords từ, cắt trắng, gộp
  không phân biệt hoa thường và dấu cách thừa (giữ dạng viết đầu tiên để hiển thị); `text` 1..=300 ký tự;
  `scale` số nguyên trong [min,max].
- Mỗi câu trả lời thô có `id` (4 hex) để diễn giả **ẩn** từng câu (`hidden: true`) — áp dụng cho `text` và từng từ của
  `wordcloud`. Câu bị ẩn không tính vào đám mây và không bao giờ lên màn chiếu / điện thoại.
- Lệnh của diễn giả (qua `apply_cmd`, thay các lệnh `poll*`):
  `formOpen {formId}` (cũng nhận `{form: <định nghĩa>}` cho biểu mẫu nhanh), `formClose`, `formReopen`,
  `formClear` (lưu kết quả rồi bỏ), `formStage {q: số|null}`, `formStageNext`, `formStagePrev`,
  `formHide {qid, aid}` (bật/tắt ẩn).
- Mở biểu mẫu khác khi đang có biểu mẫu mở = tự `formClear` cái cũ (lưu kết quả) rồi mở cái mới.

### 5.3 Snapshot

`Snapshot.poll` được thay bằng `Snapshot.form: Option<FormView>`. Có **hai** dạng:

- **Cho diễn giả** (`/state`, app): đủ định nghĩa, tổng hợp, toàn bộ câu trả lời thô kèm `hidden`.
- **Cho khán giả** (`/watch/*`): định nghĩa câu hỏi, `open`, `stageQ`; **kết quả chỉ của câu đang `stageQ`**,
  và với `text` chỉ các câu không ẩn (tối đa 30 mới nhất); `wordcloud` chỉ 40 từ nhiều nhất không ẩn.
  Khán giả không nhận danh sách người trả lời.

`server.rs` đã có `audience_value(...)` riêng cho khán giả — lọc tại đó.

### 5.4 Máy chủ (`remote::server`)

- Thay `POST /watch/vote` bằng `POST /watch/answer`
  body `{ runId, qid, value, voterId }` → `{ok:true}` hoặc `{ok:false, error:"<tiếng Việt>"}`
  (biểu mẫu đã đóng / đã trả lời câu này / giá trị không hợp lệ / sai runId).
- Giới hạn tần suất theo IP như Q&A: tối thiểu 400 ms giữa hai lần gửi.
- `RemoteEvent::Vote` → `RemoteEvent::Answer { run_id, qid }` để app cập nhật giao diện.
- `voterId` do trang điện thoại tạo và giữ trong `localStorage` (đã có); thiếu thì dùng IP như hiện nay.

### 5.5 Lưu và xuất kết quả

- Khi `formClose`, `formClear`, mở biểu mẫu khác, đóng deck hoặc thoát app: ghi
  `<thư mục dữ liệu app>/results/<deckId>/<formId>/<YYYYMMDD-HHMMSS>-<runId>.json`
  (định nghĩa + toàn bộ câu trả lời thô, có `hidden`, có thời điểm). Ghi lại đè cùng file nếu đóng/mở lại cùng run.
  Khi làm: `<deckId>` = tên thư mục gói + băm đường dẫn (`remotectl::results_dir`), vì `RemoteDeck.id` đang rỗng.
- Không lưu gì vào thư mục deck.
- Xuất: **CSV** (UTF-8 có BOM để Excel đọc đúng tiếng Việt; mỗi dòng một người trả lời, mỗi cột một câu; `multi`
  nối bằng "; ", `wordcloud` nối bằng ", ") và **Markdown** (tóm tắt: số người, % từng lựa chọn, điểm trung bình
  thang điểm, top từ, danh sách trả lời tự do không ẩn). Hộp thoại lưu file như "Xuất danh sách Q&A" hiện nay.

### 5.6 Giao diện app

**a) Trình quản lý biểu mẫu** — màn sửa slide, thêm tab trái `LeftTab::Forms` ("Biểu mẫu") cạnh "Slide" và
"Thành phần". Tab phải giữ nguyên (Thuộc tính / AI); khi đang ở tab Biểu mẫu, vùng giữa hiện trình soạn thay cho slide.

```
┌ Slide │ Thành phần │ Biểu mẫu ┐ ┌──────────────── Khảo sát mở đầu ─────────────────┐
│ + Biểu mẫu mới               │ │ Tên  [Khảo sát mở đầu                      ]      │
│ ▸ Khảo sát mở đầu   · S3 ⚡  │ │ Gắn slide [3 ▾]   [✓] Tự mở khi tới slide        │
│   Bình chọn chủ đề  · S7     │ │                                                   │
│   Góp ý cuối buổi            │ │ 1  ◉ Chọn một     Bạn đến từ đâu?          ⧉ ✕ ↑↓ │
│                              │ │      ○ Hà Nội  ○ TP.HCM  ○ Khác   + lựa chọn     │
│ (⋯: nhân bản, xoá, ↑↓)       │ │ 2  ☁ Đám mây từ  Một từ mô tả hôm nay?  tối đa 3 │
│                              │ │ 3  ★ Thang điểm  Mức hài lòng  1–5  Tệ … Tuyệt   │
│ Kết quả đã lưu (4) ›         │ │ [+ Thêm câu ▾ Chọn một/Chọn nhiều/Đám mây/Tự do/  │
└──────────────────────────────┘ │              Thang điểm]                          │
                                 └───────────────────────────────────────────────────┘
```

- Lưu tự động vào `deck.json` (trễ ~500 ms sau thay đổi), tách khỏi hoàn tác của slide. Câu sai (thiếu chữ, < 2 lựa
  chọn) hiện viền đỏ và **không** cho mở biểu mẫu đó lúc chiếu, nhưng vẫn lưu nháp.
- "⚡" = tự mở. "Kết quả đã lưu" mở danh sách các lần chạy (ngày giờ, số người) với nút Xuất CSV / Markdown / Xoá.

**b) Popup "Tương tác" khi trình chiếu** — giữ tab "Q&A", đổi tab "Bình chọn" thành "Biểu mẫu":

```
[ Q&A (2) ] [ Biểu mẫu ]
── KHÔNG CÓ BIỂU MẪU ĐANG MỞ ──
 Slide 3 · Hiện tại   Khảo sát mở đầu (5 câu)      [▶ Mở]
 Slide 7              Bình chọn chủ đề (1 câu)     [▶ Mở]
 [+ Câu hỏi nhanh]  (soạn 1 câu chọn một như cũ, có "Lưu vào bộ slide")

── ĐANG MỞ: Khảo sát mở đầu · 18 người ──
 [◀]  Câu 2/5 · Đám mây từ  [▶]        [Hiện màn chiếu ✓]
  Một từ mô tả hôm nay?
  (bảng tổng hợp / danh sách trả lời có nút "Ẩn" từng mục)
 [Đóng nhận trả lời]  [Kết thúc & lưu]  [Xuất…]
```

**c) Trang điện thoại** (`watch.html`) — thẻ biểu mẫu thay thẻ bình chọn: tiêu đề, các câu xếp dọc, mỗi câu có nút
"Gửi" riêng (gửi xong câu nào khoá câu đó, hiện "✓ Đã gửi"). Câu đang lên màn chiếu được đánh dấu "Đang chiếu" và
cuộn tới khi `stageQ` đổi. Khi biểu mẫu đóng: "Đã đóng nhận trả lời". Ghi nhớ câu đã gửi theo `runId` trong
`localStorage` để tải lại trang vẫn đúng. Song ngữ như các chuỗi hiện có (`lang`).

**d) Màn chiếu** (`bridge::overlay`) — một thẻ kết quả cho câu `stageQ`, cùng vị trí/kiểu với thẻ bình chọn hiện nay:

- `single`/`multi`: thanh ngang % (như `poll_html`), `multi` ghi chú "chọn tối đa N".
- `wordcloud`: chữ to nhỏ theo tần suất (5 cỡ), xếp dòng giữa, màu xoay vòng theo bảng màu hiện có; không cần thuật
  toán xếp chồng phức tạp.
- `text`: lưới thẻ các câu mới nhất (tối đa 6 thẻ, xoay vòng nếu nhiều hơn).
- `scale`: cột phân bố từng mức + "Trung bình 4,2 / 5".
- Dòng nhỏ: "N người đã trả lời · mã QR" để người đến muộn vẫn vào được.

### 5.7 Tự mở theo slide

Khi slide hiện tại thay đổi trong lúc chiếu và **máy chủ QR đang bật**: nếu có biểu mẫu `autoOpen` gắn slide đó và
biểu mẫu ấy chưa được chạy trong phiên trình chiếu này → mở nó, `stageQ = Some(0)`. Đi qua slide khác **không** tự
đóng. Quay lại slide đó lần nữa không mở lại (diễn giả bấm tay nếu muốn). Biểu mẫu sai (mục 5.6a) thì bỏ qua.

## 6. Kiểm thử

- `deck`: đọc/ghi `forms`, chuyển đổi `polls` cũ, giữ khoá lạ, kiểm tra giới hạn.
- `remote::model`: từng loại câu (hợp lệ / không hợp lệ / trả lời hai lần), ẩn câu trả lời, gộp từ, lọc snapshot khán giả.
- `remote` (tests/server.rs): `POST /watch/answer` các mã lỗi, giới hạn tần suất, snapshot khán giả không lộ câu ẩn.
- `bridge::overlay`: HTML kết quả cho 5 loại (kiểm tra chuỗi, có escape).
- App: thêm bước vào `scripts/selftest-app.sh` — mở tab Biểu mẫu, tạo biểu mẫu 2 câu, chiếu, mở biểu mẫu, gửi trả
  lời bằng `curl` vào `/watch/answer`, chụp popup và màn chiếu (`MARK forms-*`). Chạy trên Xvfb riêng.

## 7. Để người làm quyết

- Đặt kiểu `Form` ở `deck` hay `remote` (mục 5.1), miễn chỉ có một định nghĩa.
- Chi tiết bố cục/màu của trình soạn, miễn theo `ui/style.rs` hiện có.
- Cách vẽ đám mây từ trên màn chiếu, miễn đọc được trên màn 16:9 từ xa.
- Thứ tự commit; mỗi phần (dữ liệu, máy chủ, điện thoại, màn chiếu, trình soạn, popup, lưu/xuất) nên là commit riêng.
