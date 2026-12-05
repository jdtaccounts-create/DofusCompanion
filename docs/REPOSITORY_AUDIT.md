# Audit des dépôts DOFUS

Audit du 4 décembre 2026. Les commits ci-dessous sont les HEAD des branches par
défaut observées dans GitHub ; les conclusions doivent être réévaluées si ces
branches avancent. La ligne Stasis a été corrigée le même jour après la
disparition du dépôt distant.

## Inventaire GitHub

| Dépôt | Branche / commit audité | Rôle et état observé |
|---|---|---|
| `DofusCompanion` | `main` / `ea021c254ae29b6463d13d48a82e5d705b280bac` | Nouveau dépôt ; README seul avant ce lot. |
| `DofusCompanionUI` | `master` / `91c56a8dc7eb675af34ddf34f70c7f6c9e5dde57` | Source normative du système visuel. BuildPlanner épingle ce commit pour `@dofus-companion/ui`. |
| `DofusCompanionSync` | `main` / `ac8ebb14a4a1911b1db4767202b59c314f16701a` | Moteur canonique 0.2.0 ; protocol 1, catalogue 2, manifeste de sync 5 et manifeste de distribution 1. Releases à conserver. |
| `BuildPlanner` | `master` / `5449c50934118d4b06e76877c01faccb8c35b0ad` | Planificateur de builds. Pas de release publiée ; données communes plus caches et données métier propres. Checkout Windows non disponible. |
| `CraftPlanner` | `main` / `154c091b21a8813e802bbf5a4688056aa954753e` | Planificateur de craft ; release la plus récente observée `v0.1.11`. |
| `Almanax` | `main` / `84f848674f4a0ef802e2a77b30190374faa10ebd` | Application Almanax ; release la plus récente observée `v0.1.20`. |
| `QuestPlanner` | `main` / `227db67f727c11241f1378d46129141b6c7ddafb` | Planificateur de quêtes ; release la plus récente observée `v0.1.19`. Curation de quêtes propre à l’application. |
| `stasis-collecte` | Ancien instantané / `32f9a6bfad71ec2230b84ed865e4df847f13d21d` | **Obsolète et hors périmètre.** Le remote GitHub répond maintenant « Repository not found » ; le clone local est un instantané antérieur, pas le dépôt actuel. |

Les autres dépôts privés visibles sur le compte (`warframe-market-desk`,
`atelier-pc-updates`, `AtelierPC`) n’ont pas été identifiés comme applications
DOFUS à partir de leurs métadonnées et README.

## Système visuel commun

`DofusCompanionUI` est explicitement normatif : `AGENTS.md`,
`docs/DOFUS_APP_DESIGN_SYSTEM.md`, `docs/DOFUS_APP_FRONTEND_PLAYBOOK.md`,
`docs/CATALOG.md`, `docs/IMPLEMENTATION_STATUS.md`,
`src/catalog/registry.ts`, `src/catalog/contracts.ts` et
`src/catalog/foundations.ts` forment les références pertinentes.

Le catalogue déclare 23 entrées (21 stables, 2 expérimentales). `item-card` et
`frost-selectable-surface` sont expérimentaux. Aucune primitive ou composition
de launcher/app-collection n’est publiée. Les fondations stables fournissent
des composants utilisables, mais ne spécifient pas l’écran ni sa géométrie.
L’utilisateur a autorisé une composition propre au launcher à partir des
primitives stables et des tokens existants. La première version compacte est
présente localement et attend encore une revue visuelle. Les limites de
compatibilité Graphite/Ganesh documentées dans
`docs/compatibility/LIQUID_GRAPHITE_GANESH.md` interdisent d’introduire des
contournements visuels.

## Données communes et consommateurs

### Contrat de données partagé

`DofusCompanionSync/README.md`, `PROTOCOL.md`, `DISTRIBUTION.md` et
`src/main.rs` définissent le contrat actuel :

- Racine : `%LOCALAPPDATA%\DofusCompanionData`.
- Catalogue et sidecars : `catalog/catalog.json`, `catalog/characteristics.json`,
  `catalog/effects.json`, manifestes d’icônes et manifeste de synchronisation.
