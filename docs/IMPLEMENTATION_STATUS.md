# État de l’implémentation

## Présent dans le dépôt

- Application Tauri 2 avec frontend Vue/Vite et thème clair/sombre hérité des
  tokens de `DofusCompanionUI` (commit épinglé
  `91c56a8dc7eb675af34ddf34f70c7f6c9e5dde57`).
- Catalogue du launcher pour BuildPlanner, CraftPlanner, Almanax et QuestPlanner,
  avec leurs endpoints `latest.json` et leurs clés publiques distinctes copiés
  des `tauri.conf.json` audités.
- Découverte des releases via le plugin Tauri Updater après publication des
  dépôts. Les téléchargements utilisent l’endpoint HTTPS attendu, vérifient le
  dépôt, le tag, le nom de l’installateur et la signature avec la clé propre à
  l’application.
- Vérification de la mise à jour de DofusCompanion au démarrage et depuis
  « Actualiser ». Les préférences locales distinguent téléchargement et
  installation automatiques pour le launcher et chacune des quatre apps. La
  mise à jour du launcher redémarre l’application après installation.
- Workflow de release Windows sur tag `v*` : vérifie que le tag correspond à
  la version Tauri, construit un installateur NSIS signé et crée une release
  brouillon avec `latest.json`. La clé privée dédiée au launcher est conservée
  hors du dépôt ; GitHub Actions attend le secret `TAURI_SIGNING_PRIVATE_KEY`.
- Installation NSIS utilisateur avec `/S /currentuser` (et `/UPDATE` en mise à
  jour), suivi de l’état du setup ; l’application installée est repérée dans
  les entrées Windows puis lancée via son `DisplayIcon`.
- Le launcher présente une fenêtre compacte et horizontale : raccourcis
  d’applications avec états discrets, aperçu différé au survol, paramètres de
  mise à jour, bascule jour/nuit et progression en bas de fenêtre. La liste
  d’applications est fournie par le backend.
- Les icônes et futures captures d’aperçu sont des URL pointant vers les
  fichiers du dépôt de chaque application ; aucune icône n’est copiée dans le
  dépôt du launcher. Les monogrammes et le placeholder remplacent les images
  tant que les dépôts sont privés ou que les captures ne sont pas ajoutées.
  Seuls `DcFrostPanel` et `DcAction` stables sont employés pour les matériaux
  et les actions ; les cases à cocher sont des contrôles HTML natifs.
- Pour les apps déjà installées, le launcher peut télécharger une mise à jour
  signée dans son cache. Par défaut, l’installation automatique attend que
  l’app soit fermée ; si elle était ouverte, elle est relancée après
  installation. Une préférence facultative peut tenter une fermeture normale,
  puis forcer l’arrêt de l’application et de son arbre de processus après
  5 secondes; si l’app était ouverte, elle est relancée après la mise à jour.
  Cette option peut faire perdre des données non enregistrées et est désactivée par défaut. Les
  premières installations restent manuelles. Les signatures sont vérifiées
  avant la mise en cache puis de nouveau avant installation.
- Commande read-only `get_shared_data_status`, qui lit le dossier et le
  catalogue sans créer ni modifier les données.
- Commande `run_shared_sync_engine`, qui valide/installe puis exécute le moteur
  canonique Sync 0.2.0 et transmet les lignes JSON du protocole 1 à
  l’interface. Le launcher vérifie et met à jour les données au démarrage ; le
  bouton reste disponible pour relancer la vérification à la demande.
- Workflow `.github/workflows/windows-ci.yml` ajouté : runner Windows, build
  frontend, formatage/tests Rust et bundle NSIS. Il ne publie ni release ni
  artefact. `DofusCompanionUI` doit être public ou accessible au runner pour que
  son `npm ci` résolve la dépendance Git épinglée.
