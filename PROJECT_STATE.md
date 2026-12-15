# État du projet

Mis à jour le 15 décembre 2026 dans Codex Cloud. La dernière release stable
publiée est `v0.1.3`, issue du commit
`e000159b79f2185ac097253a5f8ee7ec8c799474` sur la branche
`codex/fix-launcher-signature-keys` du dépôt `DofusCompanion`; le workflow de
publication Windows `49520646875` a réussi. La release `v0.1.2` la précède.
Les branches principales et la visibilité des dépôts ne sont pas modifiées. Les
autres branches de revue sont listées dans
[`docs/GITHUB_REVIEW.md`](docs/GITHUB_REVIEW.md).

## Résultat de la migration locale

DofusCompanion fournit maintenant le launcher des quatre applications
BuildPlanner, CraftPlanner, Almanax et QuestPlanner. Il est propriétaire du
catalogue et des images communs dans `%LOCALAPPDATA%\DofusCompanionData`.
Chaque application consommatrice lit ces fichiers sans les écrire ni les
supprimer et attend la fin d’une opération signalée par `sync.lock`.

Le moteur canonique DofusCompanionSync 0.2.0 est conservé comme unique moteur de
synchronisation. Le launcher orchestre son exécution via le protocole 1 ; ses
consommateurs n’embarquent plus leur propre moteur. Le helper de téléchargement,
d’installation et de validation du moteur conserve le contenu audité de
BuildPlanner (SHA-256
`a6a227043e80b599edd2f5789bd2664f2c08b45b5a361262d9090e663a222138`). Les
données communes et les données locales propres aux applications sont ainsi
séparées, sans supprimer les anciens fichiers de préférences BuildPlanner.

- **BuildPlanner** lit le catalogue et les images en lecture seule. Les
  préférences du simulateur vont dans son IndexedDB locale ; les anciennes
  préférences communes sont copiées par lecture seule, sans effacement.
- **CraftPlanner** lit le catalogue et les images en lecture seule. Plans,
  thème, règles curatées et métadonnées de tri restent propres à l’application.
- **Almanax** lit le catalogue et les images en lecture seule. Ses données
  Almanax, son cache daté et ses préférences restent locaux ; son accès
  Dofusdude aux offrandes est conservé.
- **QuestPlanner** lit le catalogue et les images en lecture seule. Ses quêtes,
  succès, catégories et exclusions restent propres à l’application. Aucun
  fichier de données de quêtes n’a été modifié et l’import reste suspendu
  jusqu’à la documentation d’une source de vérité pour chaque quête.

L’interface du launcher utilise les primitives stables de `DofusCompanionUI`.
La fenêtre est maintenant compacte et horizontale : raccourcis d’applications,
états discrets, aperçu différé, paramètres, bascule jour/nuit et barre de
progression. Les icônes et les captures futures pointent vers les dépôts des
apps au lieu d’être copiées dans le launcher. Les préférences règlent le
téléchargement et l’installation automatiques, indépendamment pour les quatre
apps et pour DofusCompanion lui-même. Par défaut, une app ouverte n’est pas
forcée à quitter : le launcher attend sa fermeture et la relance si elle était
en cours. La nouvelle préférence « Forcer la fermeture » tente d’abord une
fermeture normale, puis force l’arrêt de l’application et de ses
sous-processus après 5 secondes; elle avertit que les données non enregistrées
peuvent être perdues. Si l’application était ouverte, elle est relancée après la mise à jour. Le
launcher redémarre automatiquement après sa propre mise à jour. Les premières
installations restent manuelles.

Le launcher vérifie l’URL GitHub attendue et la signature Tauri avant de lancer
un installateur. Les changements d’application sont coordonnés par le verrou
commun. DofusCompanion peut aussi télécharger et installer sa propre mise à
jour signée, puis redémarrer selon les préférences. L’installateur signé et le
manifeste updater `v0.1.3` sont publiés. Le parcours de self-update reste à
vérifier sur Windows. Cette version rend la lecture du verrou tolérante aux
anciens noms de champs `snake_case` et au champ `startedAt` absent; BuildPlanner
`v0.1.10` écrit désormais les noms canoniques `camelCase`. La clé privée reste
hors du dépôt.

## Workflows Windows

Un workflow GitHub Actions Windows est présent dans DofusCompanion et chacun
des quatre dépôts consommateurs. Celui du launcher construit le frontend,
formate et teste le code Rust, puis construit un installateur NSIS local sans
étape d’upload ou de publication. Les workflows des consommateurs construisent
le frontend, vérifient le format Rust et compilent le binaire Windows sans
créer de paquet ; celui de BuildPlanner n’exécute pas la suite navigateur.
Le workflow `.github/workflows/release.yml` publie sur tag `v*` une release
Windows signée avec `latest.json`. La release `v0.1.2` a été publiée le 15
décembre 2026 avec son installateur et son manifeste signé. La release `v0.1.3`
a été publiée le 15 décembre 2026; son workflow Windows `49520646875` a réussi
et a publié l'installateur NSIS signé, sa signature et `latest.json`.

