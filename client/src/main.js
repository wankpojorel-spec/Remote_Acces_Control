const { invoke } = window.__TAURI__.tauri;
const { listen } = window.__TAURI__.event;

const startBtn = document.getElementById('start-btn');
const screenImg = document.getElementById('screen-view');

// 1. Écouter les images (JPEG pour la vitesse)
async function setupStreaming() {
    await listen('stream-frame', (event) => {
        // Suppression de tout log ici pour garder la fluidité maximale
        screenImg.src = `data:image/jpeg;base64,${event.payload}`;
    });
}

// 2. Gérer le bouton "Start"
startBtn.addEventListener('click', async () => {
    try {
        console.log("Démarrage de la session...");
        await invoke('start_session');
    } catch (error) {
        console.error("Erreur lors du démarrage:", error);
        alert("Connexion échouée : " + error);
    }
});

// 3. Gérer les clics de souris (AVEC RATIO DE CORRECTION)
screenImg.addEventListener('click', (e) => {
    const rect = screenImg.getBoundingClientRect();
    
    // Calcul de la position relative (0 à 1)
    const relativeX = (e.clientX - rect.left) / rect.width;
    const relativeY = (e.clientY - rect.top) / rect.height;

    // IMPORTANT : On envoie les coordonnées relatives ou on multiplie par la résolution réelle
    // Pour l'instant, on envoie le clic précis. 
    // Si l'image est déformée, l'agent devra multiplier par sa résolution.
    
    // On simplifie pour ton test actuel :
    const x = Math.round(e.clientX - rect.left);
    const y = Math.round(e.clientY - rect.top);

    invoke('send_mouse_click', { x, y });
    // Un petit log discret pour le débogage
    console.log(`Clic : ${x}, ${y}`);
});

setupStreaming();