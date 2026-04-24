use jni::JNIEnv;
use jni::objects::{JClass, JString};
use std::net::UdpSocket;
use std::time::Duration;
use std::process::Command; // Pour l'injection clavier

#[no_mangle]
pub extern "system" fn Java_com_cyberaudit_NativeLib_startVideoEngine<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    server_address: JString<'local>,
) {
    // 1. Récupération de l'adresse IP du serveur
    let addr: String = env.get_string(&server_address)
        .expect("Erreur : Adresse IP invalide")
        .into();

    // 2. Création du socket UDP bidirectionnel
    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(_) => return,
    };

    // Configuration du timeout pour ne pas bloquer l'envoi de la vidéo
    socket.set_read_timeout(Some(Duration::from_millis(5))).ok();

    loop {
        // --- SECTION A : ENVOI VIDÉO (Téléphone -> PC) ---
        // Ici, on envoie un entête pour dire au PC qu'une trame arrive
        let mut packet = Vec::with_capacity(1024);
        packet.extend_from_slice(b"FRAME_START");
        // Plus tard, on injectera ici les données JPEG réelles compressées
        packet.extend_from_slice(&[0u8; 500]); 

        if let Err(_) = socket.send_to(&packet, &addr) {
            std::thread::sleep(Duration::from_secs(1));
            continue;
        }

        // --- SECTION B : RÉCEPTION DES ORDRES (PC -> Téléphone) ---
        let mut buffer = [0u8; 512];
        if let Ok((size, _)) = socket.recv_from(&mut buffer) {
            let message = String::from_utf8_lossy(&buffer[..size]);

            // 1. Gestion du CLAVIER (Injection système)
            if message.starts_with("KEY:") {
                let code = message.replace("KEY:", "");
                Command::new("input").arg("keyevent").arg(code).spawn().ok();
            } 
            // 2. Gestion du TEXTE (Écriture rapide)
            else if message.starts_with("TEXT:") {
                let content = message.replace("TEXT:", "");
                Command::new("input").arg("text").arg(content).spawn().ok();
            }
            // 3. Gestion de la SOURIS (Signal vers Java)
            else if message.starts_with("CLICK:") {
                // Ici, on pourrait utiliser JNI pour appeler RemoteControlService.tap()
                // Pour l'instant, on peut aussi utiliser le shell (plus lent mais fiable)
                let coords = message.replace("CLICK:", "");
                let parts: Vec<&str> = coords.split(',').collect();
                if parts.len() == 2 {
                    Command::new("input").arg("tap").arg(parts[0]).arg(parts[1]).spawn().ok();
                }
            }
        }

        // Limite à ~30 FPS pour la fluidité
        std::thread::sleep(Duration::from_millis(30));
    }
}

#[no_mangle]
pub extern "system" fn Java_com_cyberaudit_NativeLib_sendFrame<'local>(
    mut _env: JNIEnv<'local>,
    _class: JClass<'local>,
    _pixels: jni::objects::JByteArray<'local>,
    _width: jni::sys::jint,
    _height: jni::sys::jint,
) {
    // Gardée pour compatibilité si besoin de snapshots ponctuels
}