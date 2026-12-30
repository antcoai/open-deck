# Nghiên cứu: kỹ năng sâu để dựng trải nghiệm học tương tác

Ngày: 2026-12-15 · Nối tiếp `2026-12-15-kho-hoc-lieu.md` và `docs/superpowers/specs/2026-12-15-slide-tuong-tac-design.md`.

## 1. "Kỹ năng sâu" nghĩa là gì

Bản hiện tại (skill `slide-tuong-tac`, công cụ `get_interactive`) là **kho mẫu**: chọn mẫu gần nhất, chép, thay chữ. Cách này đủ để làm *ra* một slide tương tác. Nhưng chưa đủ để làm *đúng* một trải nghiệm học. Kỹ năng sâu cần thêm 5 tầng:

| Tầng | Câu hỏi nó trả lời | Hiện có |
|---|---|---|
| 1. Sư phạm | Với mục tiêu bài này, ở pha này của tiết học, hoạt động nào hợp nhất? | Chưa có |
| 2. Kiến thức môn | Công thức, đơn vị, quy ước SGK Việt Nam; hiểu lầm thường gặp; mô phỏng nào là đúng vật lý? | Chưa có |
| 3. Động cơ (engine) | Có khối để làm hoạt động đó không: kéo thả, mô phỏng, phân tử, bản đồ, điện thoại học sinh…? | 4 khối + 3 game |
| 4. Kiểm chứng | Slide có *chơi* được không: bấm đúng thì ra đúng, hai màn khớp, xuất PDF đẹp? | Chỉ kiểm vẽ xong và lỗi khối |
| 5. Vòng phản hồi | Lớp làm sai ở đâu → giáo viên thấy → bài sau sửa | `od.send` mới chỉ in ra log |

## 2. Đối chiếu sản phẩm cùng loại

