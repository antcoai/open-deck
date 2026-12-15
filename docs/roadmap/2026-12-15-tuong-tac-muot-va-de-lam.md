# Nghiên cứu: tương tác mượt, không giật, và dễ làm cho người viết slide/game

Ngày: 2026-12-15 · Liên quan: `docs/superpowers/specs/2026-12-15-slide-tuong-tac-design.md`, `2026-12-15-ky-nang-sau-tuong-tac.md`.

## 1. Đo trước khi sửa

**Slide đo** gồm 300 hạt chuyển động trên canvas 1920×1080. Slide tự đếm số khung hình mỗi giây (fps) và khung chậm nhất. Hai màn gửi cho nhau dấu thời gian qua `od.state` ở 60 lần/giây và 4 lần/giây; màn nhận tính độ trễ.

**Môi trường:** Xvfb, không có GPU, 32 nhân. Chạy trong app (bản debug và release), và trong MiniBrowser (WebKitGTK 4.1 thuần) để có mức nền. Script đo ở `scratchpad/perf/` (run.sh, cpu.sh, prof.sh).

| Cấu hình | fps màn chiếu | Khung chậm nhất | CPU tiến trình giao diện `opendeck` |
|---|---|---|---|
| MiniBrowser (mức nền WebKit) | 31 | 34 ms | — |
| App, Iced vẽ bằng **wgpu** (mặc định), debug | 8–9 | 125–139 ms | ~100% (bận cả khi chưa trình chiếu) |
| App, wgpu, **release** | 9–10 | 125–140 ms | ~97% |
| App, Iced vẽ bằng **tiny-skia** (`ICED_BACKEND=tiny-skia`), release | **31** | 38–49 ms | không còn trong top |

**Độ trễ đồng bộ giữa hai màn** (tiny-skia, release): trung bình **33–41 ms**, tối đa 51–59 ms mỗi chiều. Đổi tần suất gửi từ 60 xuống 4 lần/giây gần như không đổi fps. Vậy việc gửi trạng thái không phải nguyên nhân gây giật.

### Kết luận đo

1. **Nguyên nhân giật số 1 là Iced vẽ giao diện bằng wgpu trên GPU phần mềm.** Log ghi `vulkan: No DRI3 support`, và wgpu rơi xuống lavapipe hoặc llvmpipe. Trên mỗi nhịp 16 ms (`Msg::Tick`, `app.rs` `subscription`), Iced vẽ lại cửa sổ bằng CPU. Luồng chính bị chiếm hết, nên GTK (nơi chứa webview) chỉ được chạy xen kẽ, và slide tụt từ 31 xuống 9 fps. Máy có GPU và driver chuẩn không bị. Máy ảo, máy điều khiển từ xa, máy trường học thiếu driver hay card yếu thì bị đúng như trên.
2. **Độ trễ hai màn ~35 ms** đến từ đường đi: slide → sân khấu (WASM) → IPC của wry → **chờ nhịp `tick` 16 ms** → `evaluate_script` → **chờ GTK chạy ở nhịp sau** → sân khấu màn kia → slide. Hai lần chờ nhịp tốn 16–32 ms. Với trò chơi người xem không thấy rõ. Với thao tác kéo hay vẽ trên laptop phản chiếu lên máy chiếu thì cảm nhận được.
3. **Đo từ trước (cùng ngày):** thẻ phủ có `backdrop-filter: blur` (bình chọn, QR) nằm đè lên slide đang chạy hình làm màn chiếu tụt xuống 2–18 fps. Tải ba thư viện (KaTeX, JSXGraph, three.js) mất ~3,5 giây khi vẽ bằng phần mềm.

## 2. Đề xuất cho app (mượt, không giật)

Xếp theo hiệu quả chia cho công.

