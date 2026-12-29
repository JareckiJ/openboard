//! The window's text in the system's language: English, or Vietnamese from `VI`.
//! Commands, stored names, and the core's messages stay English.

use std::fmt::Display;
use std::sync::OnceLock;

use gtk4::glib;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lang {
    English,
    Vietnamese,
}

static LANG: OnceLock<Lang> = OnceLock::new();

/// Takes the system's language for the whole run; until then text is English.
pub fn init() {
    LANG.get_or_init(|| detect(glib::language_names().iter().map(|name| name.as_str())));
}

pub fn lang() -> Lang {
    #[cfg(test)]
    if let Some(lang) = tests::LANG.get() {
        return lang;
    }
    LANG.get().copied().unwrap_or(Lang::English)
}

/// The first language we have in the user's order of locale names, like `vi_VN.UTF-8`.
fn detect<'a>(names: impl IntoIterator<Item = &'a str>) -> Lang {
    names
        .into_iter()
        .find_map(|name| match name.split(['_', '.', '@']).next() {
            Some("vi") => Some(Lang::Vietnamese),
            Some("en" | "C") => Some(Lang::English),
            _ => None,
        })
        .unwrap_or(Lang::English)
}

/// The text in the current language: `tr!("Cancel")`, or `tr!("Move to {0}", name)` with values.
/// `tr!("Reset" as "status")` reads the entry `Reset|status`, for English that needs two translations.
/// Text without an entry in `VI` doesn't compile, nor does a wrong number of values.
macro_rules! tr {
    ($text:literal) => {
        $crate::l10n::pick($text, const { $crate::l10n::index($text, 0) })
    };
    ($text:literal as $context:literal) => {
        $crate::l10n::pick($text, const { $crate::l10n::index(concat!($text, "|", $context), 0) })
    };
    ($text:literal, $($value:expr),+) => {
        $crate::l10n::fill(
            $crate::l10n::pick($text, const { $crate::l10n::index($text, [$(stringify!($value)),+].len()) }),
            &[$(&$value),+],
        )
    };
}
pub(crate) use tr;

/// A count with its noun, singular only for 1: `plural!(count, "{0} project", "{0} projects")`.
/// Vietnamese uses one form for every count, so both entries carry the same text.
macro_rules! plural {
    ($count:expr, $one:literal, $other:literal) => {
        if $count == 1 { $crate::l10n::tr!($one, $count) } else { $crate::l10n::tr!($other, $count) }
    };
}
pub(crate) use plural;

pub fn pick(english: &'static str, index: usize) -> &'static str {
    match lang() {
        Lang::English => english,
        Lang::Vietnamese => VI[index].1,
    }
}

/// Puts `values` in place of `{0}`, `{1}`, and so on. Braces inside a value stay as they are.
pub fn fill(text: &str, values: &[&dyn Display]) -> String {
    let mut parts = text.split('{');
    let mut filled = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let (index, rest) = part.split_once('}').expect("a closed placeholder");
        filled += &values[index.parse::<usize>().expect("a numbered placeholder")].to_string();
        filled += rest;
    }
    filled
}

/// The place of `key` in `VI`, looked up while compiling.
pub const fn index(key: &str, values: usize) -> usize {
    let mut at = 0;
    while at < VI.len() {
        if same(VI[at].0, key) {
            assert!(placeholders(key) == values, "the values don't match the text's placeholders");
            return at;
        }
        at += 1;
    }
    panic!("add this text to VI in l10n.rs");
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut at = 0;
    while at < a.len() && at < b.len() && a[at] == b[at] {
        at += 1;
    }
    at == a.len() && at == b.len()
}

const fn placeholders(text: &str) -> usize {
    let (text, mut at, mut count) = (text.as_bytes(), 0, 0);
    while at < text.len() {
        count += (text[at] == b'{') as usize;
        at += 1;
    }
    count
}

