# Roadmap: Kho học liệu (component cho bài giảng, từ lớp 1 tới đại học)

Ngày: 2026-12-15 · Trạng thái: bản nháp để duyệt

## 1. Mục tiêu

Giáo viên và giảng viên soạn bài trong OpenDeck có sẵn một kho component học tập: công thức, đồ thị, hình 3D, mô phỏng, bản đồ, bảng tuần hoàn… Kho phủ các cấp từ lớp 1 tới đại học và các ngành nghề. Có hai cách dùng:

- **Bấm chọn:** mở kho, lọc theo môn và cấp, chèn vào slide rồi sửa số liệu.
- **Nhờ AI:** ví dụ "làm slide định luật Ôm lớp 9 có mạch điện và đồ thị U–I". AI tìm component phù hợp trong kho, chép bố cục rồi thay nội dung.

**Thành công khi:** giáo viên soạn được một tiết có hình minh hoạ chuẩn mà không phải chụp ảnh từ chỗ khác, khi trình chiếu thì tương tác được (xoay, kéo, chạy mô phỏng), và khi xuất PDF/PPTX vẫn ra ảnh tĩnh đẹp.

**Không làm:** soạn sẵn nội dung cho từng bài của sách giáo khoa; dựng hệ thống chấm điểm hay quản lý lớp học.

**Coi là hỏng nếu:** slide cần mạng mới hiện được, công thức lỗi mà không ai biết, file xuất ra ô trắng, hoặc mỗi bộ slide nặng thêm hàng chục MB vì kèm thư viện không dùng.

## 2. Nền móng sẵn có

Hệ "slide mẫu" (`crates/ai/chuan/mau/`, `crates/ai/src/mau.rs`, `crates/app/src/ui/mau.rs`) đã có đủ khung để mở rộng:

- `mau.json` chứa id, tiêu đề, nhóm và ghi chú; mỗi mẫu có một file HTML và ảnh xem trước 640×360.
- Công cụ AI `get_standard` (kèm `mau = id`) để AI đọc mã nguồn mẫu.
- Bảng chọn mẫu trong app: lưới ảnh theo nhóm, bấm là chèn mẫu sau slide đang chọn.
- `install_assets` chép tài nguyên của khuôn vào bộ slide khi cần.

Xuất PDF/PPTX dùng Chrome chạy ẩn để chụp slide (crate `capture`/`export`), nên mọi component phải hiện xong trước khi bị chụp.

## 3. Nguyên tắc kỹ thuật

1. **Chạy offline:** thư viện đóng sẵn trong app. Khi một slide dùng thư viện nào thì chỉ chép thư viện đó vào `assets/lib/<tên>/` của bộ slide. Không dùng CDN.
2. **Khai báo bằng HTML:** component viết bằng HTML có `data-*`, ví dụ:
   - `<div class="hoc-tex" data-tex="\int_0^1 x^2dx">`
   - `<div class="hoc-graph" data-fn="sin(x)" data-x="-5,5">`
   - `<div class="hoc-mol" data-mol="ethanol">`

   Runtime chung `assets/hoc.js` nhìn thấy class nào thì nạp thư viện tương ứng (lazy). Nhờ vậy AI chỉ viết HTML và dữ liệu, không phải viết JS dài, nên ít lỗi hơn.
3. **Báo sẵn sàng:** mỗi component phát tín hiệu khi đã vẽ xong. `hoc.js` đặt `window.__hocReady` (hoặc báo qua `window.__od` của bridge). Bước chụp và xuất chờ tín hiệu này. Mô phỏng chạy liên tục thì có một "khung tĩnh" để chụp.
4. **Lỗi phải hiện ra:** công thức sai cú pháp hoặc SMILES sai thì component báo lỗi rõ ràng. `check_deck` liệt kê các lỗi đó để AI tự sửa.
5. **Giấy phép:** chỉ dùng thư viện MIT/BSD/Apache. Font dùng giấy phép OFL; font của KaTeX đạt yêu cầu này.
6. **Hợp design system:** component dùng biến màu của bộ slide (`--navy`, màu nhấn…), nên khi `apply_style` hoặc `set_theme` đổi màu thì component đổi theo.

## 4. Thư viện nền đề xuất

