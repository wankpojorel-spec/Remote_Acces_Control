// On récupère les outils de Tauri v2
const { listen } = window.__TAURI__.event;
const { invoke } = window.__TAURI__.core;

async function init() {
    const statusText = document.getElementById('status');
    const imgViewer = document.getElementById('stream-viewer');

    console.log("Interface prête, écoute du flux...");

    // 1. Écoute du flux vidéo (déjà là)
    await listen('stream-frame', (event) => {
        imgViewer.src = `data:image/jpeg;base64,${event.payload}`;
        
        if(statusText.innerText !== "Statut : Flux en cours...") {
            statusText.innerText = "Statut : Flux en cours...";
        }
    });

    // 2. Gestion du clic pour la rétroaction
    imgViewer.addEventListener('click', (event) => {
        // On récupère la taille affichée de l'image
        const rect = imgViewer.getBoundingClientRect();
        
        // Calcul pour transformer le clic local en coordonnées réelles de l'écran distant
        // (Position clic - Bord image) * (Largeur réelle / Largeur affichée)
        const x = Math.round((event.clientX - rect.left) * (imgViewer.naturalWidth / rect.width));
        const y = Math.round((event.clientY - rect.top) * (imgViewer.naturalHeight / rect.height));

        console.log(`Clic détecté : x=${x}, y=${y}. Envoi à l'Agent...`);

        // Appel de la commande Rust pour envoyer le clic au serveur
        invoke('send_mouse_click', { x, y }).catch(err => {
            console.error("Erreur lors de l'envoi du clic:", err);
        });
    });
}

// Lancement de l'écouteur
init().catch(console.error);

// Ton bouton pour démarrer
document.getElementById('btn-start').addEventListener('click', async () => {
    console.log("Démarrage de la session...");
    try {
        await invoke('start_session');
    } catch (err) {
        console.error("Erreur lors de l'appel à start_session:", err);
    }
});