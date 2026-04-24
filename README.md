# Outil d'Accès Distant Légal (RAT comme TeamViewer)

## Prérequis
- Rust 1.79+ (rustup.rs installé).
- Pour Client: Node.js/npm (pour Tauri).
- Windows (enigo, gstreamer).

## Installation
1. Ouvrez nouveau terminal dans `remote_access_tool`.
2. `rustup update`
3. `cargo build` (download deps).
4. Pour PATH: Si cargo not found, ajoutez `%USERPROFILE%\.cargo\bin` à PATH système, restart VSCode.

## Run
1. Signaling: `cd signaling_server && cargo run` (ws://localhost:8080).
2. Agent: `cd agent && cargo run` (gen ID, consent).
3. Client: `cd client && npm install && tauri dev` (TODO: impl ID input).

## Roadmap
- Ajout STUN/TURN public.
- Screen capture gstreamer VP8 RTP.
- Client canvas decode, mouse/keyboard DataChannel.
- VPS deploy signaling (e.g., Render.com Rust).

E2EE via WebRTC DTLS-SRTP. Légal: consent popup obligatoire.
