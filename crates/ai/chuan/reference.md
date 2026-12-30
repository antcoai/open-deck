# Danh mục design system (`assets/deck.css`)

## Khung & khối cố định
| Class | Vị trí / dùng cho |
|---|---|
| `.stage` / `.stage.dark` | Khung theo khổ của bộ (DECK.size → --sw × --sh, mặc định 1920×1080), nền sáng `--paper` / nền tối `--navy` |
| `data-nofoot` (trên `.stage`) | Bỏ chân trang tự động (bìa, cảm ơn) |
| `.kicker` | Nhãn phần, `top:84px left:140px`, chữ hoa có chấm xanh |
| `.head` | Khối tiêu đề `top:124px`, chứa `.h2` (60px) + `.lead` (26px) |
| `.body` | Vùng nội dung `left/right:140px top:330px bottom:130px` |
| `.note` | Chú thích nguồn số liệu, `bottom:86px` |
| `.foot` | Tự chèn: `DECK.footer` (không có thì `DECK.title`) + `NN / tổng` |
| `data-shared="tên"` | Khối dùng chung (header, logo, chân trang riêng…): con trực tiếp của `.stage`, **giống hệt nhau** ở mọi slide có nó. Sửa một bản thì các bản khác tự đổi theo. Không đổi/xoá thuộc tính này; muốn khối khác riêng ở một slide thì bỏ `data-shared` ở slide đó. Số trang trong khối: `<b data-page></b> / <span data-pages></span>` |

## Chữ
`.h1` 72px · `.h2` 60px (`<em>` tô màu nhấn) · `.lead` 26px · `.b28` 28px đậm · `.t-xl` 30 · `.t-lg` 25 · `.t24` `.t22` `.t-md`(21) `.t20` `.t-sm`(18) `.t-xs`(15) · `.up` chữ hoa nhỏ · `.big-num` 96px số lớn + `<small>` đơn vị · `.lbl` nhãn dưới số · `.mark` gạch chân chạy.

## Bố cục
`.row` (flex, gap 28) · `.col` · `.grid.g2/.g3/.g4/.g5` · `.center` · `.between` · `.rule` (đường kẻ 1px).

## Thành phần
| Class | Ghi chú |
|---|---|
| `.card` (`.soft`, `.flat`), `.card .top-bar` | Thẻ trắng bo 22px; `.top-bar` thanh màu trên đỉnh (đặt `background`) |
| `.ico` (`.sm` `.lg`) + màu `.c-mint .c-clay .c-gold .c-sky .c-plum .c-navy` | Ô icon bo góc; bên trong `<i data-i="...">` |
| `.pill` (`.clay .gold .sky .navy .ghost`) | Nhãn bo tròn |
| `ul.ticks > li` | Danh sách có dấu tích |
| `.stat > .v + .k` | Số liệu nhỏ (60px) |
| `.bar-track > .bar-fill style="--w:87%;--d:4"` | Thanh tiến độ chạy |
| `.browser > .bar(i,i,i,span) + .scr > img` | Khung trình duyệt cho ảnh chụp web |
| `.phone > .scr > img` | Khung điện thoại 300px |
| `.shot > img + .cap` | Ảnh bo góc có nhãn |
| `.callout` | Chú thích nổi đè lên ảnh (đặt `left/top`) |
| `.bg-grid`, `.blob.b1/.b2` | Trang trí nền (đang tắt ở bản v2, bật bằng CSS riêng nếu cần) |

## Hiệu ứng (`data-a`)
`up down left right fade zoom pop blur rise wipe`, thứ tự bằng `style="--d:N"` (mỗi bước 90ms). Vẽ nét SVG: `class="draw" style="--len:1200"`. Chuyển động liên tục: `.kb` (Ken Burns ảnh nền), `.pulse`, `.bob`, `.spin-slow`. Parallax theo chuột: `data-par="15"`.

## Icon có sẵn (`<i data-i="…">`)
map store qr search route phone shield chart check users gov clipboard tag db layers cart truck globe spark wallet bell log lock msg cube arrow award zap link monitor usercheck flag file sync eye target clock edit home pin wifi grid x refresh star handshake video mic camera heart scan translate building. Thiếu icon thì thêm path SVG 24×24 (stroke) vào `ICONS` trong `assets/deck.js`.

## Mẫu bố cục: chọn slide gần nhất rồi copy
Khuôn mẫu (`template/slides/`): `01-bia` bìa tối · `02-noi-dung` mục lục 4 phần · `03-ba-y-chinh` 3 thẻ icon · `04-so-lieu` 4 số lớn + bảng tiến độ tối · `05-cam-on` cảm ơn + liên hệ.

## Slide tương tác (`assets/od.js`)
Khi trình chiếu, slide dùng được như trang web: nút, ô nhập, thanh kéo, hình 3D, mini game. App tự chép `od.js` vào bộ khi slide nhúng nó.
- Nhúng: `<script src="../assets/od.js"></script>`, đặt sau `deck.js`.
- Kiểu tương tác: `<meta name="od-interactive" content="zones">`. Bấm vào phần tương tác thì slide xử lý, bấm chỗ trống thì sang slide. Đây là mặc định khi slide có nút hay ô nhập. Phần tự vẽ (canvas, svg) muốn nhận chuột thì gắn `data-od-tt`.
- `content="full"` dùng cho game: slide nhận hết chuột và phím, chỉ PageDown, PageUp và Esc còn điều khiển trình chiếu. Game xong thì gọi `od.next()`.
- `od.state.set(k, v)` / `od.on('state', (k, v, fromOther) => …)`: trạng thái dùng chung giữa màn người trình bày và màn chiếu. Luôn vẽ lại theo `state`.
- `od.on('enter' | 'leave' | 'step', f)`, `od.next()`, `od.prev()`, `od.goto(n)`, `od.send(name, data)` (gửi kết quả cho app; chỉ gửi khi chính người dùng thao tác).
- `od.final` là true khi chụp ảnh tĩnh hoặc xuất PDF: hiện luôn trạng thái cuối, không chờ thao tác.