const VI: &[(&str, &str)] = &[
    // Shared words
    ("Add", "Thêm"),
    ("Cancel", "Hủy"),
    ("Clear", "Xóa"),
    ("Apply", "Áp dụng"),
    ("Copy", "Sao chép"),
    ("Create", "Tạo"),
    ("Delete", "Xóa"),
    ("Delete…", "Xóa…"),
    ("Archive", "Lưu trữ"),
    ("Import", "Nhập"),
    ("Import…", "Nhập…"),
    ("Export", "Xuất"),
    ("Name", "Tên"),
    ("None", "Không có"),
    ("None|swimlanes", "Không có"),
    ("Open", "Mở"),
    ("Quit", "Thoát"),
    ("Release", "Giải phóng"),
    ("Remove", "Gỡ bỏ"),
    ("Rename…", "Đổi tên…"),
    ("Reset", "Đặt lại"),
    ("Reset|status", "Đã đặt lại"),
    ("Restore", "Khôi phục"),
    ("Retry", "Thử lại"),
    ("Save", "Lưu"),
    ("Saved", "Đã lưu"),
    ("Saving…", "Đang lưu…"),
    ("Search", "Tìm kiếm"),
    ("Settings", "Cài đặt"),
    ("Title", "Tiêu đề"),
    ("Today", "Hôm nay"),
    ("Tomorrow", "Ngày mai"),
    ("Pin", "Ghim"),
    ("Pin to sidebar", "Ghim vào thanh bên"),
    ("Unpin", "Bỏ ghim"),
    ("Move up", "Di chuyển lên"),
    ("Move down", "Di chuyển xuống"),
    ("Move left", "Di chuyển sang trái"),
    ("Move right", "Di chuyển sang phải"),
    ("Delete “{0}”?", "Xóa “{0}”?"),
    ("This can't be undone.", "Không thể hoàn tác việc này."),
    // Work item properties
    ("Task", "Công việc"),
    ("Feature", "Tính năng"),
    ("Improvement", "Cải tiến"),
    ("Bug", "Lỗi"),
    ("Urgent", "Khẩn cấp"),
    ("High", "Cao"),
    ("Medium", "Trung bình"),
    ("Low", "Thấp"),
    ("No priority", "Không có ưu tiên"),
    ("To Do", "Chờ xử lý"),
    ("In Progress", "Đang thực hiện"),
    ("Done", "Hoàn thành"),
    ("Status", "Trạng thái"),
    ("Type", "Loại"),
    ("Priority", "Mức ưu tiên"),
    ("Label", "Nhãn"),
    ("Labels", "Nhãn"),
    ("Module", "Mô-đun"),
    ("Modules", "Mô-đun"),
    ("Due date", "Hạn chót"),
    ("YYYY-MM-DD", "YYYY-MM-DD"),
    ("Notes", "Ghi chú"),
    ("Agent", "Tác nhân"),
    ("Working", "Đang làm việc"),
    ("Blocked", "Bị chặn"),
    ("Idle", "Không hoạt động"),
    // Colors
    ("Indigo", "Chàm"),
    ("Blue", "Xanh dương"),
    ("Teal", "Xanh ngọc"),
    ("Green", "Xanh lá"),
    ("Yellow", "Vàng"),
    ("Orange", "Cam"),
    ("Red", "Đỏ"),
    ("Pink", "Hồng"),
    ("Purple", "Tím"),
    ("Gray", "Xám"),
    ("Graphite", "Than chì"),
    // Startup and sidebar
    ("Can’t open your data", "Không thể mở dữ liệu của bạn"),
    ("Home", "Trang chủ"),
    ("Overview", "Tổng quan"),
    ("Work items", "Hạng mục công việc"),
    ("Pinned", "Đã ghim"),
    ("New work item", "Hạng mục công việc mới"),
    ("New work item|sidebar", "Hạng mục mới"),
    ("New project", "Dự án mới"),
    ("New project (Ctrl Shift N)", "Dự án mới (Ctrl Shift N)"),
    ("Settings (Ctrl ,)", "Cài đặt (Ctrl ,)"),
    // Pages
    ("Project", "Dự án"),
    ("Projects", "Dự án"),
    ("Change Icon…", "Đổi biểu tượng…"),
    ("Archived", "Đã lưu trữ"),
    ("Archived|item", "Đã lưu trữ"),
    ("Good morning", "Chào buổi sáng"),
    ("Good afternoon", "Chào buổi chiều"),
    ("Good evening", "Chào buổi tối"),
    ("Overdue", "Quá hạn"),
    ("Due this week", "Đến hạn tuần này"),
    ("In progress", "Đang thực hiện"),
    ("Nothing here.", "Không có gì ở đây."),
    ("{0} open", "{0} đang mở"),
    ("No projects yet", "Chưa có dự án nào"),
    ("A project holds a board, its modules, and its labels.", "Một dự án chứa một bảng, các mô-đun và nhãn của nó."),
    ("Progress", "Tiến độ"),
    ("{0} open, {1} done, {2} overdue", "{0} đang mở, {1} hoàn thành, {2} quá hạn"),
    ("Lanes", "Cột"),
    ("Waiting for an unfinished work item", "Đang chờ một hạng mục công việc chưa hoàn thành"),
    ("Held by {0}", "Do {0} đảm nhận"),
    ("Held by {0}, blocked", "Do {0} đảm nhận, bị chặn"),
    ("Move to {0}", "Di chuyển đến {0}"),
    ("Copy task ID", "Sao chép ID công việc"),
    ("Release from {0}", "Giải phóng khỏi {0}"),
    (
        "This can't be undone. Archive keeps it instead.",
        "Không thể hoàn tác việc này. Hãy lưu trữ để giữ lại thay vì xóa.",
    ),
    ("Lane", "Cột"),
    ("Rename lane", "Đổi tên cột"),
    ("Type: {0}", "Loại: {0}"),
    ("New lane…", "Cột mới…"),
    ("New lane", "Cột mới"),
    ("Delete the lane “{0}”?", "Xóa cột “{0}”?"),
    ("Its work items move to the backlog.", "Các hạng mục công việc của cột này sẽ chuyển về Backlog."),
    ("New task", "Công việc mới"),
    ("Task title", "Tiêu đề công việc"),
    ("Empty", "Trống"),
    ("No module", "Không có mô-đun"),
    ("No label", "Không có nhãn"),
    ("Filters", "Bộ lọc"),
    ("Clear filters", "Xóa bộ lọc"),
    ("Any", "Tất cả"),
    ("Display options", "Tùy chọn hiển thị"),
    ("Show on cards", "Hiển thị trên thẻ"),
    ("Backlog column", "Cột Backlog"),
    ("Swimlanes", "Phân làn"),
    ("Cards", "Thẻ"),
    ("Solid", "Màu đặc"),
    ("Density", "Mật độ"),
    ("Comfortable", "Thoáng"),
    ("Compact", "Gọn"),
    ("Done lanes show", "Cột hoàn thành hiển thị"),
    ("Last 7 days", "7 ngày gần nhất"),
    ("Last 30 days", "30 ngày gần nhất"),
    ("All work items", "Tất cả hạng mục công việc"),
    ("Show every work item", "Hiển thị mọi hạng mục công việc"),
    ("List", "Danh sách"),
    ("Add work item", "Thêm hạng mục"),
    ("New work item here", "Hạng mục công việc mới tại đây"),
    ("New module", "Mô-đun mới"),
    (
        "A module groups work items into a larger piece of work.",
        "Một mô-đun nhóm các hạng mục công việc thành một phần việc lớn hơn.",
    ),
    ("Show work items", "Hiển thị hạng mục công việc"),
    ("Description…", "Mô tả…"),
    ("Delete the module “{0}”?", "Xóa mô-đun “{0}”?"),
    ("Its work items stay.", "Các hạng mục công việc của nó vẫn được giữ lại."),
    ("New label", "Nhãn mới"),
    ("Rename label", "Đổi tên nhãn"),
    ("Labels mark work items across the board.", "Nhãn đánh dấu các hạng mục công việc trên toàn bảng."),
    ("{0} work item", "{0} hạng mục công việc"),
    ("{0} work items", "{0} hạng mục công việc"),
    ("Delete the label “{0}”?", "Xóa nhãn “{0}”?"),
    ("Work items lose it.", "Nhãn sẽ bị gỡ khỏi các hạng mục công việc."),
    ("No archived work items.", "Không có hạng mục công việc đã lưu trữ."),
    // Task panel
    ("Details", "Chi tiết"),
    ("History", "Lịch sử"),
    ("Links", "Liên kết"),
    ("Work item links (Ctrl L)", "Liên kết hạng mục công việc (Ctrl L)"),
    ("Close (Esc)", "Đóng (Esc)"),
    ("No labels yet. Add them on the Labels page.", "Chưa có nhãn nào. Thêm nhãn ở trang Nhãn."),
    ("Choose due date", "Chọn hạn chót"),
    ("Hand it back from {0} so another agent can claim it", "Thu hồi từ {0} để tác nhân khác có thể nhận việc"),
    ("Copy ID", "Sao chép ID"),
    ("Copy URL", "Sao chép URL"),
    ("Created  {0}", "Đã tạo  {0}"),
    ("Attachments", "Tệp đính kèm"),
    ("Add attachments", "Thêm tệp đính kèm"),
    ("Drop files here or click Add.", "Thả tệp vào đây hoặc nhấp Thêm."),
    ("Missing file · {0}", "Thiếu tệp · {0}"),
    ("Open file", "Mở tệp"),
    ("Reveal in file manager", "Hiển thị trong trình quản lý tệp"),
    ("File is missing on disk", "Tệp không còn trên đĩa"),
    ("{0} is missing on disk.", "{0} không còn trên đĩa."),
    ("Remove attachment", "Gỡ tệp đính kèm"),
    ("Remove “{0}”?", "Gỡ “{0}”?"),
    (
        "This removes the attachment from this work item and deletes OpenBoard's local copy.",
        "Việc này gỡ tệp đính kèm khỏi hạng mục công việc này và xóa bản sao cục bộ của OpenBoard.",
    ),
    (
        "The file is already missing on disk. This removes its record from this work item.",
        "Tệp đã không còn trên đĩa. Việc này gỡ bản ghi của tệp khỏi hạng mục công việc này.",
    ),
    ("Couldn't attach {0}: only local files are supported.", "Không thể đính kèm {0}: chỉ hỗ trợ tệp cục bộ."),
    ("Couldn't open file picker: {0}", "Không thể mở trình chọn tệp: {0}"),
    ("Couldn't open {0}: {1}", "Không thể mở {0}: {1}"),
    ("Couldn't reveal {0}: {1}", "Không thể hiển thị {0}: {1}"),
    ("Couldn't load attachments: {0}", "Không thể tải tệp đính kèm: {0}"),
    // History
    ("Created", "Đã tạo"),
    ("Restored", "Đã khôi phục"),
    ("Deleted", "Đã xóa"),
    ("Number", "Số"),
    ("blocks", "chặn"),
    ("relates", "liên quan đến"),
    ("evidence", "bằng chứng"),
    ("Cycle", "Chu kỳ"),
    ("Commit ID", "ID commit"),
    ("Commit date", "Ngày commit"),
    ("Outside link", "Liên kết bên ngoài"),
    ("{0} removed", "Đã gỡ {0}"),
    ("synced", "đã đồng bộ"),
    ("not applied (a newer edit won)", "không áp dụng (một chỉnh sửa mới hơn đã được giữ)"),
    ("refused", "bị từ chối"),
    ("renumbered", "đã đánh số lại"),
    // Notes editor
    ("Copy code", "Sao chép mã"),
    ("Copy the code block at the cursor (Ctrl+Shift+C)", "Sao chép khối mã tại con trỏ (Ctrl+Shift+C)"),
    ("Ctrl+click a link to open it", "Ctrl+nhấp vào liên kết để mở"),
    // Project form and menu
    ("Create a project first.", "Hãy tạo một dự án trước."),
    ("Project settings", "Cài đặt dự án"),
    ("Project Settings…", "Cài đặt dự án…"),
    ("From the name, like WEB", "Tạo từ tên, ví dụ WEB"),
    ("Key", "Khóa"),
    ("Look", "Diện mạo"),
    ("Edit Theme…", "Chỉnh sửa chủ đề…"),
    ("Archived work items", "Hạng mục công việc đã lưu trữ"),
    ("Export project…", "Xuất dự án…"),
    ("Archive project", "Lưu trữ dự án"),
    ("Delete project…", "Xóa dự án…"),
    (
        "The project and all of its work items are deleted. This can't be undone.",
        "Dự án và mọi hạng mục công việc của nó sẽ bị xóa. Không thể hoàn tác việc này.",
    ),
    // Settings
    ("Appearance", "Giao diện"),
    ("System", "Hệ thống"),
    ("Light", "Sáng"),
    ("Dark", "Tối"),
    ("Accent", "Màu nhấn"),
    ("Use the desktop's accent color", "Dùng màu nhấn của môi trường desktop"),
    ("App icon", "Biểu tượng"),
    (
        "Launchers may show the new icon only after you log in again.",
        "Trình khởi chạy có thể chỉ hiển thị biểu tượng mới sau khi bạn đăng nhập lại.",
    ),
    ("Data", "Dữ liệu"),
    ("Export everything…", "Xuất toàn bộ…"),
    ("Manage…", "Quản lý…"),
    ("Data folder", "Thư mục dữ liệu"),
    ("Backups folder", "Thư mục bản sao lưu"),
    ("Folder unavailable", "Thư mục không khả dụng"),
    ("Couldn’t open folder", "Không thể mở thư mục"),
    (
        "A JSON backup is written to Backups beside it once a day.",
        "Một bản sao lưu JSON được ghi vào thư mục Backups bên cạnh mỗi ngày một lần.",
    ),
    ("Include attachments in backups", "Bao gồm tệp đính kèm trong bản sao lưu"),
    (
        "Also copies your attached files to the Backups folder, so importing a backup brings back files you deleted. \
         The copy of a deleted file is kept until the last backup that includes it is removed.",
        "Cũng sao chép các tệp đính kèm của bạn vào thư mục Backups, để nhập bản sao lưu sẽ khôi phục cả những tệp \
         bạn đã xóa. Bản sao của tệp đã xóa được giữ cho đến khi bản sao lưu cuối cùng chứa nó bị gỡ.",
    ),
    ("Archived projects", "Dự án đã lưu trữ"),
    // Export and import
    ("Couldn't write {0}: {1}", "Không thể ghi {0}: {1}"),
    ("Couldn't read {0}: {1}", "Không thể đọc {0}: {1}"),
    ("Import this file?", "Nhập tệp này?"),
    (
        "Merge adds its items and overwrites items with the same id. Replace deletes everything here first.",
        "Gộp sẽ thêm các mục của tệp và ghi đè các mục có cùng ID. Thay thế toàn bộ sẽ xóa mọi thứ ở đây trước.",
    ),
    ("Merge", "Gộp"),
    ("Replace everything", "Thay thế toàn bộ"),
    (
        "Couldn't write a backup first, so nothing was replaced.",
        "Không thể ghi bản sao lưu trước, nên không có gì bị thay thế.",
    ),
    ("Imported {0} and {1}.", "Đã nhập {0} và {1}."),
    ("{0} project", "{0} dự án"),
    ("{0} projects", "{0} dự án"),
    ("Attached files that couldn't be found: {0}.", "Không tìm thấy các tệp đính kèm: {0}."),
    ("Some attached files couldn't be brought back: {0}", "Không thể khôi phục một số tệp đính kèm: {0}"),
    // Ctrl K
    ("Search work items, projects, and commands", "Tìm hạng mục công việc, dự án và lệnh"),
    ("Go to Home", "Về Trang chủ"),
    ("Show as Kanban", "Hiển thị dạng Kanban"),
    ("Show as List", "Hiển thị dạng Danh sách"),
    ("Hide or show the sidebar", "Ẩn hoặc hiện thanh bên"),
    ("Configure connectors…", "Cấu hình trình kết nối…"),
    // Work item links
    ("Work item links", "Liên kết hạng mục công việc"),
    ("Blocks", "Chặn"),
    ("Blocked by", "Bị chặn bởi"),
    ("Relates to", "Liên quan đến"),
    ("Evidence", "Bằng chứng"),
    ("Task ID, e.g. WEB-12", "ID công việc, ví dụ WEB-12"),
    ("URL or file path", "URL hoặc đường dẫn tệp"),
    ("Add link", "Thêm liên kết"),
    ("No links yet.", "Chưa có liên kết nào."),
    ("Open work item", "Mở hạng mục công việc"),
    ("Unlink", "Hủy liên kết"),
    ("Select a work item first.", "Hãy chọn một hạng mục công việc trước."),
    ("Select a relation.", "Hãy chọn một quan hệ."),
    ("Enter a task ID such as WEB-12.", "Nhập ID công việc, ví dụ WEB-12."),
    ("Project not found.", "Không tìm thấy dự án."),
    ("Work item not found.", "Không tìm thấy hạng mục công việc."),
    ("Linked task no longer exists.", "Công việc được liên kết không còn tồn tại."),
    // Connectors
    ("Connectors", "Trình kết nối"),
    (
        "No connectors installed. Add one with openboard connector add FOLDER.",
        "Chưa cài trình kết nối nào. Thêm một trình kết nối bằng openboard connector add FOLDER.",
    ),
    ("Enabled", "Đã bật"),
    ("Disabled", "Đã tắt"),
    ("Needs {0}", "Cần {0}"),
    ("Run now", "Chạy ngay"),
    ("Running…", "Đang chạy…"),
    ("Completed", "Đã hoàn thành"),
    ("Run failed. Check the connector log.", "Lần chạy thất bại. Hãy kiểm tra nhật ký trình kết nối."),
    ("Cannot locate OpenBoard.", "Không thể tìm thấy OpenBoard."),
    ("Configure connectors", "Cấu hình trình kết nối"),
    (
        "No connectors installed. Use openboard connector add FOLDER to install one.",
        "Chưa cài trình kết nối nào. Dùng openboard connector add FOLDER để cài một trình kết nối.",
    ),
    ("No global settings", "Không có cài đặt chung"),
    ("Use the CLI for per-project settings.", "Dùng CLI cho cài đặt theo từng dự án."),
    ("{0} (required)", "{0} (bắt buộc)"),
    ("Configure this field with the CLI.", "Cấu hình trường này bằng CLI."),
    ("A value is required.", "Cần nhập một giá trị."),
    ("This value does not match the required format.", "Giá trị này không khớp định dạng yêu cầu."),
    ("Enter secret", "Nhập khóa bí mật"),
    ("Saved · enter a replacement", "Đã lưu · nhập giá trị thay thế"),
    ("Connector settings changed. Reopen this window.", "Cài đặt trình kết nối đã thay đổi. Hãy mở lại cửa sổ này."),
    ("Saved in the owner-only fallback file.", "Đã lưu vào tệp dự phòng chỉ chủ sở hữu đọc được."),
    ("Could not save the setting.", "Không thể lưu cài đặt."),
    ("Remove the saved value for {0}?", "Gỡ giá trị đã lưu cho {0}?"),
    // Icon picker
    ("Smileys & People", "Mặt cười & Con người"),
    ("Animals & Nature", "Động vật & Thiên nhiên"),
    ("Food & Drink", "Đồ ăn & Thức uống"),
    ("Activity", "Hoạt động"),
    ("Travel & Places", "Du lịch & Địa điểm"),
    ("Objects", "Đồ vật"),
    ("Symbols", "Biểu tượng"),
    ("Flags", "Cờ"),
    ("Icon", "Biểu tượng"),
    ("Remove the icon", "Gỡ biểu tượng"),
    // Theme editor
    ("Follow the system", "Theo hệ thống"),
    ("Light sidebar", "Thanh bên sáng"),
    ("Dark sidebar", "Thanh bên tối"),
    ("Remove the selected color", "Gỡ màu đã chọn"),
    ("Add a color (up to three)", "Thêm một màu (tối đa ba màu)"),
    (
        "How strong the theme is: faint on the left, solid on the right",
        "Độ đậm của chủ đề: nhạt ở bên trái, đậm ở bên phải",
    ),
    ("Grain", "Độ hạt"),
    ("Previous colors", "Màu trước đó"),
    ("More colors", "Thêm màu"),
    ("No color", "Không màu"),
    ("Vivid", "Rực rỡ"),
    ("Pastel", "Pastel"),
    ("Neutral", "Trung tính"),
];

