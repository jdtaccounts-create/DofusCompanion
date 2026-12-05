# Mise à jour de DofusCompanion

Le launcher vérifie le canal de mise à jour au démarrage et depuis le bouton
« Actualiser ». Les préférences sont indépendantes pour DofusCompanion,
BuildPlanner, CraftPlanner, Almanax et QuestPlanner. Elles distinguent le
téléchargement automatique de l’installation automatique.

Par défaut, les deux options sont désactivées. Activer « Installer
automatiquement » active aussi le téléchargement automatique. Pour le
launcher, l’installation déclenche le redémarrage nécessaire. Pour une app
ouverte, le launcher attend qu’elle se ferme et la relance après la mise à jour
si elle était ouverte. La première installation de chaque app reste manuelle.
Les options sont conservées dans les préférences locales du launcher.

## Préparer une release

1. Ajouter le contenu de la clé privée générée au secret GitHub Actions
   `TAURI_SIGNING_PRIVATE_KEY`. La clé privée reste hors du dépôt.
2. S’assurer que GitHub Actions peut installer la dépendance Git
   `DofusCompanionUI`.
3. Créer un tag `vX.Y.Z` égal à la version de `src-tauri/tauri.conf.json`.
4. Le workflow `Windows release` construit NSIS et crée une release brouillon
   contenant `latest.json`. Relire puis publier cette release pour rendre le
   canal de mise à jour accessible.

Le workflow de validation Windows ne signe pas les binaires. Il ne reçoit donc
pas la clé privée. La self-update ne peut être vérifiée qu’après la publication
d’une release accessible anonymement. Tant que les dépôts applicatifs sont
privés, le téléchargement anonyme des updates des apps reste indisponible ;
le launcher ne contient pas de jeton GitHub.
