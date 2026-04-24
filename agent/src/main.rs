use anyhow::Result;
use common::Message;
use futures_util::{SinkExt, StreamExt};
// Ajout de GenericImageView ici pour corriger l'erreur .dimensions()
use image::{codecs::jpeg::JpegEncoder, ColorType, imageops::FilterType, DynamicImage, GenericImageView};
use rfd::MessageDialogResult;
use scrap::{Capturer, Display};
use std::io::{Cursor, ErrorKind};
use std::time::{Duration, Instant};
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message as WsMessage};
use uuid::Uuid;
use base64::{engine::general_purpose, Engine as _};
use enigo::{Enigo, MouseControllable, MouseButton};
// On garde uniquement Deserialize car l'Agent ne fait que lire la config
use serde::Deserialize;
use std::fs;

#[derive(Deserialize)]
struct Config {
    server_url: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    // 1. Chargement Config
    let config_data = fs::read_to_string("config.json").unwrap_or_else(|_| {
        r#"{"server_url": "ws://127.0.0.1:8080/ws"}"#.to_string()
    });
    let config: Config = serde_json::from_str(&config_data)?;
    let url = config.server_url;

    let id = Uuid::new_v4();
    let mut enigo = Enigo::new();

    // 2. Consentement
    let consent = rfd::MessageDialog::new()
        .set_title("Remote Access")
        .set_description("Autoriser le contrôle à distance ?")
        .show();

    if consent != MessageDialogResult::Ok { return Ok(()); }

    // 3. Connexion
    let (ws_stream, _) = connect_async(&url).await?;
    let (mut write, mut read) = ws_stream.split();
    
    let identify_msg = Message::Identify { id, role: "agent".to_string() };
    write.send(WsMessage::Text(serde_json::to_string(&identify_msg)?)).await?;

    let rt_handle = tokio::runtime::Handle::current();
    
    // --- THREAD DE CAPTURE OPTIMISÉ ---
    std::thread::spawn(move || {
        let display = Display::primary().expect("Écran non trouvé");
        let mut capturer = Capturer::new(display).expect("Capture impossible");
        let (w, h) = (capturer.width(), capturer.height());

        loop {
            let start_loop = Instant::now();

            match capturer.frame() {
                Ok(frame) => {
                    // OPTIMISATION 1 : Conversion rapide BGRA -> RGB
                    let mut rgb_frame = Vec::with_capacity(w * h * 3);
                    for chunk in frame.chunks_exact(4) {
                        rgb_frame.push(chunk[2]); // R
                        rgb_frame.push(chunk[1]); // G
                        rgb_frame.push(chunk[0]); // B
                    }

                    // OPTIMISATION 2 : Redimensionnement (Thumbnail)
                    // On réduit à 75% pour gagner énormément en poids sans perdre la lisibilité
                    let raw_img = image::ImageBuffer::<image::Rgb<u8>, _>::from_raw(w as u32, h as u32, rgb_frame).unwrap();
                    let dynamic_img = DynamicImage::ImageRgb8(raw_img);
                    let resized = dynamic_img.resize(w as u32 * 3/4, h as u32 * 3/4, FilterType::Nearest);
                    let (nw, nh) = resized.dimensions();

                    // OPTIMISATION 3 : Encodage JPEG avec qualité équilibrée
                    let mut jpeg_data = Vec::new();
                    {
                        let mut cursor = Cursor::new(&mut jpeg_data);
                        let mut encoder = JpegEncoder::new_with_quality(&mut cursor, 50); // Qualité 50 pour la fluidité
                        let _ = encoder.encode(resized.as_bytes(), nw, nh, ColorType::Rgb8);
                    }

                    let b64_string = general_purpose::STANDARD.encode(jpeg_data);
                    let stream_msg = Message::StreamFrame { b64: b64_string };
                    
                    if let Ok(json_msg) = serde_json::to_string(&stream_msg) {
                        let _ = rt_handle.block_on(async {
                            write.send(WsMessage::Text(json_msg)).await
                        });
                    }

                    // OPTIMISATION 4 : Fréquence d'image (FPS)
                    // On vise 15-20 FPS. On attend seulement le temps nécessaire.
                    let elapsed = start_loop.elapsed();
                    if elapsed < Duration::from_millis(50) {
                        std::thread::sleep(Duration::from_millis(50) - elapsed);
                    }
                }
                Err(ref e) if e.kind() == ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
    });

    // --- BOUCLE DE RÉCEPTION (CLICS RÉACTIFS) ---
    while let Some(Ok(msg)) = read.next().await {
        if let WsMessage::Text(text) = msg {
            if let Ok(decoded_msg) = serde_json::from_str::<Message>(&text) {
                match decoded_msg {
                    Message::MouseClick { x, y } => {
                        // On déplace et on clique immédiatement
                        enigo.mouse_move_to(x as i32, y as i32);
                        enigo.mouse_click(MouseButton::Left);
                    },
                    // Tu peux ajouter MouseMove ici si tu veux voir le curseur bouger
                    _ => {}
                }
            }
        }
    }
    Ok(())
}