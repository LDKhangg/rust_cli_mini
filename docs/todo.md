Ưu tiên 1: hết panic (nên làm ngay)
[X] Enter trống: agrs[0] panic khi không gõ gì. Dùng match agrs.as_slice() với mẫu [].
[X] Ctrl+D: read_line trả về Ok(0) thì break.
[ ] Thiếu argument: gõ cat, rm, cp a (thiếu đích) đều panic ở agrs[1] hoặc agrs[2]. Với slice pattern thì mỗi lệnh có một mẫu đúng (ví dụ ["cp", src, dst]), các trường hợp khác in hướng dẫn cách dùng.
[ ] entry.unwrap() trong ls: đổi sang let Ok(entry) = entry else { continue; };.
Ưu tiên 2: builtin cd (bài học giá trị nhất còn lại)
[ ] cd <thư mục>: đổi thư mục của chính process. Tìm hàm trong module env (đối xứng với current_dir). Làm xong, dấu nhắc tự cập nhật, và ls, cat tự hoạt động ở chỗ mới mà không cần sửa gì.
[ ] cd không kèm argument: về thư mục home (lấy từ biến HOME).
[ ] pwd: in thư mục hiện tại.
Ưu tiên 3: hành vi giống lệnh thật
[ ] touch: create_new báo lỗi khi file đã tồn tại. Đổi sang OpenOptions với tuỳ chọn tạo nếu chưa có và không xoá nội dung.
[ ] Nhiều argument: cat a b c, rm a b, mkdir x y. Duyệt qua agrs[1..], file nào lỗi thì in lỗi rồi làm tiếp file sau.
[ ] cat: đổi println! thành print! để không thừa dòng trống.
[ ] ls: sắp xếp theo tên (gom vào Vec rồi sort), ẩn các file bắt đầu bằng ., thêm flag -a để hiện chúng.
[ ] Thông báo lỗi thống nhất theo dạng lệnh: đường_dẫn: lỗi, ví dụ rm: a.txt: No such file or directory.
[ ] mkdir -p, rm -r (gợi ý: create_dir_all, remove_dir_all).
Ưu tiên 4: tách code cho gọn (luyện hàm, Result và ?)
[ ] main đang khá dài. Tách mỗi lệnh thành một hàm riêng, ví dụ fn cat(args: &[&str]) -> io::Result<()>. Bên trong dùng ? thay cho match/continue, rồi trong main chỉ cần một chỗ in lỗi. Đây là cách 2 trong bài match lồng nhau, và code sẽ gọn đi rất nhiều.
Tuỳ chọn: tiến gần shell thật
[ ] Chạy chương trình ngoài: lệnh không nằm trong danh sách thì thử chạy chương trình thật qua std::process::Command thay vì báo "không biết lệnh". Làm xong cái này, shell của bạn chạy được cả git status, cargo build. Đây cũng là lúc bạn tự tay làm bước "fork + exec" trong sơ đồ hôm đầu.
[ ] Tokenizer hiểu dấu nháy (cat "my notes.txt") và mở rộng ~ (mức 2–5 trong bảng các trường hợp).
[ ] Thêm echo, grep, wc, find, tree.
[ ] Lưu exit code của lệnh cuối như $?.