| # | Việc | Hiệu quả dự kiến | Công |
|---|---|---|---|
| A1 | **Tự chọn bộ vẽ của Iced:** lúc khởi động, hỏi wgpu adapter. Nếu là GPU phần mềm (`DeviceType::Cpu`: lavapipe, llvmpipe, swiftshader) thì đặt `ICED_BACKEND=tiny-skia` trước khi Iced chạy. Thêm tuỳ chọn trong Cài đặt để ép một trong hai. | 9 → 31 fps trên máy không có GPU (đã đo) | nhỏ |
| A2 | **Chuyển thẳng tin giữa hai webview:** trong `with_ipc_handler` (chạy trên luồng GTK), tin `slide-state` / `slide-input` gọi luôn `evaluate_script` trên webview màn kia (bảng `VIEWS` cùng luồng). Iced chỉ nhận bản sao để lưu hoặc ghi log. | Bớt 16–32 ms mỗi chiều; trễ còn khoảng IPC + 1 khung | nhỏ |
| A3 | **Không chạy `Tick` 60 Hz khi không cần:** IPC đánh thức Iced bằng `Subscription` từ kênh (stream) thay vì hỏi vòng. `Tick` chỉ cho việc định kỳ (ghi chú, toast…) ở 4–10 Hz. GTK được bơm bằng nguồn glib riêng hoặc khi có sự kiện. | Giảm CPU nền và giải phóng luồng chính cho webview | vừa |
| A4 | **Thẻ phủ trên slide `full`/đang chạy hình:** bỏ `backdrop-filter`, dùng nền đặc mờ 90%. Thẻ chỉ hiện ở rìa. | Tránh tụt 2–18 fps (đã đo) | nhỏ |
| A5 | **Webview sân khấu bật tăng tốc phần cứng luôn** (WebKitGTK `HardwareAccelerationPolicy::Always` khi có GPU thật). Tự tắt DMABUF trên các driver lỗi đã biết. | Ổn định trên máy có GPU | nhỏ |
| A6 | **Màn người trình bày nhẹ hơn khi slide nặng:** `od.loop` trong vai `presenter` chạy tối đa 30 fps (hoặc 15 fps nếu slide khai `data-od-mirror="nhe"`). Khung "Slide tiếp" đã đóng băng (`final`), nên không chạy vòng lặp. | Bớt một nửa việc vẽ ở máy chạy cả hai màn | nhỏ |
| A7 | **Tải sẵn thư viện một lần mỗi buổi chiếu** vào bộ nhớ đệm của WebKit (khung ẩn nạp `katex/jsxgraph/three` khi bắt đầu chiếu nếu bộ có dùng). Đo lại trên máy thật. | Bớt ~3 giây chờ ở slide đầu tiên dùng khối | nhỏ |

**Cần đo trên máy thật trước khi chốt A3, A5, A6:** một laptop có GPU tích hợp (Intel/AMD) và một máy trường học cấu hình yếu. Bộ đo ở mục 1 dùng lại được nguyên văn.

## 3. Đề xuất cho `od.js` (người viết slide khó làm sai)

Mục tiêu: một slide viết "ngây thơ" vẫn mượt, vì SDK tự chặn các lỗi hiệu năng hay gặp.

| # | Việc | Vì sao |
|---|---|---|
| S1 | **`od.state.set` gom theo khung:** trong một khung hình, mỗi khoá chỉ gửi giá trị cuối một lần. Giá trị lớn (>8 KB) thì cảnh báo trên console. | Người viết gọi `set` trong vòng lặp 60 Hz là chuyện thường; đường IPC không nên chịu việc đó |
| S2 | **Gom `pointermove`/`wheel` khi chuyển từ màn người trình bày sang màn chiếu:** mỗi khung chỉ gửi sự kiện cuối. Phím và click vẫn gửi ngay. | Chuột di chuyển tạo 60–120 tin/giây |
| S3 | **`od.loop(fn)` dùng chung:** tự dừng khi `leave`, khi khung bị ẩn hoặc `od.final`; dt có giới hạn; tính giờ theo giờ thật; giới hạn fps theo vai (A6). `od.game` dùng nó. | Bỏ được nhóm lỗi "quên dừng vòng lặp" và "đồng hồ chạy chậm khi máy chậm" (cả hai đã gặp trong phiên này) |
| S4 | **`?od-debug`** (hoặc phím Ctrl+Shift+D khi thử): bảng nhỏ ở góc hiện fps, khung chậm nhất, số tin `state` mỗi giây và kích thước tin, vai, kiểu tương tác, lỗi khối. | Người viết thấy ngay slide nặng ở đâu, không cần công cụ ngoài |
| S5 | **`od.input`**: trạng thái phím và chuột hợp nhất (`od.input.key('ArrowLeft')`, `od.input.pointer` theo toạ độ 1920×1080). Tự đúng khi slide bị thu nhỏ hoặc thao tác chuyển từ màn kia sang. | Lỗi toạ độ chuột khi slide bị scale; ai cũng phải tự viết lại |