| Thư viện | Dùng cho | Giấy phép | Ghi chú |
|---|---|---|---|
| KaTeX + mhchem | Công thức toán, lý; phương trình hoá `\ce{}` | MIT | Nhẹ, nhanh, render đồng bộ, dễ chụp |
| JSXGraph | Đồ thị hàm số, hình học phẳng dựng hình kéo được | MIT/LGPL | Đủ cho toán phổ thông |
| three.js | Hình khối 3D, mặt cong, quỹ đạo, mạng tinh thể | MIT | Cần thử WebGL trên WebKitGTK |
| ~~3Dmol.js~~ → three.js | Phân tử 3D (bóng–que) | MIT | 3Dmol lỗi trong WebKitGTK (xem mục 10); tự dựng bóng–que bằng three.js từ dữ liệu xyz/SDF đóng gói sẵn |
| SmilesDrawer | Công thức cấu tạo 2D từ SMILES | MIT | Hoá hữu cơ |
| Matter.js | Mô phỏng cơ học 2D (va chạm, rơi, mặt phẳng nghiêng) | MIT | Dùng khi canvas tự viết không đủ |
| abcjs | Khuông nhạc, nốt nhạc, phát âm thanh | MIT | Môn Âm nhạc |
| highlight.js | Tô màu mã nguồn | BSD-3 | Tin học, CNTT |
| Bản đồ SVG/GeoJSON tự đóng gói | Bản đồ Việt Nam và thế giới | Dữ liệu Natural Earth (public domain) | Không dùng tile online |

Biểu đồ số liệu dùng `11-bieu-do-cot`/`12-bieu-do-tron` hiện có, chưa thêm thư viện chart mới.

## 5. Cấu trúc kho

```
crates/ai/chuan/hoc/
  hoc.json                 # danh mục: id, title, mon, cap[], chu_de, tags[], lib[], tuong_tac, notes, file
  toan/do-thi-ham-so.html
  hoa/phan-tu-3d.html
  ...
  anh/<id>.jpg             # ảnh xem trước
  lib/                     # thư viện đóng gói (chép vào bộ slide khi dùng)
```

- `cap` dùng các mã `TH` (lớp 1–5), `THCS` (6–9), `THPT` (10–12), `DH` (đại học), có thể ghi lớp cụ thể như `"lop": [6, 7]`.
- `mon` bám chương trình GDPT 2018 cho phổ thông, sau đó thêm khối ngành cho đại học.
- **Công cụ AI mới:** `find_component` (lọc theo môn, cấp, từ khoá; trả id + mô tả ngắn) và `get_component` (mã nguồn + cách dùng `data-*`). Danh sách dài nên không nhét hết vào `get_standard`.
- **Giao diện:** bảng chọn mẫu có thêm tab "Học liệu", lọc theo Môn × Cấp và có ô tìm kiếm.

## 6. Các giai đoạn

### Giai đoạn 0: Nền móng (làm trước, chưa có component nào)
- Thử WebGL trên WebKitGTK (cửa sổ trình chiếu) và Chrome chạy ẩn (xuất file); ghi lại máy nào không chạy và phương án dự phòng (ảnh tĩnh).
- `hoc.js`: nhận diện class, nạp lazy, tín hiệu sẵn sàng, hiện lỗi.
- Chép thư viện vào bộ slide khi dùng; xuất `.zip`/HTML mang theo thư viện.
- `hoc.json`, `find_component`, `get_component`, tab "Học liệu" có bộ lọc.
- `check_deck` báo lỗi component; selftest chụp ảnh từng component.

**Xong khi:** một component thử (công thức KaTeX) chèn được bằng tay và bằng AI, trình chiếu đúng, xuất PDF và PPTX đúng, chạy khi tắt mạng.

### Giai đoạn 1: Toán (TH → THPT), khoảng 25 component
- **Tiểu học:** trục số, phân số bằng hình tròn/thanh, bảng cửu chương, đồng hồ kim kéo được, đặt tính cộng trừ nhân chia theo cột, hình phẳng đếm ô, tiền Việt Nam.
- **THCS:** công thức và biến đổi từng bước (hiện dần), hệ trục và đồ thị bậc nhất/bậc hai, dựng hình (đường tròn, tam giác, các đường đặc biệt), định lý Pitago minh hoạ, biểu đồ thống kê.
- **THPT:** khảo sát hàm số (bảng biến thiên + đồ thị), lượng giác trên đường tròn đơn vị, hình không gian 3D (chóp, lăng trụ, trụ, nón, cầu, có khai triển và mặt cắt), vectơ, tổ hợp/xác suất (cây xác suất), tích phân là diện tích.