- Assets : `images/items`, `icons/characteristics` et `icons/effects`.
- Verrou global : `sync.lock`, JSON avec app, PID, heure de démarrage,
  heartbeat et phase. Heartbeat toutes les 5 secondes ; un verrou vieux de
  plus de 2 minutes peut être récupéré selon les règles de l’engine.
- Réseau DofusDB : items, recettes, panoplies, caractéristiques et effets ;
  images d’items et icônes partagées. Les réglages observés sont 50 entrées par
  page, 4 requêtes de catalogue concurrentes, 8 téléchargements d’images et
  3 tentatives de requête.
- Le protocole stdout JSON sépare `identity`, `check` et `sync`; la version de
  protocole est indépendante de la version de l’engine. `identity` n’utilise
  ni réseau ni données locales.
- L’engine interdit l’accès aux données curatées QuestPlanner. Une donnée
  métier curatée ou un cache applicatif n’est pas une copie régénérable du
  catalogue commun.

### Consommateurs trouvés

BuildPlanner, CraftPlanner, Almanax et QuestPlanner embarquent chacun un binaire
Sync et une intégration Rust `src-tauri/src/dofus_companion_sync.rs`. Les quatre
copies Rust auditées sont identiques (SHA-256
`a6a227043e80b599edd2f5789bd2664f2c08b45b5a361262d9090e663a222138`) ; leurs
manifestes embarqués sont identiques aussi. Elles installent et valident le
binaire canonique dans le dossier partagé, puis l’appellent via le protocole.

BuildPlanner et CraftPlanner conservent aussi un module TypeScript de
synchronisation de catalogue : `src/data/sync.ts` est identique dans les deux
dépôts (SHA-256 `a858801c4f5d027186ce89b0bd501ec747c40db6d72f9eb0f90c895d519202c7`).
Ces modules vérifient DofusDB, calculent les données manquantes et affichent la
progression ; ils sont un doublon à éliminer lors de la migration, pas un
modèle à répliquer dans le launcher. Les modules `storage.ts`, `repository.ts`
et les adaptations Tauri diffèrent entre les applications.

En Tauri, les quatre applications lisent le catalogue partagé via une
allowlist de commandes Rust dans `src-tauri/src/lib.rs`. En développement
webview, plusieurs gardent un fallback IndexedDB distinct par app. Les
préférences, builds et données métier restent stockés par l’application :
BuildPlanner a notamment son store IndexedDB `buildplanner` et des données de
sorts dans `DofusCompanionData/buildplanner/`; Almanax stocke son cache
`almanax-data` dans IndexedDB `almanax-quasar`; QuestPlanner garde
`questplanner-data`, ses quêtes/achievements et exclusions dans son store
propre. Ces espaces ne sont pas la base commune.

Deux doublons de données/dépendances de build sont à retirer lors d’une
migration vérifiée :

- `Almanax/scripts/sync-static-data.mjs` télécharge encore items et recettes
  depuis DofusDB vers des fichiers `public/data/items.json` et
  `public/data/recipes.json`; le runtime Tauri applique ensuite le catalogue
  partagé comme source des items/recettes. Le repo courant n’inclut pas ces
  snapshots générés, mais la commande de script peut les créer.
- `Almanax/scripts/cache-useful-images.mjs` lit
  `../QuestPlanner/public/data/items.json` depuis un checkout frère et copie
  les images dans les ressources Almanax. Cette étape dépend d’un checkout
  QuestPlanner adjacent, donc n’est pas reproductible à partir du dépôt
  Almanax seul, et embarque des copies d’images qui existent déjà dans les
  données communes.

QuestPlanner et Almanax ont aussi des contrôles d’état TypeScript qui font des
requêtes DofusDB de statut pour leurs données métier et/ou pour vérifier
l’actualité du catalogue commun. Le moteur Sync reste le seul téléchargement
canonique du catalogue et des images pendant la transition, mais ces contrôles
client directs devront être réduits à leur état métier lors de la migration.

