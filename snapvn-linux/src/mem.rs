//! Trả bộ nhớ của ảnh về hệ điều hành ngay sau mỗi lần chụp (REQ-80, REQ-123).

extern "C" {
    fn mallopt(param: i32, value: i32) -> i32;
    fn malloc_trim(pad: usize) -> i32;
}

const M_MMAP_THRESHOLD: i32 = -3;

/// Gọi một lần khi khởi động. Mặc định glibc nâng ngưỡng mmap sau khi giải phóng ảnh đầu tiên; ảnh sau
/// đó nằm trong heap của luồng phụ và không được trả lại. Đặt ngưỡng cố định thì mỗi ảnh là một vùng
/// mmap riêng, trả lại ngay khi giải phóng.
pub fn init() {
    // SAFETY: hàm của glibc, chỉ đổi cấu hình của malloc.
    unsafe { mallopt(M_MMAP_THRESHOLD, 1 << 20) };
}

/// Trả phần heap trống.
pub fn trim() {
    // SAFETY: hàm của glibc, an toàn khi gọi ở bất kỳ luồng nào.
    unsafe { malloc_trim(0) };
}