- Ressource embarquée de Sync 0.2.0 copiée depuis la source GitHub BuildPlanner
  auditée. Son manifeste indique taille `4734464`, SHA-256
  `62a0b03c14b65cdeb1bf6d52481d36d950778531a75eaf832bc18fed53a2ba13`, protocole
  1, catalogue 2 et commit `ac8ebb14a4a1911b1db4767202b59c314f16701a`.

Le helper de gestion de l’engine a été repris sans modification depuis
`BuildPlanner/src-tauri/src/dofus_companion_sync.rs`. Ce n’est pas une copie du
moteur de synchronisation : il vérifie la release canonique et appelle son
binaire. À terme, ce contrat devra être pris en charge par DofusCompanion puis
les intégrations des applications migrées seront retirées après validation.

## Pas encore présent ou validé

- La bascule de visibilité GitHub : les dépôts applicatifs restent privés
  pendant le chantier, selon la décision humaine. Le launcher n’embarque pas de
  jeton ; ses endpoints seront accessibles anonymement après publication.
- BuildPlanner publie maintenant sa release stable `v0.1.4`; le dernier test
  Windows de l’utilisateur a révélé une erreur d’extraction UnityPy, corrigée
  localement pour la candidate `v0.1.5`.
- La release DofusCompanion `v0.1.1` avec son installateur signé et son
  manifeste `latest.json` a été publiée. La candidate `v0.1.2` ajoute le
  réglage facultatif de fermeture forcée et doit encore passer la CI Windows.
- La découverte et l’installation réelles des releases n’ont pas pu être
  exercées depuis Codex Cloud tant que les dépôts sont privés.
- Migration de l’engine dans un service DofusCompanion. Le binaire séparé Sync
  reste l’unique writer compatible pendant la période de transition.
- Changement des quatre dépôts d’application, de leurs releases ou de leurs
  consommateurs.
- Import de quêtes : il reste suspendu faute de registre complet de provenance
  par quête.
- `stasis-collecte` : exclu du périmètre sur décision humaine.

## Validations effectuées

- `npm install` : terminé. La dépendance privée UI est épinglée à son commit
  source ; npm a signalé que ses scripts `prepare` étaient bloqués par sa
  politique d’approbation locale, mais le package fournit déjà `dist` et le
  frontend compile.
- `git diff --check` : réussi.
- `npm run build` après la refonte compacte : réussi
  (`vue-tsc --noEmit` puis Vite, 76 modules).
- Vérification des styles : aucune couleur littérale ni valeur en `px`.
- `cargo fmt --all -- --check` et `cargo metadata --no-deps` passent pour le
  code Rust du launcher.
- `cargo check --target x86_64-pc-windows-msvc` : bloqué dans la dépendance
  native `ring`, faute de `lib.exe` (outils Visual C++ absents).
- `cargo check --target x86_64-unknown-linux-gnu` : bloqué avant le code du
  projet, car `glib-2.0` de développement n’est pas installé.
- La CI Windows de la candidate `v0.1.2` reste à exécuter. Son exécution exige
  l’accès du runner à la dépendance privée `DofusCompanionUI`.
- La self-update signée et la publication de `v0.1.1` sont en place. Le
  redémarrage Windows et la nouvelle préférence de fermeture forcée restent à
  essayer sur un poste Windows.
- Vérification scriptée du manifeste Sync : taille, SHA-256, versions de
  protocole/catalogue et commit concordent avec la ressource embarquée.
- JSON de `package.json`, de la configuration Tauri et de la capability :
  parsables.

Le backend Rust n’a pas pu être compilé dans cet environnement : le check Linux
s’arrête sur la dépendance système `glib-2.0` de Tauri, absente de l’image. Le
code spécifique Windows devra être compilé par le workflow Windows après
poussée et accès à `DofusCompanionUI`.
Les endpoints publics après bascule, les parcours d’installation/lancement,
la coordination du verrou avec les apps installées et toute revue visuelle
restent à effectuer.