### Giai đoạn 2: Khoa học tự nhiên (Lý, Hoá, Sinh), khoảng 30 component
- **Vật lý:** chuyển động thẳng/ném xiên có thanh kéo vận tốc và góc, con lắc đơn/lò xo, mặt phẳng nghiêng và lực, mạch điện (ký hiệu chuẩn, U–I), quang hình (gương, thấu kính, tia sáng), sóng cơ/giao thoa, điện trường và từ trường (đường sức), hệ Mặt Trời 3D.
- **Hoá học:** phương trình phản ứng (mhchem), bảng tuần hoàn tương tác, cấu hình electron/mô hình nguyên tử, phân tử 3D, công thức cấu tạo 2D từ SMILES, mạng tinh thể 3D (NaCl, kim cương), dụng cụ thí nghiệm (SVG).
- **Sinh học:** tế bào động/thực vật có chú thích, ADN xoắn kép 3D, nguyên phân/giảm phân theo bước, bảng Punnett, chuỗi và lưới thức ăn, hệ cơ quan (SVG).
- **Khoa học tiểu học (Tự nhiên và Xã hội):** vòng tuần hoàn nước, các bộ phận của cây, thời tiết.

### Giai đoạn 3: Xã hội, ngôn ngữ, nghệ thuật, khoảng 20 component
- **Lịch sử – Địa lý:** dòng thời gian lịch sử, bản đồ Việt Nam/thế giới tô vùng và ghim điểm, biểu đồ khí hậu, lát cắt địa hình.
- **Tiếng Việt – Ngữ văn:** chữ mẫu tập viết (ô li), phân tích câu (sơ đồ thành phần), sơ đồ tư duy, thẻ từ vựng.
- **Ngoại ngữ:** flashcard, phiên âm IPA, hội thoại hai cột.
- **Âm nhạc / Mỹ thuật:** khuông nhạc phát được, bánh xe màu.

### Giai đoạn 4: Đại học và ngành nghề, khoảng 30 component
- **Toán cao cấp:** chuỗi Taylor xấp xỉ dần, giới hạn/đạo hàm (tiếp tuyến), biến đổi ma trận 2D/3D, trị riêng, trường vectơ, mặt cong z = f(x, y).
- **Xác suất – Thống kê:** phân phối (chuẩn, nhị thức) có tham số kéo được, hồi quy tuyến tính, khoảng tin cậy.
- **CNTT:** thuật toán sắp xếp/tìm kiếm chạy từng bước, cây/đồ thị/ngăn xếp, mã nguồn tô màu, mạng nơ-ron.
- **Kỹ thuật:** cổng logic/mạch số, sơ đồ khối điều khiển, bản vẽ kỹ thuật/hình chiếu, chi tiết máy 3D.
- **Kinh tế – Tài chính:** cung–cầu và điểm cân bằng, lãi kép, dòng tiền.
- **Y – Dược:** giải phẫu (cần mô hình glTF có giấy phép mở; xem giai đoạn 6), cấu trúc thuốc 3D.

### Giai đoạn 5: Tương tác lớp học
- Câu hỏi trắc nghiệm/đúng–sai ngay trên slide; học sinh trả lời bằng điện thoại qua QR (tận dụng crate `remote`/`relay` và nhánh mini-game).
- "Hiện dần" theo bước cho lời giải và mô phỏng, điều khiển bằng phím trình chiếu.

### Giai đoạn 6 (tuỳ chọn): Tạo mô hình 3D bằng AI
- Dùng dịch vụ text-to-3D (Meshy, Tripo…) để tạo mô hình glTF từ mô tả, ví dụ "quả tim người", "động cơ đốt trong". Dịch vụ trả phí và cần mạng lúc tạo; sau khi tạo, mô hình được lưu vào bộ slide nên trình chiếu vẫn offline.
- Hiển thị bằng three.js (GLTFLoader) hoặc `<model-viewer>` (Apache-2.0).
- Cần quyết định: ai trả phí, có cần duyệt nội dung không.