La pull request brouillon du launcher déclenche le workflow Windows. Les
workflows savent utiliser le secret Actions DOFUSCOMPANION_UI_READ_TOKEN pour
accéder au dépôt privé via HTTPS, puis retirent la règle d’authentification
temporaire après npm ci. Sans ce secret, le précontrôle affiche comment le
configurer. Le jeton doit avoir seulement Contents: Read sur DofusCompanionUI,
et le même secret doit être ajouté dans DofusCompanion, BuildPlanner,
CraftPlanner, Almanax et QuestPlanner. Le manifest du launcher reste épinglé à
l’API UI stable 91c56a8. Une release signée exige aussi
TAURI_SIGNING_PRIVATE_KEY; le secret a permis la publication de `v0.1.1`.
Les dépôts applicatifs sont destinés à devenir publics une fois le chantier
terminé ; aucun changement de visibilité n’est effectué ici. Les endpoints
GitHub publics du launcher ne demanderont alors pas de jeton.

## Vérifications et limites

- **DofusCompanion :** pour `v0.1.2`, le build frontend, `cargo fmt --check`,
  Cargo metadata,
  la configuration Tauri et `git diff --check` passent. Le check Linux s’arrête
  sur la bibliothèque système `glib-2.0`, absente de l’image Cloud ; le code
  Windows n’a pas été compilé ici. Les commandes Tauri, le setup et les
  comportements runtime restent à vérifier sur un runner Windows.
- **Publication `v0.1.3` :** le workflow Windows release `49520646875` passe et
  publie l'installateur signé et `latest.json`. L'auto-mise-à-jour et la lecture
  du verrou doivent encore être vérifiées sur le PC de l'utilisateur.
- **BuildPlanner :** `npm run build`, le contrat ciblé de stockage (4/4), une
  suite ciblée historique (11/11), `rustfmt --check`, `cargo metadata
  --no-deps`, UI strict, frontières UI et `git diff --check` passent. La suite
  complète n’est pas validée : plusieurs tests navigateur ont requis Edge
  Windows absent et un endpoint de fixture a retourné 404 avant l’interruption
  du run. Le check Windows MSVC local s’arrête dans `ring`, faute de `lib.exe`.
- **CraftPlanner :** `npm test` passe (11/11), ainsi que le build frontend,
  `rustfmt`, Cargo metadata et `git diff --check`. Le check Windows MSVC local
  est bloqué par `lib.exe` manquant.
- **Almanax :** le build frontend, `cargo fmt`, Cargo metadata, les vérifications
  de scripts et `git diff --check` passent. Le smoke test exige Edge Windows.
  Le check Windows MSVC local est bloqué dans `ring` par `lib.exe` manquant.
- **QuestPlanner :** le build frontend, les vérifications de syntaxe des
  scripts, `cargo fmt`, Cargo metadata, configuration Tauri et
  `git diff --check` passent. Le smoke visuel exige Edge Windows et un catalogue
  partagé complet. Le check Windows MSVC local est bloqué dans `ring` par
  `lib.exe` manquant.
- Aucune revue visuelle humaine des écrans d’attente modifiés n’est revendiquée.
  Plusieurs bundles frontend dépassent le seuil d’avertissement de Vite.
- Les worktrees de migration sont sous `/workspace/*-launcher-migration`. Les
  clones d’audit sous `/workspace/audit/` restent intacts ; le checkout Windows
  local de BuildPlanner n’est pas présent dans Codex Cloud. L’ancien remote
  Stasis indiqué dans l’audit renvoie maintenant « Repository not found » ;
  son clone local est un instantané historique hors périmètre.

Les dépôts audités et leurs commits de référence sont détaillés dans
[`docs/REPOSITORY_AUDIT.md`](docs/REPOSITORY_AUDIT.md).

## Décisions conservées

- Préserver le chemin de stockage, les données existantes, DofusCompanionSync
  et ses releases ; ne pas intégrer de clés privées de signature.
- Ne pas importer ni remplacer les données de quêtes par DofusDB sans registre
  de source de vérité par quête.
- Les dépôts restent privés pendant le chantier et seront rendus publics à sa
  fin selon la décision de l’utilisateur. Le launcher n’a pas besoin de jeton
  GitHub une fois les endpoints accessibles publiquement.
- Aucun merge ni changement de visibilité n’est inclus dans ce travail.
  `v0.1.3` est déjà publiée; ses parcours d'auto-mise-à-jour et de coordination
  avec les applications restent à vérifier sur Windows.

## Étapes restant à l’extérieur de cette copie locale

Le prochain jalon est la vérification sur le PC de l’utilisateur du réglage de
fermeture forcée, de l’installation et du redémarrage après mise à jour, ainsi
que de la lecture du verrou pendant les mises à jour d’applications. Le renderer
BuildPlanner reste à valider avec un client Dofus réel. L’import des quêtes
demeure en attente du registre de sources par quête.