Le clone `/workspace/audit/stasis-collecte` reflète son ancien commit
`32f9a6bfad71ec2230b84ed865e4df847f13d21d` et reste intact comme preuve de
l’audit initial. Une requête GitHub du 4 décembre 2026 et `git ls-remote` sur
son remote répondent toutes deux que le dépôt est introuvable. Cet instantané
n’est pas une source actuelle et aucune de ses données n’est reprise par le
launcher.

## Releases, mises à jour et secrets

| Application | Dernière release observée | Contrat observé |
|---|---|---|
| BuildPlanner | Aucune | `package.json` indique 0.1.0 ; `RELEASE.md` attend un setup NSIS, sa signature `.sig`, un MSI et `latest.json`. |
| CraftPlanner | `v0.1.11` | Setup NSIS `.exe` + `.sig`, MSI, `latest.json`; endpoint Tauri sur `releases/latest/download/latest.json`. |
| Almanax | `v0.1.20` | Même contrat Tauri, avec clé publique distincte. |
| QuestPlanner | `v0.1.19` | Même contrat Tauri, avec clé publique distincte. Données de quête curatées séparées. |

Les dépôts des quatre applications principales sont privés pendant le
chantier. Décision humaine : ils seront rendus publics à sa fin. Leurs
`tauri.conf.json` pointent vers une URL GitHub `latest.json` sans header
d’authentification observé ; les releases publiques pourront donc être lues
sans jeton. Tant que les dépôts sont privés, ces endpoints ne peuvent pas être
validés anonymement. BuildPlanner ne dispose actuellement d’aucune release ;
les trois autres apps ont une release publiée.

Les clés publiques des quatre applications sont distinctes. Les clés privées
ne sont nécessaires que pendant la signature de builds/release et sont
documentées comme locales ou destinées à un secret CI. Aucun besoin de clé
privée n’existe pour ce lot de documentation ; aucune clé privée n’a été
demandée ou copiée. Les dépôts des quatre applications ne contiennent pas de
workflow GitHub Actions de publication ; `DofusCompanionSync` en a un qui
construit, valide puis publie exactement les trois assets contractuels.

Les endpoints `latest.json` des applications exposent des signatures Tauri
associées à leurs propres clés. Le launcher doit vérifier le bon contrat et la
bonne clé pour chaque application ; aucune réutilisation de la clé BuildPlanner
ou de la clé Sync n’est acceptable.

## Données de quêtes : blocage précis

`QuestPlanner/docs/quest-data-notes.md` documente certains cas curatés (dont
les quêtes 581 et 582), mais pas le choix exhaustif de source pour chaque
quête. `scripts/sync-static-data.mjs` charge les quêtes de DofusDB puis
réapplique les champs de besoins existants trouvés dans `public/data/quests.json`.
Pour une nouvelle quête, ces champs sont vides ; aucune provenance/source
explicite ne distingue les quêtes à laisser sur DofusDB des quêtes curatées.
Le registre ou la règle complète demandés n’ont pas été trouvés.

**Conséquence :** ne pas modifier l’import, le modèle ou les fichiers de
quêtes. Attendre la réponse humaine sur l’emplacement de la règle et poursuivre
les fonctionnalités sans dépendance aux quêtes.

## Sources examinées

Au-delà des fichiers listés ci-dessus : instructions `AGENTS.md`, README,
états de projet et roadmaps, manifests de packages, configurations Tauri,
scripts de release, workflows présents, scripts d’import et tests ciblés. Les
conclusions ne reposent pas uniquement sur les README. Aucun changement source
n’a été fait dans les dépôts de l’audit.

Les tests existants confirment les frontières à préserver : `DofusCompanionSync`
teste l’identité CLI sans effet de bord, les champs/événements du protocole,
l’allowlist d’ownership et les normalisations de catalogue ; BuildPlanner a
des tests de contrat entre clés JSON et allowlist Tauri ; CraftPlanner a des
tests de domaine. Almanax et QuestPlanner utilisent surtout des scripts smoke,
de synchronisation et de vérification d’images dans les manifests npm, plutôt
qu’un répertoire `tests/` dédié.
