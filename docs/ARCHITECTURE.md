# Architecture proposée

Ce document traduit les contrats observés en architecture de migration. Les
points marqués **à décider** ne deviennent pas des contrats produits avant
réponse humaine.

```mermaid
flowchart LR
  Launcher[DofusCompanion]
  Sync[DofusCompanionSync 0.2.0<br/>transition]
  Data[%LOCALAPPDATA%/DofusCompanionData]
  Apps[BuildPlanner · CraftPlanner · Almanax]
  QuestPlanner[QuestPlanner]
  AppState[Données métier et préférences<br/>propres à chaque app]
  QuestData[Quêtes curatées QuestPlanner<br/>source par quête non établie]
  Releases[Repos privés pendant le chantier<br/>publics à la fin]

  Launcher -->|orchestre pendant la transition| Sync
  Sync -->|écrit sous verrou global| Data
  Apps -->|lit le catalogue et les assets| Data
  QuestPlanner -->|lit le catalogue et les assets| Data
  Apps --> AppState
  QuestPlanner --> QuestData
  Launcher -. lit latest.json et installe sans jeton .-> Releases
```

## Responsabilités

### DofusCompanion (cible)

- Présenter les applications et leurs états installés/disponibles.
- Résoudre les métadonnées de release, vérifier l’artefact avec la clé publique
  propre à l’application, installer puis lancer l’application.
- Orchestrer une seule synchronisation des données communes et rendre sa
  progression compréhensible.
- Préserver les données partagées existantes et leur compatibilité.

### DofusCompanionSync (transition)

- Reste l’unique writer du catalogue commun jusqu’à la fin de la migration.
- DofusCompanion peut d’abord reprendre son orchestration et son interface en
  utilisant le binaire canonique 0.2.0 et le protocole 1.
- Le code Sync ne doit pas être recopié comme un second moteur. Son éventuel
  transfert dans DofusCompanion ne pourra avoir lieu qu’en conservant
  comportements, schémas, protocoles, verrou et tests, et après validation des
  consommateurs.
- Ne pas supprimer, archiver ou rendre inutilisables son dépôt ou ses releases.

### Applications consommatrices

- Lisent le catalogue et les assets partagés sous
  `%LOCALAPPDATA%\DofusCompanionData`.
- Gardent uniquement les données qui leur appartiennent : préférences, builds,
  données métier curatées, traductions ou caches de performance bornés.
- Ne lancent plus leur propre synchronisation qu’après qu’une version publiée
  de chacune a été migrée et vérifiée. Le code GitHub courant reste la source ;
  les modifications locales non publiées de BuildPlanner ne sont pas connues.

## Contrats de données

La racine publique reste exactement `%LOCALAPPDATA%\DofusCompanionData`.
Jusqu’à décision explicite et plan de migration, ne pas renommer ni déplacer :

```text
DofusCompanionData/
  catalog/catalog.json
  catalog/characteristics.json
  catalog/effects.json
  catalog/<manifestes et données de fraîcheur Sync>
  images/items/
  icons/characteristics/
  icons/effects/
  sync/
  sync.lock
```

Les namespaces supplémentaires nécessaires à une app doivent être autorisés
et documentés par son propriétaire. Les préférences du launcher sont locales
au profil de l’utilisateur et séparées des données communes ; les installateurs
téléchargés sont mis en cache sous le répertoire d’application Tauri, pas dans
`DofusCompanionData`.

Le verrou partagé `sync.lock` reste la barrière contre les writers concurrents
et les installateurs qui affectent les données communes. Une mise à jour
d’application ne doit pas laisser une synchronisation concurrente active ; le
protocole actuel distingue déjà les phases `sync` et `app-update`.

## Installation et mise à jour des applications

Les releases actuelles utilisent chacune un contrat Tauri `latest.json`, un
endpoint GitHub et une paire de clés distincte. Décision humaine : les dépôts
resteront privés pendant le chantier et seront rendus publics à sa fin. Le
code du launcher cible les endpoints GitHub publics sans authentification. Le
flux produit est :

1. Charger la métadonnée de release via l’endpoint public `latest.json`.
2. Vérifier la plateforme, l’URL du dépôt attendu et la version.
3. Vérifier la signature avec la clé publique propre à cette application.
   Une mise à jour automatique peut être téléchargée et conservée dans le
   cache ; sa signature est revérifiée avant l’installation.
4. Installer le setup NSIS en mode utilisateur (`/S /currentuser`, avec
   `/UPDATE` lorsqu’une version est déjà installée).
5. Détecter l’installation par son entrée de désinstallation Windows et
   lancer l’exécutable trouvé.