## 4. Đề xuất cho người làm slide/game (dễ làm)

| # | Việc | Ai dùng |
|---|---|---|
| D1 | **Sân khấu thử trên trình duyệt** (`tools/san-khau-thu.html` trong repo; skill gọi bằng `xem-thu.py <bộ> [slide]`): hai khung đặt cạnh nhau (màn chiếu, người trình bày) chuyển tin giống app, có nút: chuyển slide, đổi vai, bật `final` (xem như PDF), giả lập máy chậm (giới hạn fps), bảng `od-debug`. Không cần mở app vẫn thử được đồng bộ hai màn. | Người viết tay, Claude Code, sau này cả màn Sửa |
| D2 | **Chơi thử tự động** (`choi-thu.py`, đã nêu trong bản kỹ năng sâu): kịch bản bấm, gõ, kéo, so `od.state` với kết quả mong đợi. Chạy được cả bản hai màn trên D1. | CI, AI tự kiểm |
| D3 | **Khung dựng game mới:** `kho.py moi-game <ten>` sinh khối `od.game('ten', …)` kèm slide mẫu, JSON dữ liệu, kịch bản chơi thử, và mục trong `tuongtac.json`. Người viết chỉ điền luật chơi và hình vẽ. | Người làm game |
| D4 | **Kiểu dữ liệu cho trình soạn code:** `od.d.ts` (JSDoc/TypeScript) cho `od`, `od.state`, `od.game`, `g.*`. VS Code gợi ý được ngay. | Người viết tay |
| D5 | **Ngân sách hiệu năng** in thành bảng trong skill và chuẩn slide, kèm lint trong `kiem.py`. | Mọi người, AI |
| D6 | **Màn Sửa: chế độ "Thử tương tác"** dùng lại D1 bên trong app; bảng thuộc tính khối dựng từ `blocks.json`; bảng sửa JSON dữ liệu game. | Giáo viên không biết code |

### Ngân sách hiệu năng (D5)

| Hạng mục | Giới hạn | `kiem.py` kiểm được |
|---|---|---|
| Khung hình | ≥ 30 fps ở máy chậm; không khung nào > 50 ms | có (chạy thử ở D1) |
| `od.state` | ≤ 10 lần/giây mỗi khoá (SDK gom theo khung), mỗi tin ≤ 8 KB | có |
| Canvas | đúng 1920×1080, không nhân `devicePixelRatio` | có |
| Hiệu ứng nặng | không `backdrop-filter`/`filter: blur` lên vùng đang chạy hình; `box-shadow` lớn không đổi theo khung | có (lint CSS) |
| Ảnh | ≤ 2 MP mỗi ảnh, nén WebP/JPEG | có |
| Vòng lặp | dùng `requestAnimationFrame`/`od.loop`, không dùng `setInterval` < 50 ms | có |
| DOM trong vòng lặp | không đọc kích thước (layout) rồi ghi style xen kẽ mỗi khung | không (ghi trong hướng dẫn) |

## 5. Thứ tự làm đề xuất

1. **A1 + A2 + S1 + S2:** sửa nhỏ, hiệu quả đã đo được (9 → 31 fps; trễ bớt 16–32 ms). Kèm bộ đo ở mục 1 đưa vào repo dưới dạng slide đo (`crates/deck/tuongtac/do-hieu-nang.html`, ẩn khỏi AI) và một bước selftest in fps/độ trễ.
2. **D1 sân khấu thử + S4 `od-debug`:** người viết tự thấy và tự sửa.
3. **S3 `od.loop` + S5 `od.input` + D3 khung game + D4 kiểu dữ liệu:** làm game mới nhanh và khó sai.
4. **A4, A6, A7, D2, D5.**
5. **A3, A5:** đo trên máy thật rồi mới làm, vì động vào vòng lặp sự kiện của app.
6. **D6:** màn Sửa.

## 6. Câu hỏi còn mở

1. **Máy dạy học điển hình** là gì: laptop cá nhân có GPU tích hợp, hay máy bàn phòng học cũ / máy ảo? Câu trả lời quyết định A1 là cứu cánh hay chỉ là phòng hờ, và ngưỡng fps cần đạt.
2. **Mặc định của bộ vẽ Iced:** tự dò (A1), hay luôn dùng tiny-skia (giao diện app chủ yếu tĩnh nên CPU vẽ đủ; GPU nhường hết cho slide)? Cần đo thêm trên màn 4K.
