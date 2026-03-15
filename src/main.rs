slint::include_modules!();
fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    let ui_handle = ui.as_weak();

    ui.on_getData(move || {
        let ui = ui_handle.unwrap();
        let response = match reqwest::blocking::get("https://httpbin.org/ip") {
            Ok(resp) => resp
                .text()
                .unwrap_or_else(|_| "Не удалось прочитать текст".to_string()),
            Err(err) => format!("Ошибка сети:{}", err),
        };
        ui.set_result_data(response.into());
    });
    ui.run()
}
