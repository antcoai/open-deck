---
name: Rà soát trước khi chiếu
group: Kiểm tra
description: Kiểm tra toàn bộ bài trước giờ trình bày: lỗi chữ, tràn khung, thiếu nguồn, mạch bài.
---
# Rà soát trước khi chiếu

Đi 5 vòng, theo thứ tự, trên TOÀN BỘ slide.
1. **Máy kiểm**: `check_deck`, sửa hết lỗi kỹ thuật.
2. **Chữ nghĩa (tiết kiệm token)**: ưu tiên `read_deck_text` + `patch_deck_text` để soát chính tả, dấu, tên riêng nhất quán, viết hoa, chấm phẩy trong số, ngày, đơn vị, chữ mẫu và `[cần điền]` còn sót. Số lặp lại có khớp; mọi số công khai có nguồn.
3. **Mắt nhìn (tối đa 1 lượt cuối nếu bật tự kiểm ảnh)**: `view_slides` chỉ kiểm bố cục các slide có nguy cơ tràn/chồng/lệch/chữ dưới 20px. Bỏ qua nếu chế độ xem ảnh đang tắt hoặc model không hỗ trợ vision.
4. **Đọc tiêu đề liền mạch**: có thành câu chuyện không? Tiêu đề nào chỉ là danh từ? Hai slide nào trùng ý?
5. **Người nghe khó tính**: câu "thì sao?", "lấy ở đâu ra?", "tôi phải làm gì?" đã được trả lời chưa?

Tự sửa ngay: lỗi chính tả rõ ràng, tràn khung, căn lề, thiếu ghi chú. KHÔNG tự sửa: số liệu, cam kết, quan điểm, thứ tự phần; chỉ báo.
Báo cáo: đã sửa gì (1–3 dòng) · cần người dùng quyết (theo số slide) · bài đã sẵn sàng chưa. Nói thật nếu chưa.