### Khối web có sẵn (cần `od.js`; app tự chép thư viện vào `assets/lib/`)
- `<od-math tex="\frac{a}{b}" style="font-size:44px"></od-math>`: công thức LaTeX, phương trình hoá `\ce{2H2 + O2 -> 2H2O}`, thêm `inline` để nằm trong dòng chữ.
- `<od-graph fn="a*x^2-2; sin(x)" x="-5,5" y="-4,6" params="a:-3,3,1,0.5" points="A:1,2" style="width:900px;height:620px"></od-graph>`: đồ thị. Viết hàm bằng `+ - * / ^`, `sin cos tan sqrt abs exp ln log pi e`. Tham số có thanh kéo; điểm kéo được.
- `<od-model3d shape="pyramid|cube|box|sphere|cone|cylinder|prism|tetra|octa|torus" auto-rotate style="width:600px;height:500px"></od-model3d>`: hình 3D xoay bằng chuột. Dùng `src="../assets/x.glb"` để hiện mô hình riêng. Màu đặt bằng `color`, nền bằng `bg`.
- Đặt vị trí bằng `style="position:absolute;left:…;top:…;width:…;height:…"`. Khối có lỗi thì hiện viền đỏ, và lỗi nằm trong `od.errors`.

### Hành động không cần viết code
- `data-od-on="click: toggle #dap-an, add diem 1; hover: play .sao"`.
  - Kích hoạt: `click`, `dblclick`, `hover`, `enter`, `change`.
  - Hành động: `show`, `hide`, `toggle` SEL · `class` SEL TÊN · `play` SEL · `set` KHOÁ GIÁ_TRỊ · `add` KHOÁ SỐ · `next` · `prev` · `goto` N · `send` TÊN.
- Phần tử ẩn lúc đầu thì đặt `hidden`.
- Gắn dữ liệu:
  - `data-od-text="diem"`: hiện giá trị của khoá.
  - `data-od-if="diem>=3"` (hoặc `khoá`, `!khoá`, `khoá=giá trị`): chỉ hiện khi điều kiện đúng.
  - `data-od-bind="ten"`: ô nhập gắn với khoá.
  - `<body data-od-init='{"diem":0}'>`: giá trị khởi đầu.

### Trò chơi cả lớp: `<od-game>` (không viết code)
- Dữ liệu trong `<script type="application/json" data-od-data id="du-lieu">{…}</script>` (đặt trong `<head>`), khối `<od-game type="…" data="#du-lieu"></od-game>` chiếm cả slide trong `<section class="stage" data-nofoot>`. Slide tự là kiểu `full`.
- `type="hung-dap-an"`: `{tieuDe, thoiGian, cauHoi:[{hoi, dung, sai:[]}]}`, điều khiển bằng ← → hoặc chuột.
- `type="ghep-cap"`: `{tieuDe, cap:[["mặt A","mặt B"], …]}`, tối đa 9 cặp. Chuỗi có dấu `\` được vẽ bằng công thức (`"\\ce{H2O}"` trong JSON).
- `type="ban-bong"`: `{tieuDe, thoiGian, dung:[…], sai:[…]}`. Bấm bong bóng đúng +1, sai −1.
- Hai màn tự đồng bộ, rời slide tự dừng, xuất PDF hiện khung tĩnh, hết ván gửi kết quả về app.

### Kho slide tương tác mẫu (`get_interactive`)
Gọi `get_interactive` để xem danh sách, `get_interactive` với `id` để lấy HTML rồi chép, chỉ thay nội dung: `the-lat`, `hien-tung-buoc`, `dien-dap-an`, `trac-nghiem`, `do-thi-tham-so`, `hinh-khoi-3d`, `khoi-web`, `game-hung-dap-an`, `game-lat-the-ghep-cap`, `game-ban-bong`. Mục `khung-game` có code JS tự viết, chỉ để tham khảo.

### Kho tài nguyên theo lĩnh vực (`get_resources`, trên máy chủ OpenDeck)
Bài cho một môn cụ thể: gọi `get_resources` với `field` (Toán, Vật lý, Hoá học, Sinh học, Ngữ văn, Địa lý, Dùng chung…) và `q`. Lấy HTML bằng `id`, chép rồi chỉ thay nội dung như slide tương tác mẫu. Hình minh hoạ chuyển động trong kho dùng CSS `@keyframes`, SVG (`stroke-dashoffset`, `<animateMotion>`) và `data-od-on="click: play .cd"` để chạy lại, không cần code. Kho chưa nối hoặc không có mục hợp thì dùng `get_interactive`.

### Game tự viết (chỉ khi viết tay, có `<script>`)
- Đặt `<meta name="od-interactive" content="full">`. Nội dung trong khối JSON, tách khỏi code.
- **Chỉ chạy luật chơi khi `od.main` là true** (màn chiếu). Phát trạng thái bằng `od.state.set` khoảng 4 lần mỗi giây; màn người trình bày vẽ lại theo `od.on('state')`. Thao tác trên màn người trình bày được od.js tự chuyển sang màn chiếu.
- Dừng vòng lặp khi `od.on('leave')`, tính giờ theo giờ thật, `od.final` thì vẽ khung tĩnh, gửi kết quả bằng `od.send('ket-qua', {...})`.
- Khối riêng: `od.define(tag, thuộc_tính, vẽ, dọn)`; game riêng: `od.game('ten', (el, D, g) => …)` rồi dùng `<od-game type="ten">`. Xem `khung-game`.
