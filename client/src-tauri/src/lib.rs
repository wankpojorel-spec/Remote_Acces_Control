// Tauri commands stub for WebRTC
#[tauri::command]
async fn connect_remote(id: String) -> Result<String, String> {
    // TODO: Signaling connect, WebRTC offer
    Ok(format!("Connected to {}", id))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![connect_remote])
        .run(tauri::generate_context!())
        .expect("error");
}
