pub fn run() {
    suite_desktop::run("website-builder", 5172, tauri::generate_context!());
}
