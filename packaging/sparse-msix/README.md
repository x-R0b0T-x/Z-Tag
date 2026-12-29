# Z-Tag v1.0

Editeur de tags audio & pochettes **100% Rust + Tauri v2** (aucune dépendance `.NET` externe).

## Contenu du dossier
- `z-tag.exe` — Application principale (interface Fluent sombre Windows 11, EN/FR)
- `ztag_shell_ext.dll` — Extension COM Windows 11 (menu clic droit principal + infobulles au survol)
- `AppxManifest.xml` & `Assets\` — Manifeste Sparse MSIX pour le menu contextuel principal Windows 11
- `Install-Explorer.ps1` — Active le menu clic droit Windows 11, le menu classique et les infobulles au survol
- `Uninstall-Explorer.ps1` — Désinstalle intégralement l'intégration Explorateur sans laisser de traces

## Utilisation rapide
1. Lancer **`z-tag.exe`** directement (glisser-déposer des fichiers ou un dossier audio, ou utiliser les boutons en haut à droite).
2. Ou cliquer sur l'icône **⚙ (Intégration Explorateur)** dans Z-Tag → **Installer** (ou exécuter `Install-Explorer.ps1`) pour activer **Z-Tag** directement au clic droit dans Windows 11 et les **infobulles au survol** sur tous les formats audio taggables.
3. Pour désinstaller proprement : cliquer sur **Désinstaller** dans **⚙** (ou exécuter `Uninstall-Explorer.ps1`).
