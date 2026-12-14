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
4. Le workflow `Windows release` construit NSIS et publie la release signée
   avec `latest.json` sur GitHub.

## Clés de signature des applications

Le catalogue du launcher dans `src-tauri/src/applications.rs` doit utiliser la
même clé publique que le champ `plugins.updater.pubkey` du dépôt correspondant.
Après une rotation de clé, le manifeste publié est signé par la nouvelle clé :
il faut alors mettre à jour le catalogue et publier une nouvelle version du
launcher. Une clé différente provoque l’erreur « The signature was created
with a different key than the one provided » et empêche le téléchargement.

Le correctif DofusCompanion `0.1.1` synchronise les clés de CraftPlanner,
Almanax et QuestPlanner avec leurs releases signées actuelles. La clé de
BuildPlanner reste inchangée.

Le workflow de validation Windows ne signe pas les binaires. Il ne reçoit donc
pas la clé privée. La self-update ne peut être vérifiée qu’après la publication
d’une release accessible anonymement. Tant que les dépôts applicatifs sont
privés, le téléchargement anonyme des updates des apps reste indisponible ;
le launcher ne contient pas de jeton GitHub.