## 7. Cách AI dùng kho

- Thêm vào `system_prompt.txt`: khi người dùng nhắc tới môn, bài hoặc lớp, gọi `find_component` trước, ưu tiên component có sẵn, chỉ tự vẽ SVG/canvas khi không có.
- Mỗi component có `notes` gợi ý lời giảng (giống `mau.json`) để AI điền ghi chú người nói.
- Sau khi viết slide, AI gọi `view_slides` và `check_deck` để thấy lỗi render.

## 8. Đo chất lượng

- Selftest chụp ảnh mọi component trên Xvfb riêng và so với ảnh chuẩn.
- Bộ đề thử cho AI gồm khoảng 20 yêu cầu thật của giáo viên ở các cấp, chấm xem AI có chọn đúng component, render không lỗi và dữ liệu đúng hay không.
- Dung lượng: thư viện chỉ vào bộ slide khi dùng; dự kiến KaTeX ~0,5 MB, three.js ~0,7 MB, 3Dmol ~0,5 MB, JSXGraph ~0,7 MB.

## 9. Câu hỏi còn mở

1. Bám chương trình GDPT 2018 (Kết nối tri thức / Cánh diều / Chân trời sáng tạo) tới mức nào: chỉ theo môn và cấp, hay gắn tới từng bài?
2. Thứ tự ưu tiên giữa giai đoạn 1–4: làm Toán trước, hay một lát mỏng mọi môn trước để thử với giáo viên?
3. Giai đoạn 6 (3D bằng AI trả phí) có nằm trong phạm vi không?
4. Kho chỉ đóng trong app, hay đưa lên máy chủ đám mây nhóm để giáo viên chia sẻ component tự làm?

## 10. Kết quả thử giai đoạn 0 (2026-12-15)

Dựng một trang thử có đủ KaTeX + mhchem, JSXGraph (đồ thị có thanh kéo), three.js (khối chóp xoay bằng chuột), 3Dmol và SmilesDrawer, chạy offline với thư viện chép tại chỗ.

| | Chrome chạy ẩn (đường xuất PDF/PPTX) | WebKitGTK 4.1 (webview trình chiếu, Xvfb không GPU) |
|---|---|---|
| WebGL | WebGL 2.0 | WebGL 2.0 |
| KaTeX + mhchem | đúng | đúng |
| JSXGraph | đúng | đúng |
| three.js | đúng | đúng |
| 3Dmol | đúng | **lỗi** `error creating viewer: TypeError: null is not an object` |
| SmilesDrawer | đúng | đúng |
| Phân tử bóng–que tự dựng bằng three.js (~40 dòng) | — | đúng |

Kết luận: bỏ 3Dmol, phân tử dựng bằng three.js. Kích thước bản rút gọn: KaTeX 270 KB + font woff2 300 KB + mhchem 34 KB; three.js gộp sẵn OrbitControls 770 KB; JSXGraph 1 MB; SmilesDrawer 200 KB. Chưa thử trên máy thật có GPU và máy chiếu.

## 11. Trình chiếu tương tác (nền móng đã làm, xem `docs/superpowers/specs/2026-12-15-slide-tuong-tac-design.md`)

Hiện trạng: `crates/app/assets/stage.html` có lớp phủ trong suốt `#cover` (z-index 5) đè lên iframe slide; mọi cú bấm vào nó thành "slide sau" (`crates/bridge/src/stage.rs`, `boot`), phím bị bắt ở pha capture. Vì vậy slide không nhận được chuột: không kéo được thanh trượt, không xoay được hình 3D, không bấm được nút trong slide. Cửa sổ người trình bày và cửa sổ khán giả là hai webview riêng, nên tương tác ở cửa sổ này không tự hiện ở cửa sổ kia.

Đã chọn hướng C: bộ API `od.js` chỉ trao đổi bằng postMessage, slide khai kiểu `none` / `zones` / `full`, trạng thái đồng bộ giữa hai màn, sự kiện gửi về app. Component của kho học liệu xây trên `od.js`.