#[cfg(test)]
pub mod tests {
    use std::cell::Cell;

    use super::*;

    thread_local! {
        /// The language of one test, so tests in other threads keep theirs.
        pub(super) static LANG: Cell<Option<Lang>> = const { Cell::new(None) };
    }

    pub fn in_vietnamese<T>(f: impl FnOnce() -> T) -> T {
        LANG.set(Some(Lang::Vietnamese));
        let shown = f();
        LANG.set(None);
        shown
    }

    #[test]
    fn the_first_supported_language_wins() {
        let of = |names: &[&str]| detect(names.iter().copied());
        assert_eq!(of(&["vi_VN.UTF-8", "vi_VN", "vi", "C"]), Lang::Vietnamese);
        assert_eq!(of(&["vi_VN@euro", "C"]), Lang::Vietnamese);
        assert_eq!(of(&["fr_FR", "fr", "vi_VN", "en", "C"]), Lang::Vietnamese);
        assert_eq!(of(&["en_US.UTF-8", "en", "vi_VN", "C"]), Lang::English);
        assert_eq!(of(&["C", "vi"]), Lang::English);
        assert_eq!(of(&["de_DE", "vix"]), Lang::English);
        assert_eq!(of(&[]), Lang::English);
    }

    #[test]
    fn text_follows_the_language_and_its_context() {
        assert_eq!(tr!("Cancel"), "Cancel");
        assert_eq!(tr!("Reset" as "status"), "Reset");
        assert_eq!(in_vietnamese(|| tr!("Cancel")), "Hủy");
        assert_eq!(in_vietnamese(|| (tr!("Reset"), tr!("Reset" as "status"))), ("Đặt lại", "Đã đặt lại"));
    }

