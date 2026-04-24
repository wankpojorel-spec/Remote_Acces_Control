use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message as WsMessage};
use common::Message;
use tauri::{Emitter, State};
use tokio::sync::Mutex;
use std::sync::Arc;
use serde::{Deserialize, Serialize}; // Ajouté pour la config
use std::fs; // Ajouté pour lire le fichier

// Structure pour la configuration
#[derive(Deserialize)]
struct Config {
    server_url: String,
}

// État de l'application
struct AppState {
    tx: Arc<Mutex<Option<futures_util::stream::SplitSink<tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>, WsMessage>>>>,
}

#[tauri::command]
async fn start_session(window: tauri::Window, state: State<'_, AppState>) -> Result<(), String> {
    // --- NOUVEAU : Lecture de l'URL depuis config.json ---
    let config_data = fs::read_to_string("config.json").map_err(|_| {
        "Fichier config.json introuvable à côté de l'exécutable !".to_string()
    })?;
    
    let config: Config = serde_json::from_str(&config_data).map_err(|_| {
        "Erreur de format dans config.json".to_string()
    })?;
    
    let url = config.server_url;
    // -----------------------------------------------------

    println!("DEBUG CLIENT: Tentative de connexion sur {}", url);

    let (ws_stream, _) = connect_async(&url).await.map_err(|e| e.to_string())?;
    println!("DEBUG CLIENT: Connecté au serveur !");

    let (write, mut read) = ws_stream.split();
    
    let mut tx_guard = state.tx.lock().await;
    *tx_guard = Some(write);
    drop(tx_guard);

    while let Some(Ok(msg)) = read.next().await {
        if let WsMessage::Text(text) = msg {
            if let Ok(decoded) = serde_json::from_str::<Message>(&text) {
                match decoded {
                    Message::StreamFrame { b64 } => {
                        let _ = window.emit("stream-frame", b64);
                    },
                    _ => (),
                }
            }
        }
    }
    Ok(())
}

#[tauri::command]
async fn send_mouse_click(x: u32, y: u32, state: State<'_, AppState>) -> Result<(), String> {
    let mut tx_guard = state.tx.lock().await;
    
    if let Some(ref mut tx) = *tx_guard {
        let msg = Message::MouseClick { x, y };
        let json = serde_json::to_string(&msg).unwrap();
        
        tx.send(WsMessage::Text(json)).await.map_err(|e| e.to_string())?;
        println!("CLIC ENVOYÉ: {}, {}", x, y);
    }
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .manage(AppState { tx: Arc::new(Mutex::new(None)) })
        .invoke_handler(tauri::generate_handler![start_session, send_mouse_click])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}