- **H5P:** hơn 50 loại nội dung, nhóm theo mục đích: trình bày nội dung, kiểm tra hiểu, sắp xếp. Các loại hay gặp nhất là Course Presentation, Interactive Video, Drag and Drop, Fill in the Blanks, Image Hotspot, Timeline, Branching Scenario, Virtual Tour 360, Memory Game. ([UQ](https://elearning.uq.edu.au/guides/h5p-interactive-learning-objects/h5p-content-types), [UBC](https://wiki.ubc.ca/Documentation:H5P), [h5p.org](https://h5p.org/content-types-and-applications))
- **Nearpod:** hoạt động *cả lớp làm trên máy của mình*, gồm Drag & Drop (sắp thứ tự, phân nhóm, gắn nhãn), Draw It, Collaborate Board, Matching Pairs, Time to Climb (đua trả lời), Poll, Quiz, Open-ended. ([Nearpod](https://nearpod.com/blog/6-quick-ways-to-use-interactive-activities-in-the-classroom/), [TC Columbia](https://www.tc.columbia.edu/digitalfuturesinstitute/learning--technology/instructional-guides--resources-1/self-paced-learning-guides/interactive-lesson-ideas-using-nearpod/))
- **PhET:** mô phỏng Lý, Hoá, Sinh, Toán bằng HTML5, nhúng được bằng iframe. Các bản phát hành trước 29/03/2026 dùng CC BY 4.0. Từ 2026 điều khoản đổi (mã nguồn GPLv3/MIT, dùng thương mại phải xin phép). Vì vậy chỉ nên **nhúng có ảnh thay thế**, không đóng gói vào app trước khi đọc kỹ giấy phép. ([PhET licensing](https://phet.colorado.edu/en/licensing/html), [FAQ](https://phet.colorado.edu/el/faqs))
- **OpenDeck đã có sẵn** phần mà các sản phẩm trên thu phí: phòng trình chiếu qua QR (`remote`), đố vui điện thoại có xếp hạng (`quiz_start`, `quiz_next`, `quiz_reveal`), bình chọn, đánh giá, hỏi đáp, quay số. Hiện các phần này **chưa nối** với slide tương tác.

Kết luận đối chiếu: lợi thế của OpenDeck là **slide là HTML thật**. Mô phỏng, 3D, công thức vì vậy đẹp hơn H5P. Cộng thêm điện thoại học sinh có sẵn, OpenDeck đi được hướng Nearpod mà không cần máy chủ thuê. Phần còn thiếu nằm ở tầng 1, 2, 4, 5 và vài khối của tầng 3.

## 3. Kiến trúc kỹ năng đề xuất

Theo hướng dẫn viết skill của Anthropic: `SKILL.md` là mục lục; tài liệu chi tiết nằm trong `references/` và chỉ đọc khi cần; script trong `scripts/` thì **chạy chứ không đọc**. ([best practices](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices), [engineering post](https://www.anthropic.com/engineering/equipping-agents-for-the-real-world-with-agent-skills))

```
~/.claude/skills/slide-tuong-tac/
  SKILL.md                    quy trình 6 bước (có rồi) + bảng "đọc file nào khi nào"
  references/
    su-pham.md                ma trận chọn hoạt động: mục tiêu (Bloom) × pha tiết học (5E) → mẫu/khối
    mon-toan.md               quy ước SGK (kí hiệu, đơn vị, cách viết nghiệm), hiểu lầm thường gặp, khối hợp
    mon-ly.md  mon-hoa.md  mon-sinh.md  mon-xa-hoi.md  ngon-ngu.md
    khoi-moi.md               cách viết khối/game mới vào od.js: API od.define/od.game, quy tắc, test bắt buộc
    kich-ban-thu.md           cách viết kịch bản chơi thử (tầng 4)
  scripts/
    kho.py  cai-od.sh  kiem.py      (có rồi)
    choi-thu.py               chạy kịch bản bấm/gõ/kéo trên Chrome ẩn, so trạng thái od.state với kết quả mong đợi
    bai-hoc.py                dựng khung một tiết học 5E từ dàn ý JSON (mỗi pha một mẫu)
```

**Trợ lý AI trong app dùng chung nguồn.** Các file `references/*.md` đặt trong repo (`crates/deck/tuongtac/huong-dan/`) và nhúng vào app như kho mẫu. Công cụ `get_interactive` có thêm tham số `chu_de` (`su-pham`, `toan`, `ly`, `hoa`…). Skill của Claude Code chỉ trỏ tới các file đó, giống cách `kho.py` đang trỏ tới kho mẫu. Như vậy chỉ có một nguồn, không có hai bản lệch nhau.

### 3.1 Tầng sư phạm (`su-pham.md`)

Ma trận chọn hoạt động là phần làm cho AI "biết dạy" chứ không chỉ "biết làm slide":

| Pha (5E) | Mục tiêu | Hoạt động gợi ý |
|---|---|---|
| Khởi động | Gợi tò mò, kiểm tra kiến thức cũ | bình chọn qua điện thoại, thẻ lật, bắn bong bóng |
| Khám phá | Tự phát hiện quy luật | đồ thị kéo tham số, mô phỏng, hình 3D, ảnh điểm nóng |
| Giải thích | Chốt kiến thức | lời giải từng bước, công thức, sơ đồ hiện dần |
| Luyện tập | Vận dụng | điền đáp án, kéo thả phân loại, ghép cặp, trắc nghiệm |
| Đánh giá | Đo cả lớp | đố vui điện thoại có xếp hạng, trắc nghiệm có điểm, phiếu thoát |

Mỗi ô ghi rõ: thời lượng hợp lý, số slide, lỗi hay gặp. Ví dụ "đừng đặt game 45 giây ở pha Giải thích", "trắc nghiệm nên có phương án nhiễu dựa trên hiểu lầm thật".

### 3.2 Tầng kiến thức môn (`mon-*.md`)

Mỗi môn ghi:
- **Quy ước SGK Việt Nam:** dấu thập phân là dấu phẩy, `Δ`, `x₁; x₂`, tên chất theo IUPAC kiểu SGK mới (axit clohiđric), đơn vị SI.
- **Danh sách hiểu lầm hay gặp,** để làm phương án nhiễu. Ví dụ: vật nặng rơi nhanh hơn; nhầm khối lượng với trọng lượng; cân bằng phương trình bằng cách đổi chỉ số dưới.
- **Mô phỏng nào an toàn,** tức phương trình đúng và tham số có giới hạn hợp lý.
- **Khối hợp** với từng chương.

### 3.3 Tầng động cơ: khối mới cần có

Xếp theo giá trị cho giáo viên chia cho công làm. Mọi khối đều theo quy tắc đã có: dùng dữ liệu JSON, đồng bộ hai màn qua `od.state`, `od.final` cho khung tĩnh, tự kiểm bằng test.

| # | Khối | Dùng cho | Thư viện | Công |
|---|---|---|---|---|
| 1 | `od-drag`: kéo thả phân loại / sắp thứ tự / gắn nhãn lên ảnh | mọi môn, Nearpod và H5P đều coi là lõi | không cần | vừa |
| 2 | Nối slide với **điện thoại học sinh**: khối `od-hoi-lop` mở câu đố/bình chọn sẵn có của `remote`, kết quả về slide (`od.state`) | đánh giá cả lớp | có sẵn (`remote`) | vừa |
| 3 | `od-sim`: mô phỏng vật lý (ném xiên, mặt phẳng nghiêng, va chạm, con lắc, lò xo) có thanh kéo tham số và đồ thị đi kèm | Lý 8–12 | Matter.js (MIT) hoặc tự tích phân cho bài chuẩn SGK | lớn |
| 4 | `od-molecule`: phân tử 3D bóng-que từ công thức/toạ độ (3Dmol hỏng trong WebKitGTK, three.js chạy được) | Hoá 8–12 | three.js (có sẵn) + bảng nguyên tố | vừa |
| 5 | `od-hotspot`: ảnh có điểm bấm hiện chú thích (tế bào, bản đồ, máy móc) | Sinh, Địa, Công nghệ | không cần | nhỏ |
| 6 | `od-timeline`: dòng thời gian kéo/bấm | Sử, Văn | không cần | nhỏ |
| 7 | `od-branch`: tình huống rẽ nhánh (chọn A → slide/khung khác) | GDCD, kỹ năng sống, y khoa | không cần | nhỏ |
| 8 | `od-draw`: bảng vẽ, học sinh vẽ qua điện thoại | mọi môn | không cần + `remote` | lớn |
| 9 | `od-map`: bản đồ Việt Nam/thế giới SVG offline, tô vùng và bấm | Địa, Sử | SVG tự đóng gói (nguồn dữ liệu cần giấy phép mở) | vừa |
| 10 | Game thêm: đúng/sai nhanh, ô chữ, đua trả lời theo đội | ôn tập | không cần | nhỏ mỗi game |

### 3.4 Tầng kiểm chứng: chơi thử tự động (`choi-thu.py`)

`kiem.py` hiện chỉ biết slide *vẽ được*. Chơi thử thì kiểm slide *dạy đúng*. Mỗi mẫu trong kho và mỗi slide AI viết có một kịch bản ngắn:

```json
{ "slide": "05-trac-nghiem.html",
  "buoc": [ {"bam": ".cau:nth-child(1) button:nth-child(2)"}, {"cho": 200} ],
  "mong": { "diem": 1, "c1": "dung" },
  "hien": [".cau:nth-child(1) .ok"], "an": [".cau:nth-child(1) .no"] }
```

Script mở slide trong một khung giả làm sân khấu: gửi `play` và `role`, thay `requestAnimationFrame` bằng hẹn giờ để chạy được dưới virtual time. Sau đó nó bấm, gõ, kéo theo kịch bản, rồi so `od.state` và trạng thái hiện/ẩn với kết quả mong đợi. Phiên này đã chạy tay đúng kỹ thuật này và nó bắt được lỗi thật. Bản thứ hai mô phỏng **hai màn**: một khung `audience`, một khung `presenter`, script chuyển tin giữa hai khung để kiểm việc đồng bộ.

Trong app, chơi thử trở thành bước tự kiểm của AI (thêm bước `play_test` sau `check_deck`). Như vậy AI không nói "xong" khi trắc nghiệm còn chấm sai.

### 3.5 Tầng vòng phản hồi

- `od.send('ket-qua', …)` và kết quả đố vui trên điện thoại được lưu theo tiết học vào màn Dữ liệu sẵn có.
- Sau tiết học, AI đọc kết quả và đề xuất: "Câu 3 có 70% chọn sai đáp án B (đổi chỉ số dưới khi cân bằng) → thêm slide giải thích từng bước."
- Đây là chỗ OpenDeck khác hẳn công cụ làm slide thường. Nó cần tầng 2 (danh sách hiểu lầm) để ánh xạ đáp án sai sang hiểu lầm.

## 4. Thứ tự làm đề xuất

1. **Kỹ năng trước, khối sau.** Viết `su-pham.md` và `mon-toan.md`, `mon-ly.md`, `mon-hoa.md`; thêm `get_interactive {chu_de}`; viết `bai-hoc.py` để dựng một tiết 5E. Việc này rẻ, và AI dùng ngay được với 11 mẫu đang có.
2. **`choi-thu.py`** cùng kịch bản cho 11 mẫu, và bước tự kiểm trong app. Mọi khối làm sau đều có lưới an toàn.
3. **`od-drag`** và **nối điện thoại học sinh**: hai khoảng trống lớn nhất so với Nearpod và H5P.
4. **`od-sim`** (Lý) và **`od-molecule`** (Hoá): tận dụng lợi thế HTML thật.
5. `od-hotspot`, `od-timeline`, `od-branch`, game thêm.
6. Vòng phản hồi sau tiết học.
7. `od-draw`, `od-map`.

## 5. Câu hỏi cần người dùng quyết

1. **Đối tượng ưu tiên:** giáo viên phổ thông theo SGK mới (Kết nối tri thức / Chân trời sáng tạo / Cánh diều) hay giảng viên đại học? Câu trả lời quyết định nội dung `mon-*.md`.
2. **Học sinh có điện thoại trong lớp không?** Nếu thường không được dùng, ưu tiên hoạt động trên màn chiếu (bước 3 làm `od-drag` trước). Nếu được dùng, nối điện thoại lên trước.
3. **Nhúng PhET/GeoGebra trực tuyến** (cần mạng, giấy phép mới của PhET hạn chế dùng thương mại) hay chỉ dùng mô phỏng tự viết chạy offline?
