fn main() {
    // On appelle la version la plus basique possible du build
    // sans passer d'attributs Windows pour éviter le bug de l'icône
    tauri_build::build();
}