    #[test]
    fn fill_replaces_each_placeholder_once() {
        assert_eq!(fill("{1} of {0}", &[&"{1}", &2]), "2 of {1}");
        assert_eq!(fill("plain", &[]), "plain");
        assert_eq!(in_vietnamese(|| tr!("Delete “{0}”?", "a {0} b")), "Xóa “a {0} b”?");
    }

    #[test]
    fn counts_use_one_vietnamese_form() {
        let shown = |count: u32| plural!(count, "{0} work item", "{0} work items");
        assert_eq!([0, 1, 2].map(shown), ["0 work items", "1 work item", "2 work items"]);
        assert_eq!(
            in_vietnamese(|| [0, 1, 2].map(shown)),
            ["0 hạng mục công việc", "1 hạng mục công việc", "2 hạng mục công việc"]
        );
    }

    /// `fill` counts on the same placeholders, and menus trim or keep a closing "…" in every language.
    #[test]
    fn every_translation_keeps_placeholders_and_ellipsis() {
        for (at, (key, vietnamese)) in VI.iter().enumerate() {
            let english = key.split('|').next().unwrap();
            let holes = |text: &str| {
                let mut found: Vec<char> = text.split('{').skip(1).filter_map(|part| part.chars().next()).collect();
                found.sort();
                found
            };
            assert_eq!(holes(english), holes(vietnamese), "{key}");
            let values = vec![&"" as &dyn Display; placeholders(english)];
            fill(english, &values);
            fill(vietnamese, &values);
            assert_eq!(english.ends_with('…'), vietnamese.ends_with('…'), "{key}");
            assert!(!vietnamese.is_empty(), "{key}");
            assert!(VI[..at].iter().all(|(other, _)| other != key), "{key} is there twice");
        }
    }
}
