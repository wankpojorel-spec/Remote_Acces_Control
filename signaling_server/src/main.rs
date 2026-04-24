use axum::{
    extract::ws::{Message as WsMessage, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
    routing::get,
    Router,
};
use common::Message;
use futures::{SinkExt, StreamExt};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use tracing::{info, Level};
use uuid::Uuid;

// On stocke les canaux de communication (tx) associés aux IDs des clients
type Clients = Arc<Mutex<HashMap<Uuid, futures::channel::mpsc::UnboundedSender<String>>>>;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    let app_state = Clients::default();

    let app = Router::new()
        .route("/ws", get(ws_handler))
        .layer(tower_http::cors::CorsLayer::permissive())
        .with_state(app_state);

    // Écoute sur le port 8080
    let addr = "0.0.0.0:8080";
    let listener = TcpListener::bind(addr).await?;
    info!("Signaling server listening on {}", addr);

    axum::serve(listener, app).await?;
    Ok(())
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    axum::extract::State(state): axum::extract::State<Clients>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: Clients) {
    let (mut sink, mut stream) = socket.split();
    let id = Uuid::new_v4();
    info!("New client connected. ID: {}", id);

    let (tx, mut rx) = futures::channel::mpsc::unbounded();
    state.lock().unwrap().insert(id, tx);

    // Envoyer l'ID au client dès sa connexion
    let reg_msg = serde_json::to_string(&Message::Register { id }).unwrap();
    if sink.send(WsMessage::Text(reg_msg)).await.is_err() {
        return;
    }

    // Task pour envoyer les messages sortants vers le WebSocket
    let mut send_task = tokio::spawn(async move {
        while let Some(msg) = rx.next().await {
            if sink.send(WsMessage::Text(msg)).await.is_err() {
                break;
            }
        }
    });

    // Boucle pour recevoir les messages entrants
    while let Some(msg) = stream.next().await {
        if let Ok(WsMessage::Text(text)) = msg {
            if let Ok(msg) = serde_json::from_str::<Message>(&text) {
                // Ici on gère le relais
                relay_message(&state, msg).await;
            }
        }
    }

    // Nettoyage à la déconnexion
    info!("Client disconnected: {}", id);
    state.lock().unwrap().remove(&id);
    send_task.abort();
}

async fn relay_message(state: &Clients, msg: Message) {
    // On cherche à qui envoyer le message
    let (target_id, is_broadcast) = match &msg {
        Message::Offer { target_id, .. } => (Some(*target_id), false),
        Message::Answer { target_id, .. } => (Some(*target_id), false),
        Message::IceCandidate { target_id, .. } => (Some(*target_id), false),
        Message::RequestConnection { target_id } => (Some(*target_id), false),
        
        // --- MODIFICATIONS POUR LA SOURIS ---
        Message::StreamFrame { .. } => (None, true), 
        Message::MouseClick { x, y } => {
            info!("RELAIS : Clic reçu ({}, {}), diffusion à l'agent...", x, y);
            (None, true)
        },
        // -------------------------------------
        
        _ => (None, false),
    };

    let clients = state.lock().unwrap();
    
    if let Some(id) = target_id {
        // Envoi ciblé
        if let Some(tx) = clients.get(&id) {
            if let Ok(json) = serde_json::to_string(&msg) {
                let _ = tx.unbounded_send(json);
            }
        }
    } else if is_broadcast {
        // Envoi à tout le monde (Broadcast)
        if let Ok(json) = serde_json::to_string(&msg) {
            for tx in clients.values() {
                let _ = tx.unbounded_send(json.clone());
            }
        }
    }
}