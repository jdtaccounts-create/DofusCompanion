# Mise à jour de DofusCompanion

Le launcher vérifie le canal de mise à jour au démarrage et depuis le bouton
« Actualiser ». Les préférences sont indépendantes pour DofusCompanion,
BuildPlanner, CraftPlanner, Almanax et QuestPlanner. Elles distinguent le
téléchargement automatique de l’installation automatique.

Le téléchargement automatique, l’installation automatique et la fermeture
forcée sont désactivés par défaut. Activer « Installer automatiquement » active
aussi le téléchargement automatique. Pour le
launcher, l’installation déclenche son redémarrage. Pour une app ouverte, le
launcher attend sa fermeture et la relance après la mise à jour si elle était
ouverte. L’option facultative « Forcer la fermeture » tente d’abord une
fermeture normale, attend 5 secondes, puis force l’arrêt de l’application et de
ses sous-processus si besoin. Elle peut faire perdre des données non
enregistrées; si l’application était ouverte, elle est relancée après la mise à jour.
Elle ne s’applique pas au launcher lui-même, dont le redémarrage est géré par
son updater. La première installation de chaque app reste manuelle. Les
préférences sont conservées localement.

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

La release DofusCompanion `0.1.1`, avec son installateur signé et son manifeste
`latest.json`, a été publiée. La candidate `0.1.2` ajoute le réglage de
fermeture forcée décrit ci-dessus. Le correctif `0.1.1` synchronise les clés
de CraftPlanner, Almanax et QuestPlanner avec leurs releases signées actuelles. La clé de
BuildPlanner reste inchangée.

Le workflow de validation Windows ne signe pas les binaires. Il ne reçoit donc
pas la clé privée. L’installateur signé `v0.1.1` et le manifeste updater sont
publiés; le flux de self-update et le redémarrage doivent encore être vérifiés
sur Windows. Tant que les dépôts applicatifs restent privés, le téléchargement
anonyme de leurs mises à jour est indisponible; le launcher ne contient pas de
jeton GitHub.