L’installation automatique ne ferme pas une application ouverte. Le launcher
attend sa fermeture puis installe la version vérifiée ; si l’app était ouverte
au moment de l’attente, il la relance ensuite. Une première installation reste
explicite. DofusCompanion lui-même utilise le plugin Tauri Updater et peut
installer une mise à jour puis redémarrer selon les préférences.

Tant que le dépôt est privé, un endpoint public renvoie une erreur d’accès ;
ce statut doit être présenté comme indisponible jusqu’à la publication. Le
launcher ne contient ni PAT ni autre jeton. L’implémentation est présente dans
`src-tauri/src/app_manager.rs` et les configurations publiques par application
sont regroupées dans `src-tauri/src/applications.rs`.

Ne pas considérer un nom de fichier ou un SHA non signé comme preuve
d’authenticité. Ne pas réutiliser les clés. BuildPlanner n’a pas encore de
release : son état doit rester explicite, sans prétendre qu’il peut être
installé depuis GitHub tant qu’une release compatible n’existe pas.

`stasis-collecte` utilise un mécanisme d’accès spécifique documenté (PAT limité
au dépôt et Windows Credential Manager), mais la décision humaine est de le
laisser hors du launcher : c’est un projet distinct. Ne pas l’inclure dans le
registre ni dans le flux d’installation de DofusCompanion.

## Données communes et synchronisation

### Phase de transition

1. DofusCompanion appelle l’engine canonique Sync 0.2.0 au démarrage, ou la
   coordination existante équivalente ; aucun autre composant ne télécharge en
   parallèle les mêmes endpoints/images. Le bouton permet de relancer la
   vérification après un échec réseau.
2. Le launcher expose la progression du protocole 1 : `message`, `status`,
   `endpoint`, `images`, `statIcons`, `complete` et `error`. Il contrôle
   `identity` et les versions avant l’activation d’un engine.
3. Les applications continuent de lire les chemins existants. La première
   migration cible BuildPlanner depuis la source GitHub disponible, puis les
   autres dépôts séparément ; aucune app n’est fusionnée dans le launcher.
4. Après chaque migration publiée, vérifier les lectures du catalogue, images,
   icônes et les caches ; ne couper l’intégration Sync embarquée que dans
   l’application effectivement migrée.

### État cible

Une seule implémentation maintenue par DofusCompanion gère le catalogue
commun ; chaque application consommatrice le lit sans moteur de synchro local.
Cette implémentation doit rester compatible avec catalogue schema 2 et les
namespaces existants tant que les apps déployées les consomment. L’ancien
repository Sync et ses releases restent disponibles pour l’historique.

## Quêtes

Les quêtes ne font pas partie de la synchronisation DofusDB ordinaire. Le
propriétaire futur devra consulter une règle source par quête, avec une
politique explicite pour les nouvelles quêtes et les corrections DofusDB.
Sans ce registre : aucune importation, transformation, migration ou suppression
de données de quête ne doit être ajoutée.

## Interface

`DofusCompanionUI` est la seule autorité pour tokens, matériaux, primitives,
composants et contrats communs. L’utilisateur a autorisé le launcher à
composer son interface avec les composants et tokens stables du catalogue. Aucune
nouvelle couleur, typographie, dimension visuelle, valeur CSS codant un token,
primitive ou variante n’est autorisée. Le catalogue ne fournit pas de
composant d’application ou de collection ; le layout propre au launcher reste
à l’hôte et doit employer les tokens et géométries publiés.

Le launcher lit les icônes depuis `src-tauri/icons/icon.png` de chaque dépôt
applicatif via une URL GitHub brute ; les futures captures de présentation
suivent `public/launcher-preview.webp`. Ainsi, le launcher ne bundle pas une
copie de ces images. Des placeholders restent visibles tant que les dépôts sont
privés ou que les captures ne sont pas publiées.

L’interface n’utilisera que des composants stables et respectera les contrats
et limites de compatibilité de la révision UI retenue. L’approbation du code ne
vaut pas revue visuelle humaine.

## Sécurité et distribution

- Clés privées : uniquement secrets CI ou stockage sécurisé de build ; jamais
  dans le launcher, les dépôts ou les logs.
- Clés publiques : isolées par app et utilisées uniquement pour son contrat.
- Accès GitHub : releases publiques après le chantier ; aucun PAT ni jeton
  utilisateur dans le launcher.
- Installations : vérifier l’URL d’origine et la signature avant exécution.
- CI de release : les dépôts de quatre applications n’ont pas actuellement de
  workflow GitHub Actions de publication ; cette amélioration est distincte de
  la mise en place locale du launcher et n’est pas nécessaire à ce lot.
- Aucune release ou modification GitHub ne doit être publiée sans contrôle de
  conformité et autorisation correspondante.
- La bascule de visibilité des dépôts est une opération GitHub à effectuer à
  la fin du chantier ; le code du launcher ne change pas cette visibilité.
